//! qr-rainforest-core — the Rainforest core of SupercomputerProgramming.
//!
//! Rust rewrite of the crate-root surface in `SOURCE/`:
//!
//! | Julia source | Module |
//! |---|---|
//! | `SOURCE/SupercomputerProgramming.jl` (crate root) | this file |
//! | `SOURCE/core/rainforest_core.jl` | [`rainforest_core`] |
//! | `SOURCE/learning/demonstration_learning.jl` | [`demonstration_learning`] |
//! | `SOURCE/utils/python_bridge.jl` | [`python_bridge`] (FFI boundary) |
//!
//! The Julia root also included `SOURCE/quantum/quantum_dynamics.jl` and
//! `SOURCE/blockchain/blockchain_integration.jl`; per §6 those are not
//! members of this crate (blockchain integration is §6.2 structured data;
//! chain clients live in `qr-web3-chains`, which this crate depends on
//! alongside `qr-template-engine`, per the §6.1 dependency graph).
//!
//! The root's `__init__` warmed a Python env, blockchain networks and a
//! quantum backend; [`initialize`] reports each subsystem's real state
//! instead of performing side effects that cannot exist here.

pub mod demonstration_learning;
pub mod python_bridge;
pub mod rainforest_core;

pub use demonstration_learning::{
    build_knowledge_graph, calculate_similarity_score, cluster_nodes, create_demonstration,
    create_embedding_for_issue, evaluate_solution, find_similar_demonstrations,
    generate_similar_issues, identify_tool_patterns, jaccard_similarity, mutate_text, norm,
    Demonstration, Issue, IssueTracker, KnowledgeGraph, ToolCall, Trajectory,
};
pub use python_bridge::{
    BridgeCapabilities, BridgeError, PyTorchBridge, PythonBridge, TransformersBridge,
    UnavailablePythonBridges, Web3PyBridge,
};
pub use rainforest_core::{
    connect_to_mycorrhiza, digest_hex, draw_nutrients, exchange_nutrients,
    extract_demonstration_patterns, germinate_context, grow_to_maturity, is_mature, photosynthesis,
    promote_to_tree, similarity, ContextSapling, ContextSeed, Graph, MatureContext,
    MycorrhizalNetwork, RainforestLayer, Rng, UnifiedField,
};

/// Initialisation report replacing the Julia root's `__init__` side
/// effects. Every flag reflects what is actually linked in this crate.
#[derive(Debug, Clone, PartialEq)]
pub struct RainforestInit {
    pub python_bridge_linked: bool,
    pub web3_chains_linked: bool,
    pub template_engine_linked: bool,
}

/// Julia `SupercomputerProgramming.__init__()`, as a report: the Python
/// bridge is an unlinked FFI surface ([`python_bridge`]); the Web3 chain
/// clients and template engine are real workspace dependencies.
pub fn initialize() -> RainforestInit {
    // Touch the dependency surfaces so the linkage is genuine, not nominal:
    // the template engine's scoring and the chain clients' presets exist.
    let _ = std::mem::size_of::<qr_template_engine::QuantumScoringContext>();
    let _ = qr_web3_chains::ethereum_mainnet().name;
    RainforestInit {
        python_bridge_linked: false,
        web3_chains_linked: true,
        template_engine_linked: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn init_reports_honest_linkage() {
        let init = initialize();
        assert!(!init.python_bridge_linked);
        assert!(init.web3_chains_linked);
        assert!(init.template_engine_linked);
    }
}
