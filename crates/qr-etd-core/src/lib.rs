//! qr-etd-core — Engineering Time Diverted (ETD) core.
//!
//! Rust rewrite of two Julia TOOL sources:
//! - `010_function-patterns/lib/etd_calculator.jl` (module `ETDCalculation`)
//! - `010_function-patterns/commands/shared/etd_foundation.jl` (module `ETDFoundation`)
//!
//! The canonical ETD definition (meta-framework architecture §5, sourced from
//! `000_foundations/00_CONCEPTUAL_FRAMEWORKS.md`) is:
//!
//! ```text
//! ETD = (T_traditional − T_enhanced) × Rate
//! ```
//!
//! Both Julia modules are ported faithfully: the calculator's richer
//! multiplier model lives in [`calculator`], the foundation's hour-based
//! model with blockchain-proof structures lives in [`foundation`]. Where the
//! Julia code used `DateTime`, timestamps are epoch seconds (`i64`); where it
//! used the global RNG, a seeded in-crate generator ([`rng`]) is used so the
//! behaviour is reproducible.

pub mod calculator;
pub mod foundation;
pub mod rng;
pub mod sha256;

pub use calculator::{
    calculate_etd, generate_etd_report, project_annual_value, EtdCalculator, EtdContext,
    EtdMetrics, EtdReport,
};
pub use foundation::{
    calculate_etd_hours, create_expchain_transaction, create_quantum_etd_state,
    generate_blockchain_proof, get_final_etd_hours, get_stablecoin_value_aud,
    initialize_australian_stablecoin_foundation, validate_etd_quantum_state,
    AustralianStablecoinFoundation, BlockchainProof, EtdFoundationError, EtdHourCalculation,
    ExpChainTransaction, QuantumEtdState,
};

/// The canonical ETD formula: `ETD = (T_traditional − T_enhanced) × Rate`.
///
/// Worked examples from `000_foundations/00_CONCEPTUAL_FRAMEWORKS.md`
/// (at a $150/hr rate): design 40h → 2.7h = $5,595; simulation 200h → 1h =
/// $29,850; QA 100h → 0.3h = $14,955. These are the source's own figures,
/// labelled there as hypothetical projections.
pub fn etd_value(t_traditional: f64, t_enhanced: f64, rate: f64) -> f64 {
    (t_traditional - t_enhanced) * rate
}

/// An ETD value with its inputs retained — the `ETDValue` type that
/// downstream crates (e.g. `qr-protocol`) build on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EtdValue {
    pub t_traditional: f64,
    pub t_enhanced: f64,
    pub rate: f64,
    pub value: f64,
}

impl EtdValue {
    pub fn new(t_traditional: f64, t_enhanced: f64, rate: f64) -> Self {
        EtdValue {
            t_traditional,
            t_enhanced,
            rate,
            value: etd_value(t_traditional, t_enhanced, rate),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_formula_worked_examples() {
        // 000_foundations/00_CONCEPTUAL_FRAMEWORKS.md worked table, $150/hr.
        assert_eq!(etd_value(40.0, 2.7, 150.0), 5595.0);
        assert_eq!(etd_value(200.0, 1.0, 150.0), 29850.0);
        assert_eq!(etd_value(100.0, 0.3, 150.0), 14955.0);
    }

    #[test]
    fn etd_value_struct_agrees() {
        let v = EtdValue::new(40.0, 2.7, 150.0);
        assert_eq!(v.value, 5595.0);
        assert_eq!(v.rate, 150.0);
    }
}
