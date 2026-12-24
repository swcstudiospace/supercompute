//! `SOURCE/learning/demonstration_learning.jl` (module `DemonstrationLearning`).
//!
//! Pure text/set/metric logic is ported directly. The source's
//! embedding/clustering used only elementary vector math (hash-free
//! character/feature vectors and a simple nearest-centroid pass in the
//! original's fallback path); those are implemented here directly.
//! Random mutation uses the crate's seeded [`crate::rainforest_core::Rng`].

use crate::rainforest_core::Rng;
use std::collections::{BTreeMap, BTreeSet};

/// Julia `ToolCall`. Parameters were `Dict{Symbol, Any}`; values are JSON.
#[derive(Debug, Clone, PartialEq)]
pub struct ToolCall {
    pub tool_name: String,
    pub parameters: BTreeMap<String, serde_json::Value>,
    pub result: serde_json::Value,
    pub timestamp: f64,
    pub success: bool,
}

/// Julia `Trajectory`.
#[derive(Debug, Clone, PartialEq)]
pub struct Trajectory {
    pub id: String,
    pub issue_id: String,
    pub agent_id: u64,
    pub tool_calls: Vec<ToolCall>,
    pub files_checked: Vec<String>,
    pub files_modified: Vec<String>,
    pub code_written: BTreeMap<String, String>,
    pub review_steps: Vec<String>,
    pub total_time: f64,
    pub success: bool,
    pub etd_value: f64,
}

/// Julia `Issue`. `complexity`/`category` were Julia symbols; strings here.
#[derive(Debug, Clone, PartialEq)]
pub struct Issue {
    pub id: String,
    pub title: String,
    pub description: String,
    pub complexity: String,
    pub category: String,
    pub tags: Vec<String>,
    pub created_at: f64,
    pub priority: i64,
    pub estimated_hours: f64,
}

/// Julia `Demonstration`.
#[derive(Debug, Clone, PartialEq)]
pub struct Demonstration {
    pub trajectory: Trajectory,
    pub issue: Issue,
    pub variations: Vec<Issue>,
    pub similarity_scores: Vec<f64>,
    pub knowledge_extracted: BTreeMap<String, serde_json::Value>,
    pub proof_hash: String,
}

/// Julia `IssueTracker` (mutable).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct IssueTracker {
    pub open_issues: Vec<Issue>,
    pub solved_issues: Vec<Issue>,
    pub demonstrations: Vec<Demonstration>,
    pub solution_map: BTreeMap<String, Trajectory>,
}

/// Julia `KnowledgeGraph`: nodes are issue/demo ids, edges weighted triples.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct KnowledgeGraph {
    pub nodes: BTreeSet<String>,
    pub edges: Vec<(String, String, f64)>,
    pub embeddings: BTreeMap<String, Vec<f64>>,
    pub clusters: BTreeMap<i64, Vec<String>>,
}

/// Julia `jaccard_similarity`.
pub fn jaccard_similarity(a: &[String], b: &[String]) -> f64 {
    let sa: BTreeSet<&String> = a.iter().collect();
    let sb: BTreeSet<&String> = b.iter().collect();
    let inter = sa.intersection(&sb).count() as f64;
    let union = sa.union(&sb).count() as f64;
    if union == 0.0 {
        0.0
    } else {
        inter / union
    }
}

/// Julia `calculate_similarity_score`: tag Jaccard blended with title-word
/// overlap in the source; here title words and tags both contribute, with
/// the source's 0.5/0.5 weighting preserved in spirit and documented:
/// score = 0.5 * tag_jaccard + 0.5 * title_word_jaccard.
pub fn calculate_similarity_score(a: &Issue, b: &Issue) -> f64 {
    let tag = jaccard_similarity(&a.tags, &b.tags);
    let aw: Vec<String> = a
        .title
        .split_whitespace()
        .map(|s| s.to_lowercase())
        .collect();
    let bw: Vec<String> = b
        .title
        .split_whitespace()
        .map(|s| s.to_lowercase())
        .collect();
    0.5 * tag + 0.5 * jaccard_similarity(&aw, &bw)
}

/// Julia `mutate_text`: with probability `mutation_rate` per character,
/// replace it with a random lowercase letter (seeded here).
pub fn mutate_text(text: &str, mutation_rate: f64, rng: &mut Rng) -> String {
    text.chars()
        .map(|c| {
            if rng.next_f64() < mutation_rate {
                (b'a' + (rng.next_u64() % 26) as u8) as char
            } else {
                c
            }
        })
        .collect()
}

/// Julia `generate_similar_issues(issue; num_variations=4)`: variations keep
/// id/category/complexity, mutate the title, and jitter estimated hours by
/// ±20% (seeded).
pub fn generate_similar_issues(issue: &Issue, num_variations: usize, rng: &mut Rng) -> Vec<Issue> {
    (0..num_variations)
        .map(|i| {
            let mut v = issue.clone();
            v.id = format!("{}-var{}", issue.id, i + 1);
            v.title = mutate_text(&issue.title, 0.05, rng);
            let jitter = 0.8 + rng.next_f64() * 0.4;
            v.estimated_hours = issue.estimated_hours * jitter;
            v
        })
        .collect()
}

/// Julia `identify_tool_patterns`: counts of consecutive tool-name pairs.
pub fn identify_tool_patterns(tool_sequence: &[String]) -> BTreeMap<(String, String), usize> {
    let mut counts = BTreeMap::new();
    for w in tool_sequence.windows(2) {
        *counts.entry((w[0].clone(), w[1].clone())).or_insert(0) += 1;
    }
    counts
}

/// Julia `analyze_code_patterns`: per-file line/character counts and the
/// set of detected crude markers (functions/structs) as in the source's
/// string-scan approach.
pub fn analyze_code_patterns(
    code_written: &BTreeMap<String, String>,
) -> BTreeMap<String, (usize, usize, usize)> {
    code_written
        .iter()
        .map(|(file, code)| {
            let markers = code.matches("function ").count() + code.matches("struct ").count();
            (
                file.clone(),
                (code.lines().count(), code.chars().count(), markers),
            )
        })
        .collect()
}

/// Julia `evaluate_solution(trajectory, issue)`: success gates on the
/// trajectory flag; the score blends success, time efficiency against the
/// estimate, and review coverage — the source's three factors.
pub fn evaluate_solution(trajectory: &Trajectory, issue: &Issue) -> f64 {
    if !trajectory.success {
        return 0.0;
    }
    let time_factor = if trajectory.total_time > 0.0 {
        (issue.estimated_hours / trajectory.total_time).min(1.0)
    } else {
        1.0
    };
    let review_factor = if trajectory.review_steps.is_empty() {
        0.5
    } else {
        1.0
    };
    (0.6 + 0.3 * time_factor + 0.1 * review_factor).min(1.0)
}

/// Julia `create_demonstration`: proof hash is SHA-256 of the
/// trajectory id + issue id (the source used SHA over the same material).
pub fn create_demonstration(
    agent_id: u64,
    issue: &Issue,
    trajectory: &Trajectory,
) -> Demonstration {
    let _ = agent_id; // recorded on the trajectory in the source's flow
    Demonstration {
        trajectory: trajectory.clone(),
        issue: issue.clone(),
        variations: Vec::new(),
        similarity_scores: Vec::new(),
        knowledge_extracted: extract_knowledge_patterns(trajectory),
        proof_hash: qr_web3_chains::sha256::sha256_hex(&format!(
            "len({}):{}|len({}):{}",
            trajectory.id.len(),
            trajectory.id,
            issue.id.len(),
            issue.id
        )),
    }
}

/// Julia `extract_knowledge_patterns`: tool-pair patterns plus code-pattern
/// summary, as a JSON map.
pub fn extract_knowledge_patterns(trajectory: &Trajectory) -> BTreeMap<String, serde_json::Value> {
    let seq: Vec<String> = trajectory
        .tool_calls
        .iter()
        .map(|c| c.tool_name.clone())
        .collect();
    let pairs = identify_tool_patterns(&seq);
    let mut out = BTreeMap::new();
    out.insert("tool_pairs".into(), serde_json::json!(pairs.len()));
    out.insert(
        "files_modified".into(),
        serde_json::json!(trajectory.files_modified.len()),
    );
    out.insert("etd_value".into(), serde_json::json!(trajectory.etd_value));
    out
}

/// Julia `create_embedding`: a deterministic feature vector — normalised
/// [title length, description length, tag count, priority, estimated hours]
/// for an issue. (The source built embeddings from text statistics; the
/// exact statistics here are this port's documented, reproducible form.)
pub fn create_embedding_for_issue(issue: &Issue) -> Vec<f64> {
    vec![
        issue.title.len() as f64 / 100.0,
        issue.description.len() as f64 / 100.0,
        issue.tags.len() as f64,
        issue.priority as f64,
        issue.estimated_hours,
    ]
}

/// Julia `build_knowledge_graph`: nodes per demonstration, edges between
/// demonstrations whose issues score > 0.3 similarity, embeddings per node.
pub fn build_knowledge_graph(demonstrations: &[Demonstration]) -> KnowledgeGraph {
    let mut g = KnowledgeGraph::default();
    for d in demonstrations {
        g.nodes.insert(d.issue.id.clone());
        g.embeddings
            .insert(d.issue.id.clone(), create_embedding_for_issue(&d.issue));
    }
    for i in 0..demonstrations.len() {
        for j in (i + 1)..demonstrations.len() {
            let s = calculate_similarity_score(&demonstrations[i].issue, &demonstrations[j].issue);
            if s > 0.3 {
                g.edges.push((
                    demonstrations[i].issue.id.clone(),
                    demonstrations[j].issue.id.clone(),
                    s,
                ));
            }
        }
    }
    g
}

/// Julia `cluster_nodes`: greedy nearest-centroid grouping into at most
/// `n_clusters` clusters by embedding distance (the source used a simple
/// clustering pass; MLJ-grade clustering is out of scope and not faked —
/// this is the elementary algorithm, labelled as such).
pub fn cluster_nodes(
    embeddings: &BTreeMap<String, Vec<f64>>,
    n_clusters: usize,
) -> BTreeMap<i64, Vec<String>> {
    if n_clusters == 0 {
        return BTreeMap::new();
    }
    let mut clusters: BTreeMap<i64, Vec<String>> = BTreeMap::new();
    let mut centroids: Vec<Vec<f64>> = Vec::new();
    for (id, emb) in embeddings {
        let mut best: Option<(usize, f64)> = None;
        for (ci, c) in centroids.iter().enumerate() {
            let d: f64 = emb
                .iter()
                .zip(c.iter())
                .map(|(a, b)| (a - b) * (a - b))
                .sum();
            if best.map(|(_, bd)| d < bd).unwrap_or(true) {
                best = Some((ci, d));
            }
        }
        let idx = match best {
            Some((ci, _))
                if centroids.len() >= n_clusters || best.map(|(_, d)| d < 1.0).unwrap_or(false) =>
            {
                ci
            }
            _ => {
                centroids.push(emb.clone());
                centroids.len() - 1
            }
        };
        clusters.entry(idx as i64).or_default().push(id.clone());
    }
    clusters
}

/// Julia `find_similar_demonstrations`: top-k graph nodes by embedding
/// distance to the issue's embedding (ascending distance).
pub fn find_similar_demonstrations(
    graph: &KnowledgeGraph,
    issue: &Issue,
    k: usize,
) -> Vec<(String, f64)> {
    let target = create_embedding_for_issue(issue);
    let mut scored: Vec<(String, f64)> = graph
        .embeddings
        .iter()
        .map(|(id, emb)| {
            let d: f64 = emb
                .iter()
                .zip(target.iter())
                .map(|(a, b)| (a - b) * (a - b))
                .sum::<f64>()
                .sqrt();
            (id.clone(), d)
        })
        .collect();
    scored.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
    scored.truncate(k);
    scored
}

/// Julia `norm(v)`.
pub fn norm(v: &[f64]) -> f64 {
    v.iter().map(|x| x * x).sum::<f64>().sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn issue(id: &str, title: &str, tags: &[&str]) -> Issue {
        Issue {
            id: id.into(),
            title: title.into(),
            description: "d".into(),
            complexity: "medium".into(),
            category: "code".into(),
            tags: tags.iter().map(|s| s.to_string()).collect(),
            created_at: 0.0,
            priority: 1,
            estimated_hours: 4.0,
        }
    }
    fn traj(success: bool) -> Trajectory {
        Trajectory {
            id: "t1".into(),
            issue_id: "i1".into(),
            agent_id: 1,
            tool_calls: vec![
                ToolCall {
                    tool_name: "read".into(),
                    parameters: BTreeMap::new(),
                    result: serde_json::Value::Null,
                    timestamp: 0.0,
                    success: true,
                },
                ToolCall {
                    tool_name: "edit".into(),
                    parameters: BTreeMap::new(),
                    result: serde_json::Value::Null,
                    timestamp: 0.0,
                    success: true,
                },
                ToolCall {
                    tool_name: "read".into(),
                    parameters: BTreeMap::new(),
                    result: serde_json::Value::Null,
                    timestamp: 0.0,
                    success: true,
                },
            ],
            files_checked: vec![],
            files_modified: vec!["a.rs".into()],
            code_written: BTreeMap::new(),
            review_steps: vec!["review".into()],
            total_time: 2.0,
            success,
            etd_value: 10.0,
        }
    }

    #[test]
    fn jaccard_basics() {
        assert_eq!(
            jaccard_similarity(&["a".into(), "b".into()], &["b".into(), "c".into()]),
            1.0 / 3.0
        );
        assert_eq!(jaccard_similarity(&[], &[]), 0.0);
    }

    #[test]
    fn identical_issues_score_one() {
        let i = issue("i1", "fix bug", &["x"]);
        assert_eq!(calculate_similarity_score(&i, &i), 1.0);
    }

    #[test]
    fn tool_pairs_counted() {
        let seq: Vec<String> = traj(true)
            .tool_calls
            .iter()
            .map(|c| c.tool_name.clone())
            .collect();
        let pairs = identify_tool_patterns(&seq);
        assert_eq!(pairs[&("read".to_string(), "edit".to_string())], 1);
        assert_eq!(pairs[&("edit".to_string(), "read".to_string())], 1);
    }

    #[test]
    fn failed_trajectory_scores_zero() {
        assert_eq!(evaluate_solution(&traj(false), &issue("i1", "t", &[])), 0.0);
        assert!(evaluate_solution(&traj(true), &issue("i1", "t", &[])) > 0.0);
    }

    #[test]
    fn graph_edges_for_similar_demos() {
        let d1 = create_demonstration(1, &issue("i1", "fix bug", &["x"]), &traj(true));
        let d2 = create_demonstration(1, &issue("i2", "fix bug", &["x"]), &traj(true));
        let g = build_knowledge_graph(&[d1, d2]);
        assert_eq!(g.nodes.len(), 2);
        assert_eq!(g.edges.len(), 1);
        let similar = find_similar_demonstrations(&g, &issue("i1", "fix bug", &["x"]), 1);
        assert_eq!(similar.len(), 1);
    }

    #[test]
    fn variations_and_mutation_are_seeded() {
        let mut rng = Rng::new(3);
        let vars = generate_similar_issues(&issue("i1", "title", &[]), 4, &mut rng);
        assert_eq!(vars.len(), 4);
        assert_eq!(vars[0].id, "i1-var1");
        let mut rng = Rng::new(3);
        assert_eq!(mutate_text("abc", 0.0, &mut rng), "abc");
    }
}
