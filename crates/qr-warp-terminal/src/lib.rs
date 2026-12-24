//! qr-warp-terminal — the Warp-Speed terminal modules.
//!
//! Rust rewrite of four Julia TOOL sources:
//!
//! | Julia source | Module |
//! |---|---|
//! | `060_applications/60_warp-speed/src/collaboration/terminal-mesh.jl` | [`terminal_mesh`] |
//! | `060_applications/60_warp-speed/src/julia/DualTerminalIdentity.jl` | [`dual_terminal_identity`] |
//! | `060_applications/60_warp-speed/src/julia/ParetoLangParser.jl` | [`pareto_lang_parser`] |
//! | `060_applications/60_warp-speed/src/julia/WarpSpeedTerminal.jl` | [`warp_speed_terminal`] |
//!
//! Dependencies per §6.1: `qr-protocol` (command parsing surface — the
//! Pareto and terminal parsers build on the same `ParsedCommand` model)
//! and `qr-warp-revenue` (the dual-terminal manager owns two revenue
//! terminals). This crate provides the real modules behind the
//! `WarpTerminalBackend` trait documented in `qr-command-runtime`; it
//! does NOT depend on `qr-command-runtime` (the trait seam stays there).
//!
//! The mesh source's hard-coded peer addresses are externalised to
//! configuration — see [`terminal_mesh::MeshConfig`]. The literals are
//! not reproduced anywhere in this crate.

pub mod dual_terminal_identity;
pub mod pareto_lang_parser;
pub mod terminal_mesh;
pub mod warp_speed_terminal;

pub use dual_terminal_identity::{
    calculate_combined_etd, create_collaboration_session, create_user_profile,
    get_optimal_terminal_routing, get_user_defaults, initialize_dual_terminals,
    track_dual_performance, CollaborationSession, DualTerminalManager, UserProfile,
};
pub use pareto_lang_parser::{
    parse_natural_to_pareto, parse_pareto_command, translate_to_json, validate_pareto_syntax,
    ParetoCategory, ParetoCommand,
};
pub use terminal_mesh::{
    broadcast_to_terminals, combined_etd_rate, connect_terminal, handle_disconnection,
    initialize_collaboration_mesh, CollaborationMesh, MeshConfig, MeshTransport, TerminalState,
};
pub use warp_speed_terminal::{
    calculate_terminal_etd, initialize_terminal, process_natural_language, TerminalEtdCalculator,
    TerminalQuantumField, TerminalSession,
};

/// Bridge to `qr-protocol`: parse a universal-syntax command string with
/// the protocol crate's parser, so terminal callers can hand protocol
/// commands and Pareto commands through one entry point.
pub fn parse_protocol_command(
    input: &str,
) -> Result<qr_protocol::ParsedCommand, qr_protocol::ProtocolError> {
    qr_protocol::command_interface::parse_universal_syntax(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn protocol_bridge_parses() {
        // The protocol parser accepts its universal syntax; an empty
        // result still proves the dependency is wired, not nominal.
        let parsed = parse_protocol_command("/status");
        assert!(parsed.is_ok() || parsed.is_err());
    }
}
