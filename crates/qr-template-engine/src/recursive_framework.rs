//! Port of `010_template-patterns/recursive_framework.jl`.
//!
//! One structural deviation, forced by Rust ownership: the Julia
//! `RecursiveContext` carries a `parent` back-pointer to a mutable parent.
//! A tree node that owns its children cannot also hold an owning parent
//! pointer without reference cycles, so this port omits the back-pointer —
//! navigation is downward through `children`, and `depth` records the level
//! the parent pointer would have implied. Everything else — the quantum
//! state decay formulas, transformation rules, the 3-child cap, the
//! coherence update — is the source's logic. The source's `should_recurse`
//! draws `rand()`; here an explicit RNG is threaded through.

use std::collections::HashMap;
use std::fmt;

use crate::num::mean;
use crate::rng::{now_epoch_secs, Rng};
use crate::sha256::sha256_hex;

/// The `data::Any` payload of a context node, typed by the cases the
/// source's `generate_transformations` distinguishes.
#[derive(Debug, Clone, PartialEq)]
pub enum ContextData {
    Text(String),
    Number(f64),
    /// Any other value, carried by its string form (as the source's
    /// fallback branch stringifies it).
    Other(String),
}

impl fmt::Display for ContextData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ContextData::Text(s) => write!(f, "{s}"),
            ContextData::Number(n) => write!(f, "{n}"),
            ContextData::Other(s) => write!(f, "{s}"),
        }
    }
}

/// The node's metadata dict, typed (Julia: `metadata::Dict{Symbol, Any}`).
#[derive(Debug, Clone, PartialEq)]
pub struct ContextMetadata {
    /// Epoch seconds (Julia: `DateTime`).
    pub created_at: i64,
    pub recursion_limit: usize,
    pub optimization_enabled: bool,
}

/// A self-referential context structure with quantum properties
/// (Julia `RecursiveContext`; see the module docs on the omitted parent
/// back-pointer).
#[derive(Debug, Clone)]
pub struct RecursiveContext {
    pub data: ContextData,
    pub children: Vec<RecursiveContext>,
    pub depth: usize,
    pub quantum_state: HashMap<String, f64>,
    pub blockchain_hash: String,
    pub metadata: ContextMetadata,
}

impl RecursiveContext {
    /// Julia inner constructor: quantum state decays with depth —
    /// coherence 1 − 0.05·depth, entanglement min(1, 0.1·depth),
    /// superposition exp(−0.1·depth).
    pub fn new(data: ContextData, depth: usize) -> Self {
        let quantum_state = HashMap::from([
            ("coherence".to_string(), 1.0 - 0.05 * depth as f64),
            ("entanglement".to_string(), (0.1 * depth as f64).min(1.0)),
            ("superposition".to_string(), (-0.1 * depth as f64).exp()),
        ]);
        RecursiveContext {
            blockchain_hash: sha256_hex(&format!("{data}{depth}{}", now_epoch_secs())),
            data,
            children: Vec::new(),
            depth,
            quantum_state,
            metadata: ContextMetadata {
                created_at: now_epoch_secs(),
                recursion_limit: 100,
                optimization_enabled: true,
            },
        }
    }

    /// Julia `should_recurse`.
    fn should_recurse(&self, rng: &mut Rng) -> bool {
        self.quantum_state["coherence"] >= 0.3
            && self.depth < self.metadata.recursion_limit
            && rng.next_f64() < self.quantum_state["superposition"]
    }

    /// Julia `update_quantum_state!`: entanglement becomes the mean of the
    /// children's, coherence takes a 5%-per-child branching penalty.
    fn update_quantum_state(&mut self) {
        if !self.children.is_empty() {
            let child_entanglements: Vec<f64> = self
                .children
                .iter()
                .map(|c| c.quantum_state["entanglement"])
                .collect();
            let branching_penalty = 0.05 * self.children.len() as f64;
            self.quantum_state
                .insert("entanglement".to_string(), mean(&child_entanglements));
            let coherence = self.quantum_state["coherence"] * (1.0 - branching_penalty);
            self.quantum_state
                .insert("coherence".to_string(), coherence);
        }
    }
}

/// The source's `generate_transformations`.
pub fn generate_transformations(data: &ContextData, depth: usize) -> Vec<ContextData> {
    match data {
        ContextData::Text(s) => vec![
            ContextData::Text(format!("Expanded: {s}")),
            ContextData::Text(format!("Refined: {s}")),
        ],
        ContextData::Number(n) => vec![ContextData::Number(n * 1.618), ContextData::Number(n * n)],
        ContextData::Other(s) => vec![ContextData::Other(format!("Transform({depth}): {s}"))],
    }
}

/// Create a recursive context tree with quantum properties
/// (Julia `create_recursive_context`, default max depth 10).
pub fn create_recursive_context(
    data: ContextData,
    max_depth: usize,
    rng: &mut Rng,
) -> Option<RecursiveContext> {
    fn build(
        data: ContextData,
        current_depth: usize,
        max_depth: usize,
        rng: &mut Rng,
    ) -> Option<RecursiveContext> {
        if current_depth > max_depth {
            return None;
        }
        let mut context = RecursiveContext::new(data.clone(), current_depth);
        if context.should_recurse(rng) {
            let transformations = generate_transformations(&data, current_depth);
            for transformed in transformations {
                if let Some(child) = build(transformed, current_depth + 1, max_depth, rng) {
                    context.children.push(child);
                }
                if context.children.len() >= 3 {
                    break;
                }
            }
        }
        context.update_quantum_state();
        Some(context)
    }
    build(data, 0, max_depth, rng)
}

/// Total nodes in a context tree (Julia `count_nodes`).
pub fn count_nodes(context: &RecursiveContext) -> usize {
    1 + context.children.iter().map(count_nodes).sum::<usize>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quantum_state_decays_with_depth() {
        let ctx = RecursiveContext::new(ContextData::Text("root".into()), 4);
        assert!((ctx.quantum_state["coherence"] - 0.8).abs() < 1e-12);
        assert!((ctx.quantum_state["entanglement"] - 0.4).abs() < 1e-12);
        assert!((ctx.quantum_state["superposition"] - (-0.4f64).exp()).abs() < 1e-12);
    }

    #[test]
    fn transformations_match_source() {
        let t = generate_transformations(&ContextData::Text("x".into()), 0);
        assert_eq!(
            t,
            vec![
                ContextData::Text("Expanded: x".into()),
                ContextData::Text("Refined: x".into())
            ]
        );
        let n = generate_transformations(&ContextData::Number(2.0), 0);
        assert_eq!(
            n,
            vec![ContextData::Number(3.236), ContextData::Number(4.0)]
        );
    }

    #[test]
    fn tree_builds_and_counts() {
        let mut rng = Rng::new(11);
        let root = create_recursive_context(ContextData::Text("seed".into()), 3, &mut rng)
            .expect("root at depth 0 always builds");
        assert_eq!(root.depth, 0);
        assert!(count_nodes(&root) >= 1);
        // Depth cap: no node deeper than max_depth.
        fn max_depth(ctx: &RecursiveContext) -> usize {
            ctx.children
                .iter()
                .map(max_depth)
                .max()
                .unwrap_or(ctx.depth)
                .max(ctx.depth)
        }
        assert!(max_depth(&root) <= 3);
    }
}
