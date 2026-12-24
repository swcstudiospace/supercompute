//! qr-warp-revenue — Warp-Speed revenue modules.
//!
//! Rust rewrite of five Julia TOOL sources in
//! `060_applications/60_warp-speed/src/julia/`:
//!
//! | Julia source | Module |
//! |---|---|
//! | `ProductionRevenue.jl` | [`production_revenue`] |
//! | `QuantumETD.jl` | [`quantum_etd`] |
//! | `RevenueScience.jl` | [`revenue_science`] |
//! | `ValueMaximizer.jl` | [`value_maximizer`] |
//! | `WarpSpeedRevenue.jl` | [`warp_speed_revenue`] |
//!
//! Dependency: `qr-etd-core` only (per §6.1). The canonical ETD formula
//! lives there; this crate's "quantum ETD" calculations are the source's
//! recorded VARIANT family (see [`quantum_etd`]) and never redefine it.
//! For reference, the canonical value is re-exported untouched:
//! [`canonical_etd_value`] delegates to `qr_etd_core::etd_value`.
//!
//! This crate provides the real modules behind the trait seam documented
//! in `qr-command-runtime` (`WarpRevenueBackend` /
//! `RevenueScientistBackend`); per the design it does NOT depend on
//! `qr-command-runtime` — the seam stays documented there.

pub mod production_revenue;
pub mod quantum_etd;
pub mod revenue_science;
pub mod value_maximizer;
pub mod warp_speed_revenue;

pub use production_revenue::{
    calculate_base_etd, calculate_production_etd, deploy_revenue_strategies,
    get_production_metrics, initialize_production_system, project_exponential_growth, EtdPredictor,
    LinearEtdPredictor, ProductionRevenueEngine, UnavailableMlPredictor,
};
pub use quantum_etd::{
    calculate_quantum_multiplier, get_consciousness_factor, initialize_quantum_processor,
    ConsciousnessLevel, QuantumETDProcessor, QuantumField,
};
pub use revenue_science::{
    conduct_revenue_experiment, initialize_revenue_scientist, EtdModel, EtdModelTrainer,
    OlsTrainer, RevenueExperiment, RevenueLaboratory, RevenueScientist, UnavailableMlTrainer,
};
pub use value_maximizer::{
    calculate_symbolic_value_multiplier, initialize_value_symbolizer, SymbolicValue,
    ValueSymbolizer, ValueTransformation,
};
pub use warp_speed_revenue::{
    classify_command_etd_value, execute_revenue_command, get_revenue_metrics,
    initialize_revenue_terminal, project_annual_revenue, EtdTracker, MonetizationEngine,
    RevenueCommand, RevenueTerminal,
};

/// The canonical ETD formula, delegated to `qr-etd-core` — included only
/// so callers can contrast variant-family results with the canonical one.
pub fn canonical_etd_value(t_traditional: f64, t_enhanced: f64, rate: f64) -> f64 {
    qr_etd_core::etd_value(t_traditional, t_enhanced, rate)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_delegation_agrees_with_etd_core() {
        assert_eq!(canonical_etd_value(40.0, 2.7, 150.0), 5595.0);
    }
}
