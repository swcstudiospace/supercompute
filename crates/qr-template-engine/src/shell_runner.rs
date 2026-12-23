//! Port of `010_template-patterns/shell_runner.jl`.
//!
//! Protocol files: the source loads YAML or JSON. This crate depends only
//! on serde_json, so JSON protocols load fully; YAML files return
//! [`RunnerError::UnsupportedFormat`] — a documented stub (the source's
//! error for unknown extensions is the model: loading fails loudly rather
//! than pretending).
//!
//! Command execution: `"shell"` commands run through the system shell via
//! `std::process` (the source used Python's subprocess via PythonCall —
//! same semantics: shell string, captured stdout/stderr, return code).
//! `"julia"` commands return an error result: the source `eval`ed Julia
//! code in-process, and there is no Julia runtime in this port — documented
//! stub, reported per-command exactly like the source's unknown-type case.
//! Parallel mode uses scoped threads in place of Distributed workers.

use std::collections::HashMap;
use std::time::Instant;

use serde_json::Value;

use crate::rng::now_epoch_secs;
use crate::sha256::sha256_hex;

#[derive(Debug, Clone, PartialEq)]
pub enum RunnerError {
    UnsupportedFormat(String),
    ProtocolNotFound(String),
    Io(String),
    Parse(String),
}

impl std::fmt::Display for RunnerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RunnerError::UnsupportedFormat(m) => write!(f, "Unsupported format: {m}"),
            RunnerError::ProtocolNotFound(m) => write!(f, "Protocol not found: {m}"),
            RunnerError::Io(m) => write!(f, "I/O error: {m}"),
            RunnerError::Parse(m) => write!(f, "parse error: {m}"),
        }
    }
}
impl std::error::Error for RunnerError {}

/// One command's outcome (Julia: the per-command result dicts).
#[derive(Debug, Clone, PartialEq)]
pub enum CommandResult {
    Shell {
        stdout: String,
        stderr: String,
        returncode: i32,
    },
    /// Any command type the runner cannot execute (including `"julia"` —
    /// see the module docs), mirroring the source's `:error` dict.
    Error(String),
}

/// Julia `execution_record` dict, typed.
#[derive(Debug, Clone, PartialEq)]
pub struct ExecutionRecord {
    pub id: String,
    pub protocol: String,
    /// Epoch seconds (Julia: `DateTime`).
    pub timestamp: i64,
    pub runtime_secs: f64,
    pub results: HashMap<String, CommandResult>,
}

/// Execution mode (Julia: `mode::Symbol`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExecutionMode {
    Sequential,
    Parallel,
}

/// Julia `ShellRunner`.
#[derive(Debug, Default)]
pub struct ShellRunner {
    pub protocols: HashMap<String, Value>,
    pub execution_history: Vec<ExecutionRecord>,
    pub active_processes: HashMap<String, Value>,
}

impl ShellRunner {
    pub fn new() -> Self {
        Self::default()
    }

    /// Load a protocol from a file (Julia `load_protocol`). JSON only —
    /// see the module docs.
    pub fn load_protocol(&mut self, filepath: &str) -> Result<Value, RunnerError> {
        if filepath.ends_with(".yaml") || filepath.ends_with(".yml") {
            return Err(RunnerError::UnsupportedFormat(format!(
                "{filepath} (YAML protocols are not supported by this port; use JSON)"
            )));
        }
        if !filepath.ends_with(".json") {
            return Err(RunnerError::UnsupportedFormat(filepath.to_string()));
        }
        let text = std::fs::read_to_string(filepath)
            .map_err(|e| RunnerError::Io(e.to_string()))?;
        let protocol: Value =
            serde_json::from_str(&text).map_err(|e| RunnerError::Parse(e.to_string()))?;
        self.register_protocol(filepath, protocol.clone());
        Ok(protocol)
    }

    /// Load a protocol from a JSON string (the in-memory counterpart of
    /// [`ShellRunner::load_protocol`]).
    pub fn load_protocol_json(
        &mut self,
        name_hint: &str,
        json_text: &str,
    ) -> Result<Value, RunnerError> {
        let protocol: Value =
            serde_json::from_str(json_text).map_err(|e| RunnerError::Parse(e.to_string()))?;
        self.register_protocol(name_hint, protocol.clone());
        Ok(protocol)
    }

    fn register_protocol(&mut self, filepath: &str, protocol: Value) {
        let name = protocol
            .get("name")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
            .unwrap_or_else(|| {
                std::path::Path::new(filepath)
                    .file_name()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_else(|| filepath.to_string())
            });
        self.protocols.insert(name, protocol);
    }

    /// Execute a loaded protocol (Julia `execute_protocol`).
    pub fn execute_protocol(
        &mut self,
        protocol_name: &str,
        mode: ExecutionMode,
        params: &HashMap<String, String>,
    ) -> Result<HashMap<String, CommandResult>, RunnerError> {
        let protocol = self
            .protocols
            .get(protocol_name)
            .cloned()
            .ok_or_else(|| RunnerError::ProtocolNotFound(protocol_name.to_string()))?;
        let execution_id = format!(
            "exec_{}",
            &sha256_hex(&now_epoch_secs().to_string())[..8]
        );
        let start = Instant::now();

        let commands: Vec<Value> = protocol
            .get("commands")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();

        let mut results: HashMap<String, CommandResult> = HashMap::new();
        match mode {
            ExecutionMode::Parallel => {
                std::thread::scope(|scope| {
                    let handles: Vec<_> = commands
                        .iter()
                        .map(|cmd| scope.spawn(|| execute_command(cmd, params)))
                        .collect();
                    for (i, handle) in handles.into_iter().enumerate() {
                        let result = handle
                            .join()
                            .unwrap_or_else(|_| CommandResult::Error("worker panicked".into()));
                        results.insert(format!("command_{}", i + 1), result);
                    }
                });
            }
            ExecutionMode::Sequential => {
                for (i, cmd) in commands.iter().enumerate() {
                    results.insert(
                        format!("command_{}", i + 1),
                        execute_command(cmd, params),
                    );
                }
            }
        }

        let runtime = start.elapsed().as_secs_f64();
        self.execution_history.push(ExecutionRecord {
            id: execution_id,
            protocol: protocol_name.to_string(),
            timestamp: now_epoch_secs(),
            runtime_secs: runtime,
            results: results.clone(),
        });
        Ok(results)
    }
}

/// Execute one protocol command (Julia `execute_command`). Parameter
/// substitution replaces `{$key}` with the parameter value, as in the
/// source.
pub fn execute_command(command: &Value, params: &HashMap<String, String>) -> CommandResult {
    let cmd_type = command
        .get("type")
        .and_then(|v| v.as_str())
        .unwrap_or("shell");
    let mut cmd_str = command
        .get("command")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    for (key, value) in params {
        cmd_str = cmd_str.replace(&format!("{{${key}}}"), value);
    }

    match cmd_type {
        "shell" => match std::process::Command::new("sh")
            .arg("-c")
            .arg(&cmd_str)
            .output()
        {
            Ok(output) => CommandResult::Shell {
                stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
                stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
                returncode: output.status.code().unwrap_or(-1),
            },
            Err(e) => CommandResult::Error(format!("failed to spawn shell: {e}")),
        },
        "julia" => CommandResult::Error(
            "julia command type requires a Julia runtime (the source used eval); \
             not available in the Rust port"
                .to_string(),
        ),
        other => CommandResult::Error(format!("Unknown command type: {other}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn runner_with_protocol() -> ShellRunner {
        let mut runner = ShellRunner::new();
        runner
            .load_protocol_json(
                "greet.json",
                r#"{"name": "greet", "commands": [
                    {"type": "shell", "command": "echo hello {$who}"},
                    {"type": "shell", "command": "echo second"}
                ]}"#,
            )
            .unwrap();
        runner
    }

    #[test]
    fn sequential_execution_with_substitution() {
        let mut runner = runner_with_protocol();
        let params = HashMap::from([("who".to_string(), "world".to_string())]);
        let results = runner
            .execute_protocol("greet", ExecutionMode::Sequential, &params)
            .unwrap();
        match &results["command_1"] {
            CommandResult::Shell { stdout, returncode, .. } => {
                assert_eq!(stdout.trim(), "hello world");
                assert_eq!(*returncode, 0);
            }
            other => panic!("unexpected {other:?}"),
        }
        assert_eq!(runner.execution_history.len(), 1);
    }

    #[test]
    fn parallel_execution() {
        let mut runner = runner_with_protocol();
        let results = runner
            .execute_protocol("greet", ExecutionMode::Parallel, &HashMap::new())
            .unwrap();
        assert_eq!(results.len(), 2);
    }

    #[test]
    fn unknown_protocol_and_yaml_stub() {
        let mut runner = ShellRunner::new();
        assert!(matches!(
            runner.execute_protocol("nope", ExecutionMode::Sequential, &HashMap::new()),
            Err(RunnerError::ProtocolNotFound(_))
        ));
        assert!(matches!(
            runner.load_protocol("proto.yaml"),
            Err(RunnerError::UnsupportedFormat(_))
        ));
    }

    #[test]
    fn julia_commands_report_error() {
        let cmd = serde_json::json!({"type": "julia", "command": "1 + 1"});
        match execute_command(&cmd, &HashMap::new()) {
            CommandResult::Error(m) => assert!(m.contains("Julia runtime")),
            other => panic!("unexpected {other:?}"),
        }
    }
}
