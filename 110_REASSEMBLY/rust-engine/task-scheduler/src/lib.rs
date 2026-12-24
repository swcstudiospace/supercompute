//! Persisted phase-graph task scheduler.
//!
//! Every task is a node moving through `proposed -> active -> landed`, with `held` for anything
//! that cannot proceed. Transitions are appended to a JSON-lines log and synced before they take
//! effect, so the log alone rebuilds the scheduler after a restart.
//!
//! - Landing needs evidence returned by the [`Executor`].
//! - Failure, timeout, cancellation, interruption and a held dependency all hold the node.
//! - Nothing is retried implicitly: a held node runs again only after [`Scheduler::repropose`].
//!   The exception is a node held because of a dependency, which is reproposed once none of its
//!   dependencies is held.
//! - [`Scheduler::run_until_idle`] reconciles the graph: it starts ready nodes and returns when
//!   nothing is ready or in flight.

use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use anyhow::{anyhow, bail, ensure, Context, Result};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use tokio::task::{AbortHandle, JoinSet};

/// Order in which ready tasks are started.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Priority {
    Low,
    Normal,
    High,
    Critical,
}

/// What to run.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TaskSpec {
    pub payload: Vec<u8>,
    pub priority: Priority,
    pub backend_hint: Option<String>,
    /// Limit for one attempt, measured from its start.
    pub timeout: Option<Duration>,
    pub dependencies: Vec<String>,
}

impl TaskSpec {
    pub fn new(payload: Vec<u8>) -> Self {
        Self {
            payload,
            priority: Priority::Normal,
            backend_hint: None,
            timeout: Some(Duration::from_secs(300)),
            dependencies: Vec::new(),
        }
    }
}

/// Result of a successful attempt.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Receipt {
    pub output: Vec<u8>,
    /// Reference proving the work happened (job id, transaction hash, ...). Must not be blank.
    pub evidence: String,
}

/// Why a node is held.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum HoldReason {
    Failed(String),
    TimedOut,
    Cancelled,
    /// The attempt was still active when its runner stopped; its outcome is unknown.
    Interrupted,
    /// The named dependency is held.
    Dependency(String),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Phase {
    Proposed,
    Active,
    Held(HoldReason),
    Landed(Receipt),
}

/// Runs one attempt of a task, choosing a backend as it sees fit.
#[async_trait]
pub trait Executor: Send + Sync + 'static {
    async fn execute(&self, id: &str, spec: &TaskSpec) -> Result<Receipt>;
}

#[derive(Serialize, Deserialize)]
enum Event {
    Propose(TaskSpec),
    Activate,
    Hold(HoldReason),
    Repropose,
    Land(Receipt),
}

#[derive(Serialize, Deserialize)]
struct Record {
    id: String,
    event: Event,
}

struct Node {
    id: String,
    spec: TaskSpec,
    phase: Phase,
    /// Number of activations, used to discard results of superseded attempts.
    attempt: u64,
}

/// The graph and its log. `nodes` is in proposal order, so dependencies precede dependents.
struct State {
    log: File,
    log_len: u64,
    /// Set when a failed append could not be rolled back.
    broken: bool,
    nodes: Vec<Node>,
    index: HashMap<String, usize>,
    running: HashMap<String, AbortHandle>,
}

impl State {
    fn node(&self, id: &str) -> Result<&Node> {
        let i = self.index.get(id).with_context(|| format!("unknown task {id}"))?;
        Ok(&self.nodes[*i])
    }

    fn check(&self, record: &Record) -> Result<()> {
        let id = &record.id;
        if let Event::Propose(spec) = &record.event {
            ensure!(!self.index.contains_key(id), "task {id} already exists");
            ensure!(
                spec.dependencies.iter().all(|d| self.index.contains_key(d)),
                "task {id} has an unknown dependency"
            );
            return Ok(());
        }
        let phase = &self.node(id)?.phase;
        let legal = match &record.event {
            Event::Propose(_) => false,
            Event::Activate => *phase == Phase::Proposed,
            Event::Hold(_) => *phase == Phase::Active,
            Event::Repropose => matches!(phase, Phase::Held(_)),
            Event::Land(receipt) => *phase == Phase::Active && !receipt.evidence.trim().is_empty(),
        };
        ensure!(legal, "illegal transition for task {id} in phase {phase:?}");
        Ok(())
    }

    /// Applies a record that passed `check`.
    fn fold(&mut self, record: Record) {
        let Record { id, event } = record;
        if let Event::Propose(spec) = event {
            self.index.insert(id.clone(), self.nodes.len());
            self.nodes.push(Node { id, spec, phase: Phase::Proposed, attempt: 0 });
            return;
        }
        let node = &mut self.nodes[self.index[&id]];
        node.phase = match event {
            Event::Propose(_) | Event::Repropose => Phase::Proposed,
            Event::Activate => {
                node.attempt += 1;
                Phase::Active
            }
            Event::Hold(reason) => Phase::Held(reason),
            Event::Land(receipt) => Phase::Landed(receipt),
        };
    }

    /// Persists a transition, then applies it.
    fn commit(&mut self, id: &str, event: Event) -> Result<()> {
        ensure!(!self.broken, "task log is unusable after a failed write; reopen it");
        let record = Record { id: id.to_owned(), event };
        self.check(&record)?;
        let mut line = serde_json::to_vec(&record)?;
        line.push(b'\n');
        if let Err(error) = self.log.write_all(&line).and_then(|()| self.log.sync_data()) {
            self.broken = self.log.set_len(self.log_len).is_err();
            return Err(error).context("appending to the task log");
        }
        self.log_len += line.len() as u64;
        self.fold(record);
        Ok(())
    }

    /// Holds nodes left active by a runner that no longer exists. Only call without a live runner.
    fn hold_orphans(&mut self) -> Result<()> {
        self.running.clear();
        for i in 0..self.nodes.len() {
            if self.nodes[i].phase == Phase::Active {
                let id = self.nodes[i].id.clone();
                self.commit(&id, Event::Hold(HoldReason::Interrupted))?;
            }
        }
        Ok(())
    }

    fn held_dependency(&self, i: usize) -> Option<&String> {
        self.nodes[i]
            .spec
            .dependencies
            .iter()
            .find(|d| matches!(self.nodes[self.index[*d]].phase, Phase::Held(_)))
    }

    /// Propagates holds to dependents and releases those whose dependencies recovered.
    /// One forward pass is enough because dependencies precede dependents.
    fn settle(&mut self) -> Result<()> {
        for i in 0..self.nodes.len() {
            let held = self.held_dependency(i).cloned();
            match (&self.nodes[i].phase, held) {
                (Phase::Held(HoldReason::Dependency(_)), None) => {
                    let id = self.nodes[i].id.clone();
                    self.commit(&id, Event::Repropose)?;
                }
                (Phase::Proposed, Some(dependency)) => {
                    let id = self.nodes[i].id.clone();
                    self.commit(&id, Event::Activate)?;
                    self.commit(&id, Event::Hold(HoldReason::Dependency(dependency)))?;
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// Proposed nodes whose dependencies have all landed, highest priority first.
    fn ready(&self) -> Vec<usize> {
        let landed = |d: &String| matches!(self.nodes[self.index[d]].phase, Phase::Landed(_));
        let mut ready: Vec<usize> = (0..self.nodes.len())
            .filter(|&i| {
                let node = &self.nodes[i];
                node.phase == Phase::Proposed && node.spec.dependencies.iter().all(landed)
            })
            .collect();
        // Stable sort: equal priorities keep proposal order.
        ready.sort_by_key(|&i| Reverse(self.nodes[i].spec.priority));
        ready
    }
}

/// Scheduler over one task log. The log is locked, so it has a single owner at a time.
pub struct Scheduler {
    state: Mutex<State>,
    /// Held by the one active `run_until_idle` call.
    runner: tokio::sync::Mutex<()>,
    executor: Arc<dyn Executor>,
    workers: usize,
}

impl Scheduler {
    /// Opens or creates the log at `path` and rebuilds the graph from it. Attempts that were
    /// active when the previous owner stopped are held as [`HoldReason::Interrupted`].
    pub fn open(path: impl AsRef<Path>, executor: Arc<dyn Executor>, workers: usize) -> Result<Self> {
        let path = path.as_ref();
        let mut log = OpenOptions::new()
            .read(true)
            .append(true)
            .create(true)
            .open(path)
            .with_context(|| format!("opening task log {}", path.display()))?;
        log.try_lock()
            .map_err(|e| anyhow!("task log {} is in use: {e}", path.display()))?;
        let mut bytes = Vec::new();
        log.read_to_end(&mut bytes)?;
        // A final line without a newline was never acknowledged.
        let complete = bytes.iter().rposition(|&b| b == b'\n').map_or(0, |i| i + 1);
        if complete < bytes.len() {
            log.set_len(complete as u64)?;
        }
        let mut state = State {
            log,
            log_len: complete as u64,
            broken: false,
            nodes: Vec::new(),
            index: HashMap::new(),
            running: HashMap::new(),
        };
        for (n, line) in bytes[..complete].split_inclusive(|&b| b == b'\n').enumerate() {
            let record: Record = serde_json::from_slice(line)
                .with_context(|| format!("task log line {}", n + 1))?;
            state
                .check(&record)
                .with_context(|| format!("task log line {}", n + 1))?;
            state.fold(record);
        }
        state.hold_orphans()?;
        Ok(Self {
            state: Mutex::new(state),
            runner: tokio::sync::Mutex::new(()),
            executor,
            workers: workers.max(1),
        })
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().expect("scheduler state poisoned")
    }

    pub fn submit(&self, id: impl Into<String>, spec: TaskSpec) -> Result<()> {
        self.submit_workflow(vec![(id.into(), spec)])
    }

    /// Proposes a set of tasks, in any order. Dependencies must be in the set or already known.
    /// Nothing is recorded if the set is invalid. Resubmitting an identical task is a no-op.
    pub fn submit_workflow(&self, tasks: Vec<(String, TaskSpec)>) -> Result<()> {
        let mut state = self.state();
        let mut pending = Vec::with_capacity(tasks.len());
        let mut seen = HashSet::new();
        for (id, spec) in tasks {
            ensure!(seen.insert(id.clone()), "task {id} is listed twice");
            match state.node(&id) {
                Ok(node) => ensure!(node.spec == spec, "task {id} already exists"),
                Err(_) => pending.push((id, spec)),
            }
        }
        let mut ordered = Vec::with_capacity(pending.len());
        let mut placed: HashSet<String> = HashSet::new();
        while !pending.is_empty() {
            let (next, rest): (Vec<_>, Vec<_>) = pending.into_iter().partition(|(_, spec)| {
                spec.dependencies
                    .iter()
                    .all(|d| state.index.contains_key(d) || placed.contains(d))
            });
            if next.is_empty() {
                bail!("unknown or cyclic dependency in task {}", rest[0].0);
            }
            placed.extend(next.iter().map(|(id, _)| id.clone()));
            ordered.extend(next);
            pending = rest;
        }
        for (id, spec) in ordered {
            state.commit(&id, Event::Propose(spec))?;
        }
        Ok(())
    }

    pub fn status(&self, id: &str) -> Option<Phase> {
        self.state().node(id).ok().map(|node| node.phase.clone())
    }

    /// Holds a task as cancelled, aborting its attempt if one is in flight. A task already held
    /// for its own reason stays as it is.
    pub fn cancel(&self, id: &str) -> Result<()> {
        let mut state = self.state();
        match state.node(id)?.phase {
            Phase::Landed(_) => bail!("task {id} has already landed"),
            Phase::Held(HoldReason::Dependency(_)) => {
                state.commit(id, Event::Repropose)?;
                state.commit(id, Event::Activate)?;
            }
            Phase::Held(_) => return Ok(()),
            Phase::Proposed => state.commit(id, Event::Activate)?,
            Phase::Active => {}
        }
        state.commit(id, Event::Hold(HoldReason::Cancelled))?;
        if let Some(attempt) = state.running.remove(id) {
            attempt.abort();
        }
        Ok(())
    }

    /// Returns a held task to `proposed` so the next run attempts it again.
    pub fn repropose(&self, id: &str) -> Result<()> {
        self.state().commit(id, Event::Repropose)
    }

    /// Runs ready tasks, at most `workers` at once, until none is ready or in flight.
    pub async fn run_until_idle(&self) -> Result<()> {
        let _runner = self.runner.lock().await;
        // Covers an earlier call that was dropped or failed part-way.
        self.state().hold_orphans()?;
        let mut flights = JoinSet::new();
        let mut attempts = HashMap::new();
        loop {
            {
                let mut state = self.state();
                state.settle()?;
                let free = self.workers.saturating_sub(flights.len());
                for i in state.ready().into_iter().take(free) {
                    let id = state.nodes[i].id.clone();
                    state.commit(&id, Event::Activate)?;
                    let attempt = state.nodes[i].attempt;
                    let spec = state.nodes[i].spec.clone();
                    let executor = Arc::clone(&self.executor);
                    let task = id.clone();
                    let handle = flights.spawn(async move {
                        let run = executor.execute(&task, &spec);
                        match spec.timeout {
                            Some(limit) => tokio::time::timeout(limit, run).await,
                            None => Ok(run.await),
                        }
                    });
                    attempts.insert(handle.id(), (id.clone(), attempt));
                    state.running.insert(id, handle.abort_handle());
                }
            }
            let Some(joined) = flights.join_next_with_id().await else {
                return Ok(());
            };
            let (key, outcome) = match joined {
                Ok((key, outcome)) => (key, Ok(outcome)),
                Err(error) => (error.id(), Err(error)),
            };
            let Some((id, attempt)) = attempts.remove(&key) else {
                continue;
            };
            let mut state = self.state();
            let node = state.node(&id)?;
            // A cancelled or superseded attempt no longer owns the node.
            if node.phase != Phase::Active || node.attempt != attempt {
                continue;
            }
            state.running.remove(&id);
            let event = match outcome {
                Ok(Ok(Ok(receipt))) if !receipt.evidence.trim().is_empty() => Event::Land(receipt),
                Ok(Ok(Ok(_))) => Event::Hold(HoldReason::Failed("no landing evidence".into())),
                Ok(Ok(Err(error))) => Event::Hold(HoldReason::Failed(format!("{error:#}"))),
                Ok(Err(_elapsed)) => Event::Hold(HoldReason::TimedOut),
                Err(error) => Event::Hold(HoldReason::Failed(error.to_string())),
            };
            state.commit(&id, event)?;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicBool, Ordering};
    use tokio::sync::Notify;

    /// Behaviour is chosen by the first payload byte.
    #[derive(Default)]
    struct Fake {
        healthy: AtomicBool,
        started: Notify,
    }

    const OK: u8 = 0;
    const FAIL_UNTIL_HEALTHY: u8 = 1;
    const HANG: u8 = 2;
    const NO_EVIDENCE: u8 = 3;

    #[async_trait]
    impl Executor for Fake {
        async fn execute(&self, id: &str, spec: &TaskSpec) -> Result<Receipt> {
            self.started.notify_one();
            match spec.payload[0] {
                FAIL_UNTIL_HEALTHY if !self.healthy.load(Ordering::SeqCst) => bail!("backend down"),
                HANG => std::future::pending().await,
                NO_EVIDENCE => Ok(Receipt { output: vec![], evidence: " ".into() }),
                _ => Ok(Receipt { output: vec![7], evidence: format!("job:{id}") }),
            }
        }
    }

    struct Log(PathBuf);

    impl Log {
        fn new(name: &str) -> Self {
            let path = std::env::temp_dir()
                .join(format!("task-log-{}-{name}.jsonl", std::process::id()));
            let _ = std::fs::remove_file(&path);
            Self(path)
        }

        fn open(&self, executor: &Arc<Fake>) -> Scheduler {
            Scheduler::open(&self.0, executor.clone(), 2).unwrap()
        }
    }

    impl Drop for Log {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
        }
    }

    fn spec(kind: u8, dependencies: &[&str]) -> TaskSpec {
        let mut spec = TaskSpec::new(vec![kind]);
        spec.dependencies = dependencies.iter().map(|d| d.to_string()).collect();
        spec
    }

    fn landed(scheduler: &Scheduler, id: &str) -> bool {
        matches!(scheduler.status(id), Some(Phase::Landed(_)))
    }

    fn held(reason: HoldReason) -> Option<Phase> {
        Some(Phase::Held(reason))
    }

    #[tokio::test]
    async fn failed_dependency_holds_dependents_until_reproposed() {
        let (log, fake) = (Log::new("dependency"), Arc::new(Fake::default()));
        let scheduler = log.open(&fake);
        scheduler
            .submit_workflow(vec![
                ("c".into(), spec(OK, &["b"])),
                ("b".into(), spec(OK, &["a"])),
                ("a".into(), spec(FAIL_UNTIL_HEALTHY, &[])),
            ])
            .unwrap();
        scheduler.run_until_idle().await.unwrap();
        assert_eq!(scheduler.status("a"), held(HoldReason::Failed("backend down".into())));
        assert_eq!(scheduler.status("b"), held(HoldReason::Dependency("a".into())));
        assert_eq!(scheduler.status("c"), held(HoldReason::Dependency("b".into())));

        fake.healthy.store(true, Ordering::SeqCst);
        scheduler.repropose("a").unwrap();
        scheduler.run_until_idle().await.unwrap();
        assert!(["a", "b", "c"].iter().all(|id| landed(&scheduler, id)));
    }

    #[tokio::test]
    async fn timeout_and_missing_evidence_hold() {
        let (log, fake) = (Log::new("timeout"), Arc::new(Fake::default()));
        let scheduler = log.open(&fake);
        let mut slow = spec(HANG, &[]);
        slow.timeout = Some(Duration::from_millis(10));
        scheduler.submit("slow", slow).unwrap();
        scheduler.submit("unproven", spec(NO_EVIDENCE, &[])).unwrap();
        scheduler.run_until_idle().await.unwrap();
        assert_eq!(scheduler.status("slow"), held(HoldReason::TimedOut));
        assert_eq!(
            scheduler.status("unproven"),
            held(HoldReason::Failed("no landing evidence".into()))
        );
    }

    #[tokio::test]
    async fn cancelling_an_attempt_in_flight_holds_it() {
        let (log, fake) = (Log::new("cancel"), Arc::new(Fake::default()));
        let scheduler = Arc::new(log.open(&fake));
        scheduler.submit("a", spec(HANG, &[])).unwrap();
        let runner = tokio::spawn({
            let scheduler = scheduler.clone();
            async move { scheduler.run_until_idle().await }
        });
        fake.started.notified().await;
        scheduler.cancel("a").unwrap();
        runner.await.unwrap().unwrap();
        assert_eq!(scheduler.status("a"), held(HoldReason::Cancelled));
    }

    #[tokio::test]
    async fn reopening_keeps_results_and_holds_interrupted_attempts() {
        let (log, fake) = (Log::new("reopen"), Arc::new(Fake::default()));
        {
            let scheduler = Arc::new(log.open(&fake));
            scheduler.submit("done", spec(OK, &[])).unwrap();
            scheduler.run_until_idle().await.unwrap();
            fake.started.notified().await;
            scheduler.submit("cut", spec(HANG, &[])).unwrap();
            let runner = tokio::spawn({
                let scheduler = scheduler.clone();
                async move { scheduler.run_until_idle().await }
            });
            fake.started.notified().await;
            runner.abort();
            let _ = runner.await;
        }
        // A torn final write is discarded.
        OpenOptions::new()
            .append(true)
            .open(&log.0)
            .unwrap()
            .write_all(b"{\"id\":\"to")
            .unwrap();
        let scheduler = log.open(&fake);
        assert!(landed(&scheduler, "done"));
        assert_eq!(scheduler.status("cut"), held(HoldReason::Interrupted));
        scheduler.submit("done", spec(OK, &[])).unwrap();
        assert!(landed(&scheduler, "done"));
    }

    #[test]
    fn invalid_workflows_record_nothing() {
        let (log, fake) = (Log::new("invalid"), Arc::new(Fake::default()));
        let scheduler = log.open(&fake);
        for tasks in [
            vec![("a".to_string(), spec(OK, &["missing"]))],
            vec![("a".to_string(), spec(OK, &["b"])), ("b".to_string(), spec(OK, &["a"]))],
        ] {
            assert!(scheduler.submit_workflow(tasks).is_err());
            assert_eq!(scheduler.status("a"), None);
        }
    }
}
