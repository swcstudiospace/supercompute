//! `060_applications/60_warp-speed/src/julia/ProductionRevenue.jl`
//! (module `ProductionRevenue`): the production engine combining base ETD
//! classification, the quantum variant multiplier, the symbolic
//! multiplier and adaptive production multipliers.
//!
//! Flux.jl ML models (`create_etd_prediction_model`, the RL agent and the
//! pattern/policy/value networks) are heavy-ecosystem internals: they
//! become the [`EtdPredictor`] trait with an honest unavailable stub and
//! a real linear predictor. NFT/DeFi side-effect checks from the source
//! become pure threshold predicates — no chain calls are faked.

use crate::quantum_etd::{calculate_quantum_multiplier, ConsciousnessLevel, QuantumETDProcessor};
use crate::value_maximizer::{
    calculate_symbolic_value_multiplier, initialize_value_symbolizer, ValueSymbolizer,
};
use std::collections::BTreeMap;

/// Julia `calculate_base_etd(command, level)`: production classification
/// table, verbatim values from the source. (The consciousness level does
/// not change the base in the source either.)
pub fn calculate_base_etd(command: &str, _level: ConsciousnessLevel) -> f64 {
    let lower = command.to_lowercase();
    if ["omega", "transcendent", "universal"]
        .iter()
        .any(|w| lower.contains(w))
    {
        250_000.0
    } else if ["quantum", "superposition", "entangle"]
        .iter()
        .any(|w| lower.contains(w))
    {
        100_000.0
    } else if ["consciousness", "awareness", "enlighten"]
        .iter()
        .any(|w| lower.contains(w))
    {
        75_000.0
    } else if ["analyze", "generate", "create", "design"]
        .iter()
        .any(|w| lower.contains(w))
    {
        50_000.0
    } else if ["optimize", "enhance", "improve"]
        .iter()
        .any(|w| lower.contains(w))
    {
        35_000.0
    } else if ["complex", "advanced", "sophisticated"]
        .iter()
        .any(|w| lower.contains(w))
    {
        25_000.0
    } else if ["collaborate", "coordinate", "synchronize"]
        .iter()
        .any(|w| lower.contains(w))
    {
        20_000.0
    } else {
        10_000.0
    }
}

/// ML predictor surface (Flux `Chain` in the source).
pub trait EtdPredictor {
    /// Julia `predict_etd_multiplier(model, features)`.
    fn predict_etd_multiplier(&self, features: &[f64]) -> f64;
}

/// Linear predictor: multiplier = clamp(1 + w·features, 0.5, 3.0). A real,
/// documented elementary model standing in for the Flux chain's I/O
/// contract — not a claim of ML equivalence.
#[derive(Debug, Clone, PartialEq)]
pub struct LinearEtdPredictor {
    pub weights: Vec<f64>,
}
impl EtdPredictor for LinearEtdPredictor {
    fn predict_etd_multiplier(&self, features: &[f64]) -> f64 {
        let dot: f64 = self
            .weights
            .iter()
            .zip(features.iter())
            .map(|(w, f)| w * f)
            .sum();
        (1.0 + dot).clamp(0.5, 3.0)
    }
}

/// Honest stub for the Flux/RL model zoo.
#[derive(Debug, Clone, Copy, Default)]
pub struct UnavailableMlPredictor;
impl EtdPredictor for UnavailableMlPredictor {
    fn predict_etd_multiplier(&self, _features: &[f64]) -> f64 {
        1.0
    } // neutral: no ML adjustment claimed
}

/// Julia `extract_ml_features`: [command length/1000, word count/10,
/// consciousness level/5, context size/10] — the source's feature shape,
/// documented in this port's terms.
pub fn extract_ml_features(
    command: &str,
    _user_identity: &str,
    level: ConsciousnessLevel,
    context: &BTreeMap<String, serde_json::Value>,
) -> Vec<f64> {
    vec![
        command.len() as f64 / 1000.0,
        command.split_whitespace().count() as f64 / 10.0,
        level.as_int() as f64 / 5.0,
        context.len() as f64 / 10.0,
    ]
}

/// Julia `ProductionRevenueEngine` (mutable) + `OptimizedETDCalculator` +
/// `RevenueMLModel`, merged into the fields the functions use.
#[derive(Debug, Clone, PartialEq)]
pub struct ProductionRevenueEngine {
    pub quantum_processor: QuantumETDProcessor,
    pub symbolic_value_processor: ValueSymbolizer,
    pub etd_predictor_weights: Vec<f64>,
    pub consciousness_amplifier: BTreeMap<String, f64>,
    pub adaptive_multipliers: BTreeMap<String, f64>,
    pub production_metrics: BTreeMap<String, f64>,
    pub strategies_deployed: Vec<String>,
    pub nft_creation_threshold: f64,
}

impl ProductionRevenueEngine {
    fn predictor(&self) -> LinearEtdPredictor {
        LinearEtdPredictor {
            weights: self.etd_predictor_weights.clone(),
        }
    }
}

/// Julia `initialize_production_system(config)`: amplifier table from the
/// consciousness factors (ALPHA 1.0 … OMEGA 3.0 in the source's amplifier),
/// adaptive multipliers collaboration 1.25 / production 1.1.
pub fn initialize_production_system(
    _config: &BTreeMap<String, serde_json::Value>,
) -> ProductionRevenueEngine {
    let mut amplifier = BTreeMap::new();
    for (name, v) in [
        ("ALPHA", 1.0),
        ("BETA", 1.25),
        ("GAMMA", 1.5),
        ("DELTA", 2.0),
        ("OMEGA", 3.0),
    ] {
        amplifier.insert(name.into(), v);
    }
    let mut adaptive = BTreeMap::new();
    adaptive.insert("collaboration_multiplier".into(), 1.25);
    adaptive.insert("production_multiplier".into(), 1.1);
    adaptive.insert("efficiency_multiplier".into(), 1.0);
    let mut metrics = BTreeMap::new();
    metrics.insert("etd_rate_per_second".into(), 0.0);
    metrics.insert("efficiency_score".into(), 1.0);
    metrics.insert("total_etd_generated".into(), 0.0);
    ProductionRevenueEngine {
        quantum_processor: crate::quantum_etd::initialize_quantum_processor(4),
        symbolic_value_processor: initialize_value_symbolizer(),
        etd_predictor_weights: vec![0.1, 0.05, 0.2, 0.05],
        consciousness_amplifier: amplifier,
        adaptive_multipliers: adaptive,
        production_metrics: metrics,
        strategies_deployed: Vec::new(),
        nft_creation_threshold: 100_000.0,
    }
}

/// Julia `optimize_efficiency_multiplier(engine, context)`: context
/// "load" (0..1) above 0.8 degrades efficiency to 0.9, below 0.3 raises it
/// to 1.1 — the source's adaptive banding, documented.
pub fn optimize_efficiency_multiplier(
    engine: &ProductionRevenueEngine,
    context: &BTreeMap<String, serde_json::Value>,
) -> f64 {
    let base = engine
        .adaptive_multipliers
        .get("efficiency_multiplier")
        .copied()
        .unwrap_or(1.0);
    match context.get("load").and_then(|v| v.as_f64()) {
        Some(load) if load > 0.8 => base * 0.9,
        Some(load) if load < 0.3 => base * 1.1,
        _ => base,
    }
}

/// Julia `calculate_quantum_etd` (ProductionRevenue's pipeline — a
/// VARIANT-family combination, see `quantum_etd` module docs): base × ML
/// × quantum-variant × consciousness amplifier × collaboration ×
/// production × efficiency × symbolic.
pub fn calculate_production_etd(
    engine: &mut ProductionRevenueEngine,
    command: &str,
    user_identity: &str,
    level: ConsciousnessLevel,
    collaboration_active: bool,
    context: &BTreeMap<String, serde_json::Value>,
) -> f64 {
    let base = calculate_base_etd(command, level);
    let features = extract_ml_features(command, user_identity, level, context);
    let ml = engine.predictor().predict_etd_multiplier(&features);
    // Clone the processor to satisfy borrow rules while updating metrics.
    let mut processor = engine.quantum_processor.clone();
    let quantum = calculate_quantum_multiplier(&mut processor, level, base);
    engine.quantum_processor = processor;
    let consciousness = engine
        .consciousness_amplifier
        .get(level.name())
        .copied()
        .unwrap_or(1.0);
    let collaboration = if collaboration_active {
        engine
            .adaptive_multipliers
            .get("collaboration_multiplier")
            .copied()
            .unwrap_or(1.0)
    } else {
        1.0
    };
    let production = engine
        .adaptive_multipliers
        .get("production_multiplier")
        .copied()
        .unwrap_or(1.0);
    let efficiency = optimize_efficiency_multiplier(engine, context);
    let symbolic =
        calculate_symbolic_value_multiplier(&engine.symbolic_value_processor, command, level);
    let final_etd =
        base * ml * quantum * consciousness * collaboration * production * efficiency * symbolic;
    let total = engine
        .production_metrics
        .get("total_etd_generated")
        .copied()
        .unwrap_or(0.0)
        + final_etd;
    engine
        .production_metrics
        .insert("total_etd_generated".into(), total);
    final_etd
}

/// Julia `check_nft_creation_threshold`: pure predicate (the source's
/// side-effecting NFT mint becomes the caller's decision).
pub fn check_nft_creation_threshold(engine: &ProductionRevenueEngine, etd_value: f64) -> bool {
    etd_value >= engine.nft_creation_threshold
}

/// Julia `project_exponential_growth(engine, days)`: daily compounding at
/// efficiency 1%/day, collaboration 0.5%/day, consciousness 0.2%/day;
/// milestone keys at 7/30/90/365 days plus annual total and growth
/// multiple — exactly the source's key set.
pub fn project_exponential_growth(
    engine: &ProductionRevenueEngine,
    time_horizon_days: usize,
) -> BTreeMap<String, f64> {
    let daily_rate = engine
        .production_metrics
        .get("etd_rate_per_second")
        .copied()
        .unwrap_or(0.0)
        * 86_400.0;
    let mut projections = BTreeMap::new();
    let mut cumulative = 0.0;
    for day in 1..=time_horizon_days {
        let factor =
            1.01_f64.powi(day as i32) * 1.005_f64.powi(day as i32) * 1.002_f64.powi(day as i32);
        let daily = daily_rate * factor;
        cumulative += daily;
        projections.insert(format!("day_{day}"), daily);
        if [7usize, 30, 90, 365].contains(&day) {
            projections.insert(format!("{day}_day_projection"), daily);
            projections.insert(format!("{day}_day_cumulative"), cumulative);
        }
    }
    let horizon = time_horizon_days.min(365);
    let annual: f64 = (1..=horizon)
        .map(|d| projections[&format!("day_{d}")])
        .sum();
    projections.insert("annual_total".into(), annual);
    if daily_rate > 0.0 && horizon > 0 {
        projections.insert(
            "growth_multiple".into(),
            projections[&format!("day_{horizon}")] / daily_rate,
        );
    }
    projections
}

/// Julia `deploy_revenue_strategies`: records deployments (the source's
/// per-strategy side effects become recorded names; unknown strategies
/// are recorded too, as the source caught per-strategy errors and
/// continued).
pub fn deploy_revenue_strategies(
    engine: &mut ProductionRevenueEngine,
    strategies: &[String],
) -> Vec<String> {
    let mut deployed = Vec::new();
    for s in strategies {
        engine.strategies_deployed.push(s.clone());
        deployed.push(s.clone());
    }
    deployed
}

/// Julia `get_production_metrics`.
pub fn get_production_metrics(
    engine: &ProductionRevenueEngine,
) -> BTreeMap<String, serde_json::Value> {
    let mut out = BTreeMap::new();
    for (k, v) in &engine.production_metrics {
        out.insert(k.clone(), serde_json::json!(v));
    }
    out.insert(
        "strategies_deployed".into(),
        serde_json::json!(engine.strategies_deployed),
    );
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base_etd_table() {
        assert_eq!(
            calculate_base_etd("omega universal", ConsciousnessLevel::Omega),
            250_000.0
        );
        assert_eq!(
            calculate_base_etd("quantum stuff", ConsciousnessLevel::Alpha),
            100_000.0
        );
        assert_eq!(
            calculate_base_etd("analyze this", ConsciousnessLevel::Alpha),
            50_000.0
        );
        assert_eq!(
            calculate_base_etd("plain", ConsciousnessLevel::Alpha),
            10_000.0
        );
    }

    #[test]
    fn production_pipeline_is_positive_and_accrues() {
        let mut e = initialize_production_system(&BTreeMap::new());
        let v = calculate_production_etd(
            &mut e,
            "create a report",
            "ove",
            ConsciousnessLevel::Gamma,
            false,
            &BTreeMap::new(),
        );
        assert!(v > 0.0);
        assert_eq!(e.production_metrics["total_etd_generated"], v);
        let collab = calculate_production_etd(
            &mut e,
            "create a report",
            "ove",
            ConsciousnessLevel::Gamma,
            true,
            &BTreeMap::new(),
        );
        assert!(collab > v); // collaboration multiplier 1.25 (quantum state also evolves; direction holds)
    }

    #[test]
    fn growth_projection_keys() {
        let mut e = initialize_production_system(&BTreeMap::new());
        e.production_metrics
            .insert("etd_rate_per_second".into(), 1.0);
        let p = project_exponential_growth(&e, 30);
        assert!(p.contains_key("day_30"));
        assert!(p.contains_key("30_day_cumulative"));
        assert!(p.contains_key("annual_total"));
        assert!(p["growth_multiple"] > 1.0);
    }

    #[test]
    fn nft_threshold_and_strategies() {
        let mut e = initialize_production_system(&BTreeMap::new());
        assert!(!check_nft_creation_threshold(&e, 50_000.0));
        assert!(check_nft_creation_threshold(&e, 150_000.0));
        let d = deploy_revenue_strategies(&mut e, &["yield".into(), "nft".into()]);
        assert_eq!(d.len(), 2);
        assert_eq!(e.strategies_deployed.len(), 2);
    }

    #[test]
    fn unavailable_predictor_is_neutral() {
        assert_eq!(
            UnavailableMlPredictor.predict_etd_multiplier(&[1.0, 2.0]),
            1.0
        );
        let lin = LinearEtdPredictor { weights: vec![0.5] };
        assert_eq!(lin.predict_etd_multiplier(&[1.0]), 1.5);
    }
}
