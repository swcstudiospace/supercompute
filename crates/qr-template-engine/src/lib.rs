//! qr-template-engine — the Quantum Rainforest template patterns.
//!
//! Rust rewrite of the fourteen TOOL modules in `010_template-patterns/`:
//!
//! | Julia source | Module |
//! |---|---|
//! | `attractor_detection.jl` | [`attractor_detection`] |
//! | `boundary_dynamics.jl` | [`boundary_dynamics`] |
//! | `context_audit.jl` | [`context_audit`] |
//! | `control_loop.jl` | [`control_loop`] |
//! | `emergence_metrics.jl` | [`emergence_metrics`] |
//! | `field_protocol_shells.jl` | [`field_protocol_shells`] |
//! | `prompt_program_template.jl` | [`prompt_program_template`] |
//! | `quantum_context_metrics.jl` | [`quantum_context_metrics`] |
//! | `recursive_framework.jl` | [`recursive_framework`] |
//! | `resonance_measurement.jl` | [`resonance_measurement`] |
//! | `scoring_functions.jl` | [`scoring_functions`] |
//! | `shell_runner.jl` | [`shell_runner`] |
//! | `symbolic_residue_tracker.jl` | [`symbolic_residue_tracker`] |
//! | `unified_field_engine.jl` | [`unified_field_engine`] |
//!
//! (`fix_julia_syntax.jl` and `verify_julia_conversion.jl` from the same
//! folder belong to `qr-repo-tools` per the architecture §6.1.)
//!
//! The Julia modules lean on PythonCall (scikit-learn, sentence-transformers,
//! sympy), DifferentialEquations, FFTW and CUDA. Where a dependency has no
//! in-scope Rust equivalent, the affected module models the API surface and
//! documents its substitution at the top of its file — KMeans and the DFT
//! are implemented directly; the sentence-transformer embedder is a trait
//! with a deterministic stand-in; symbolic simplification is the one true
//! stub (expressions pass through unsimplified, pattern analysis is real).

pub mod attractor_detection;
pub mod boundary_dynamics;
pub mod context_audit;
pub mod control_loop;
pub mod emergence_metrics;
pub mod field_protocol_shells;
pub mod num;
pub mod prompt_program_template;
pub mod quantum_context_metrics;
pub mod recursive_framework;
pub mod resonance_measurement;
pub mod rng;
pub mod scoring_functions;
pub mod sha256;
pub mod shell_runner;
pub mod symbolic_residue_tracker;
pub mod unified_field_engine;

pub use attractor_detection::AttractorDetector;
pub use boundary_dynamics::BoundaryDynamics;
pub use context_audit::ContextAuditor;
pub use control_loop::{QuantumControlLoop, QuantumModelInterface};
pub use emergence_metrics::EmergenceAnalyzer;
pub use field_protocol_shells::{
    AttractorShell, EmergenceShell, FieldProtocolShell, ResonanceShell, ShellResult,
};
pub use prompt_program_template::{compile_prompt_program, PromptProgram};
pub use quantum_context_metrics::{QuantumGate, QuantumMetrics};
pub use recursive_framework::{create_recursive_context, ContextData, RecursiveContext};
pub use resonance_measurement::ResonanceMeasurement;
pub use scoring_functions::{comprehensive_score, QuantumScoringContext};
pub use shell_runner::ShellRunner;
pub use symbolic_residue_tracker::SymbolicResidueTracker;
pub use unified_field_engine::{UnifiedField, UnifiedFieldEngine};
