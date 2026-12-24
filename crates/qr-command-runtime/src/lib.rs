//! qr-command-runtime — the SDLC command runtime.
//!
//! Rust rewrite of five Julia TOOL sources from
//! `010_function-patterns/`:
//!
//! | Julia source | Module |
//! |---|---|
//! | `commands/shared/sdlc_types.jl` (`SDLCTypes`) | [`sdlc_types`] |
//! | `commands/shared/team_protocols.jl` (`TeamProtocols`) | [`team_protocols`] |
//! | `commands/shared/enterprise_utils.jl` (`EnterpriseUtils`) | [`enterprise_utils`] |
//! | `agent_adapters/claude_adapter.jl` (`ClaudeAdapter`) | [`claude_adapter`] |
//! | `commands/warp_speed_commands.jl` (`WarpSpeedCommands`) | [`warp_speed_commands`] |
//!
//! Dependencies per the meta-framework architecture §6.1:
//! `qr-protocol` (the universal command protocol the adapters
//! implement) and `qr-etd-core` (ETD calculation, hashing, RNG).
//! (`commands/shared/etd_foundation.jl` from the same folder belongs
//! to `qr-etd-core` per §6.1 and is not duplicated here.)
//!
//! The Warp-Speed adapter's handlers delegate to the Warp-Speed
//! revenue/terminal modules, which are W3 part C's crates
//! (`qr-warp-revenue`, `qr-warp-terminal`) and do not exist yet; they
//! sit behind the trait surfaces in [`warp_speed_commands`] with
//! documented unavailable stubs — see that module.

pub mod claude_adapter;
pub mod enterprise_utils;
pub mod sdlc_types;
pub mod team_protocols;
pub mod warp_speed_commands;

pub use claude_adapter::ClaudeCodeAdapter;
pub use enterprise_utils::{ComplianceValidator, Logger, PerformanceMonitor, SecurityContext};
pub use sdlc_types::{ProjectMetrics, SdlcPhase, TeamRole};
pub use team_protocols::{Team, TeamMember, Workflow};
pub use warp_speed_commands::{initialize_warp_speed_commands, WarpSpeedAdapter};
