//! qr-protocol — the Universal Command Protocol.
//!
//! Rust rewrite of the four Julia TOOL sources in
//! `010_function-patterns/universal_protocol/`:
//!
//! | Julia source | Module |
//! |---|---|
//! | `command_interface.jl` (`SupercomputeCommands`) | [`command_interface`] |
//! | `identity_protocol.jl` (`IdentityProtocol`) | [`identity_protocol`] |
//! | `unified_slash_command.jl` (`UnifiedSlashCommand`) | [`unified_slash_command`] |
//! | `unified_router.jl` (`UnifiedRouter`) | [`unified_router`] |
//!
//! Dependencies per the meta-framework architecture §6.1:
//! `qr-etd-core` for the canonical ETD value type (the protocol's own
//! richer [`command_interface::EtdValue`] breakdown converts to and from
//! [`qr_etd_core::EtdValue`]) and `qr-template-engine` for shell
//! execution (the parsed `!cmd` commands run through its
//! `shell_runner`).
//!
//! Substitutions, all documented at the site:
//! - Julia `Dict{String,Any}` payloads are `serde_json::Value` objects;
//!   parsed commands are the typed [`command_interface::ParsedCommand`].
//! - Julia `DateTime` is epoch seconds (`i64`).
//! - The sources' PythonCall / HTTP / Distributed dependencies have no
//!   ported surface: nothing in these four files calls them for logic
//!   (the Python bridge was an `__init__` log line only).
//! - `unified_slash_command.jl`'s `AlignmentCommand` module is not a
//!   TOOL source (its command spec is GUIDANCE data, §6.2); alignment
//!   execution sits behind the [`unified_slash_command::AlignmentExecutor`]
//!   trait with a documented unavailable stub.
//! - The category-theory types (`Functor`, `NaturalTransformation`) are
//!   ported as data-carrying structs; Julia's parametric abstract types
//!   have no Rust equivalent beyond that.

pub mod command_interface;
pub mod identity_protocol;
pub mod unified_router;
pub mod unified_slash_command;

pub use command_interface::{
    AdapterRegistry, BlockchainRecord, EtdValue, JuliaCommandResult, ParsedCommand, ProtocolError,
    QuantumMetrics, UniversalCommandAdapter, Web3Flags,
};
pub use identity_protocol::{Identity, IdentityDeclaration, IdentityEvolution, IdentityNetwork};
pub use unified_slash_command::{ConsciousnessLevel, UnifiedAdapter};
