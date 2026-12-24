//! `060_applications/60_claude-code/SupercomputeR/src/ETDValidator.jl`
//! (module `ETDValidator`).
//!
//! Semantics agreement with `qr-etd-core` (per §6.1): claims are checked
//! against the canonical formula `ETD = (T_traditional − T_enhanced) ×
//! Rate` where a claim carries its time inputs, and every claim carries
//! a provenance label from the fixed vocabulary — `measured`,
//! `hypothetical`, `speculative-fiction`, `aspirational-unbased`. The
//! validator never upgrades a label: a non-`measured` claim can be
//! internally consistent but is reported with its label intact.
//!
//! The source's benchmark DataFrame (DataFrames.jl) becomes a plain
//! `Vec<f64>` series generated deterministically (seeded), and the normal
//! CDF is computed via the error function approximation — real statistics,
//! no DataFrames/StatsBase dependency.

use std::collections::BTreeMap;

/// Provenance label vocabulary (fixed; see module docs).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProvenanceLabel {
    Measured,
    Hypothetical,
    SpeculativeFiction,
    AspirationalUnbased,
}
impl ProvenanceLabel {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Measured => "measured",
            Self::Hypothetical => "hypothetical",
            Self::SpeculativeFiction => "speculative-fiction",
            Self::AspirationalUnbased => "aspirational-unbased",
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "measured" => Some(Self::Measured),
            "hypothetical" => Some(Self::Hypothetical),
            "speculative-fiction" => Some(Self::SpeculativeFiction),
            "aspirational-unbased" => Some(Self::AspirationalUnbased),
            _ => None,
        }
    }
}

/// Julia `@enum ETDValidationLevel`: ALPHA=1 … OMEGA=5.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum EtdValidationLevel {
    Alpha,
    Beta,
    Gamma,
    Delta,
    Omega,
}
impl EtdValidationLevel {
    pub fn as_int(&self) -> i32 {
        match self {
            Self::Alpha => 1,
            Self::Beta => 2,
            Self::Gamma => 3,
            Self::Delta => 4,
            Self::Omega => 5,
        }
    }
    pub fn name(&self) -> &'static str {
        match self {
            Self::Alpha => "ALPHA",
            Self::Beta => "BETA",
            Self::Gamma => "GAMMA",
            Self::Delta => "DELTA",
            Self::Omega => "OMEGA",
        }
    }
}

/// Julia `ETDClaim`, extended with the canonical-formula inputs and the
/// provenance label the §6.1 agreement requires.
#[derive(Debug, Clone, PartialEq)]
pub struct EtdClaim {
    pub claim_id: String,
    pub annual_etd_usd: f64,
    pub dimensional_factor: f64,
    pub confidence_interval: (f64, f64),
    pub data_sources: Vec<String>,
    pub timestamp_epoch: i64,
    pub namespace: String,
    pub consciousness_level: String,
    pub provenance: ProvenanceLabel,
    /// Optional canonical inputs: (T_traditional, T_enhanced, Rate).
    pub canonical_inputs: Option<(f64, f64, f64)>,
}

/// Julia `ValidationResult` (mutable).
#[derive(Debug, Clone, PartialEq)]
pub struct ValidationResult {
    pub claim_id: String,
    pub provenance: ProvenanceLabel,
    pub is_validated: bool,
    pub confidence_score: f64,
    pub statistical_significance: f64,
    pub risk_factors: Vec<String>,
    pub validation_level: EtdValidationLevel,
    pub methodology: String,
    pub supporting_metrics: BTreeMap<String, f64>,
    pub recommendations: Vec<String>,
}
impl ValidationResult {
    pub fn new(claim_id: &str) -> Self {
        ValidationResult {
            claim_id: claim_id.into(),
            provenance: ProvenanceLabel::Measured,
            is_validated: false,
            confidence_score: 0.0,
            statistical_significance: 0.0,
            risk_factors: Vec::new(),
            validation_level: EtdValidationLevel::Beta,
            methodology: String::new(),
            supporting_metrics: BTreeMap::new(),
            recommendations: Vec::new(),
        }
    }
}

/// Julia `ETDValidationFramework`: baseline metrics and dimensional
/// multipliers exactly as the source's inner constructor set them;
/// ceiling $1e12.
#[derive(Debug, Clone, PartialEq)]
pub struct EtdValidationFramework {
    pub validation_history: Vec<ValidationResult>,
    pub baseline_metrics: BTreeMap<String, f64>,
    pub dimensional_multipliers: BTreeMap<String, f64>,
    pub max_reasonable_etd: f64,
}
impl Default for EtdValidationFramework {
    fn default() -> Self {
        let mut baseline = BTreeMap::new();
        baseline.insert("market_volatility".into(), 0.15);
        baseline.insert("tech_adoption_rate".into(), 0.08);
        baseline.insert("productivity_gains".into(), 0.03);
        baseline.insert("inflation_rate".into(), 0.02);
        baseline.insert("risk_free_rate".into(), 0.04);
        let mut dims = BTreeMap::new();
        dims.insert("1".into(), 1.0);
        dims.insert("2".into(), 1.2);
        dims.insert("3".into(), 1.5);
        dims.insert("11".into(), 3.8);
        EtdValidationFramework {
            validation_history: Vec::new(),
            baseline_metrics: baseline,
            dimensional_multipliers: dims,
            max_reasonable_etd: 1e12,
        }
    }
}

/// Seeded RNG for the Monte Carlo / benchmark generation (deterministic
/// replacement for Julia's global RNG, per the part A/B precedent).
#[derive(Debug, Clone)]
pub struct Rng(pub u64);
impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed ^ 0x2545_F491_4F6C_DD1D)
    }
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    pub fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }
    /// Box–Muller normal sample.
    pub fn next_normal(&mut self, mean: f64, std: f64) -> f64 {
        let u1 = self.next_f64().max(1e-12);
        let u2 = self.next_f64();
        mean + std * (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
    }
}

pub fn mean(v: &[f64]) -> f64 {
    if v.is_empty() {
        0.0
    } else {
        v.iter().sum::<f64>() / v.len() as f64
    }
}
pub fn std_dev(v: &[f64]) -> f64 {
    if v.len() < 2 {
        return 0.0;
    }
    let m = mean(v);
    (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (v.len() - 1) as f64).sqrt()
}
pub fn median(v: &[f64]) -> f64 {
    if v.is_empty() {
        return 0.0;
    }
    let mut s = v.to_vec();
    s.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let n = s.len();
    if n % 2 == 1 {
        s[n / 2]
    } else {
        (s[n / 2 - 1] + s[n / 2]) / 2.0
    }
}
pub fn quantile(v: &[f64], q: f64) -> f64 {
    if v.is_empty() {
        return 0.0;
    }
    let mut s = v.to_vec();
    s.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let idx = (q * (s.len() - 1) as f64).round() as usize;
    s[idx.min(s.len() - 1)]
}
/// Standard normal CDF via erf approximation (Abramowitz–Stegun 7.1.26).
pub fn normal_cdf(x: f64) -> f64 {
    let t = 1.0 / (1.0 + 0.2316419 * x.abs());
    let poly = t
        * (0.319381530
            + t * (-0.356563782 + t * (1.781477937 + t * (-1.821255978 + t * 1.330274429))));
    let pdf = (-x * x / 2.0).exp() / (2.0 * std::f64::consts::PI).sqrt();
    let upper = 1.0 - pdf * poly;
    if x >= 0.0 {
        upper
    } else {
        1.0 - upper
    }
}

/// Julia `perform_sanity_checks!`: ceiling, positivity, non-standard
/// dimensional factor recommendation, missing sources halving confidence,
/// canonical-formula agreement when inputs are supplied. Returns true
/// only with zero risk factors (as written).
pub fn perform_sanity_checks(
    framework: &EtdValidationFramework,
    claim: &EtdClaim,
    result: &mut ValidationResult,
) -> bool {
    if claim.annual_etd_usd > framework.max_reasonable_etd {
        result.risk_factors.push(format!(
            "ETD claim ${} exceeds reasonable maximum ${}",
            claim.annual_etd_usd as i64, framework.max_reasonable_etd as i64
        ));
        return false;
    }
    if claim.annual_etd_usd <= 0.0 {
        result
            .risk_factors
            .push("ETD claim must be positive".into());
        return false;
    }
    let dim_key = format!("{}", claim.dimensional_factor as i64);
    if claim.dimensional_factor.fract() != 0.0
        || !framework.dimensional_multipliers.contains_key(&dim_key)
    {
        // Closest standard factor, as the source recommended it.
        let closest = [1.0_f64, 2.0, 3.0, 11.0]
            .into_iter()
            .min_by(|a, b| {
                (a - claim.dimensional_factor)
                    .abs()
                    .partial_cmp(&(b - claim.dimensional_factor).abs())
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .unwrap_or(1.0);
        result.recommendations.push(format!(
            "Dimensional factor {} not standard. Consider {}D",
            claim.dimensional_factor, closest as i64
        ));
    }
    if claim.data_sources.is_empty() {
        result
            .risk_factors
            .push("No data sources provided for ETD claim".into());
        result.confidence_score *= 0.5;
    }
    if let Some((t_trad, t_enh, rate)) = claim.canonical_inputs {
        let canonical = qr_etd_core::etd_value(t_trad, t_enh, rate);
        result
            .supporting_metrics
            .insert("canonical_etd".into(), canonical);
        if canonical > 0.0 && ((claim.annual_etd_usd - canonical) / canonical).abs() > 0.01 {
            result.risk_factors.push(format!(
                "Claim {} disagrees with canonical ETD formula value {canonical:.2}",
                claim.annual_etd_usd
            ));
        }
    }
    let score = 1.0 - result.risk_factors.len() as f64 * 0.25;
    result
        .supporting_metrics
        .insert("sanity_check_score".into(), score);
    result.risk_factors.is_empty()
}

/// Julia `generate_benchmark_data`: 36 months, $1B→$5B trend, 10%
/// seasonal sine, 15% noise, $100M floor. Seeded here for reproducibility.
pub fn generate_benchmark_data(rng: &mut Rng) -> Vec<f64> {
    let n = 36;
    (0..n)
        .map(|i| {
            let trend = 1e9 + (5e9 - 1e9) * (i as f64 / (n - 1) as f64);
            let seasonal = 0.1 * (2.0 * std::f64::consts::PI * (i + 1) as f64 / 12.0).sin();
            let noise = 0.15 * rng.next_normal(0.0, 1.0);
            (trend * (1.0 + seasonal + noise)).max(1e8)
        })
        .collect()
}

/// Julia `perform_statistical_analysis!`: market-adjusted ETD, z-score
/// and two-tailed p-value against the historical series, 95% interval
/// (z=1.96), +0.4 confidence inside the interval.
pub fn perform_statistical_analysis(
    framework: &EtdValidationFramework,
    claim: &EtdClaim,
    result: &mut ValidationResult,
    historical: &[f64],
) {
    result.methodology.push_str("Statistical Analysis: ");
    let volatility = framework.baseline_metrics["market_volatility"];
    result.supporting_metrics.insert(
        "market_adjusted_etd".into(),
        claim.annual_etd_usd / (1.0 + volatility),
    );
    let (m, s) = (mean(historical), std_dev(historical));
    if s == 0.0 {
        result
            .risk_factors
            .push("Statistical analysis error: zero historical variance".into());
        return;
    }
    let z = (claim.annual_etd_usd - m) / s;
    let p = 2.0 * (1.0 - normal_cdf(z.abs()));
    result.statistical_significance = 1.0 - p;
    result.supporting_metrics.insert("z_score".into(), z);
    result.supporting_metrics.insert("p_value".into(), p);
    let margin = 1.96 * s;
    let (lower, upper) = (m - margin, m + margin);
    result
        .supporting_metrics
        .insert("confidence_lower".into(), lower);
    result
        .supporting_metrics
        .insert("confidence_upper".into(), upper);
    if lower <= claim.annual_etd_usd && claim.annual_etd_usd <= upper {
        result.confidence_score += 0.4;
        result
            .methodology
            .push_str("Within 95% confidence interval. ");
    } else {
        result.risk_factors.push(format!(
            "ETD claim outside 95% confidence interval [${}, ${}]",
            lower as i64, upper as i64
        ));
    }
}

/// Julia `perform_multidimensional_analysis!`: the source drew a random
/// correlation matrix (mean |r| ≈ 0.1 from its MvNormal(0.1, 0.05I)
/// construction); this port uses that construction's expected synergy
/// deterministically — synergy = 0.1 × dimensional factor — and says so,
/// rather than faking a random draw. Variance < 20% → +0.3 confidence.
pub fn perform_multidimensional_analysis(
    framework: &EtdValidationFramework,
    claim: &EtdClaim,
    result: &mut ValidationResult,
) {
    result.methodology.push_str("Multi-dimensional Analysis: ");
    let dim_key = format!("{}", claim.dimensional_factor as i64);
    let multiplier = framework
        .dimensional_multipliers
        .get(&dim_key)
        .copied()
        .unwrap_or(1.0);
    let base = claim.annual_etd_usd / multiplier;
    let synergy = 0.1 * claim.dimensional_factor;
    let expected = base * (1.0 + synergy);
    let variance = (claim.annual_etd_usd - expected).abs() / claim.annual_etd_usd;
    result.supporting_metrics.insert("base_etd".into(), base);
    result
        .supporting_metrics
        .insert("expected_dimensional_etd".into(), expected);
    result
        .supporting_metrics
        .insert("dimensional_variance".into(), variance);
    result
        .supporting_metrics
        .insert("synergy_factor".into(), synergy);
    if variance < 0.2 {
        result.confidence_score += 0.3;
        result
            .methodology
            .push_str("Dimensional scaling validated. ");
    } else {
        result
            .risk_factors
            .push(format!("High dimensional variance: {variance:.3}"));
    }
}

/// Julia `perform_monte_carlo_simulation!`: 10,000 simulations over
/// market volatility N(0.15, 0.03), adoption N(0.08, 0.02), productivity
/// N(0.03, 0.01), dimensional noise N(1, 0.1); VaR95 and expected
/// shortfall; achievement probability ≥ 0.5 → +0.2 confidence.
pub fn perform_monte_carlo_simulation(
    framework: &EtdValidationFramework,
    claim: &EtdClaim,
    result: &mut ValidationResult,
    rng: &mut Rng,
) {
    result.methodology.push_str("Monte Carlo Simulation: ");
    let n = 10_000;
    let mut simulated = Vec::with_capacity(n);
    for _ in 0..n {
        let volatility = rng.next_normal(framework.baseline_metrics["market_volatility"], 0.03);
        let adoption = rng.next_normal(framework.baseline_metrics["tech_adoption_rate"], 0.02);
        let productivity = rng.next_normal(framework.baseline_metrics["productivity_gains"], 0.01);
        let noise = rng.next_normal(1.0, 0.1);
        let value = claim.annual_etd_usd
            * (1.0 + productivity)
            * (1.0 - volatility)
            * (1.0 + adoption)
            * claim.dimensional_factor
            * noise;
        simulated.push(value.max(0.0));
    }
    let prob = simulated
        .iter()
        .filter(|v| **v >= claim.annual_etd_usd)
        .count() as f64
        / n as f64;
    let var95 = quantile(&simulated, 0.05);
    let at_risk: Vec<f64> = simulated.iter().copied().filter(|v| *v <= var95).collect();
    result
        .supporting_metrics
        .insert("monte_carlo_mean".into(), mean(&simulated));
    result
        .supporting_metrics
        .insert("monte_carlo_std".into(), std_dev(&simulated));
    result
        .supporting_metrics
        .insert("monte_carlo_median".into(), median(&simulated));
    result
        .supporting_metrics
        .insert("value_at_risk_95".into(), var95);
    result
        .supporting_metrics
        .insert("expected_shortfall".into(), mean(&at_risk));
    result
        .supporting_metrics
        .insert("probability_achievement".into(), prob);
    if prob >= 0.5 {
        result.confidence_score += 0.2;
        result
            .methodology
            .push_str(&format!("Monte Carlo probability: {prob:.3}. "));
    } else {
        result
            .risk_factors
            .push(format!("Low achievement probability: {prob:.3}"));
    }
}

/// Julia `perform_predictive_modeling!`: linear trend fit over the
/// historical series, next-point prediction, R². Needs ≥ 20 points.
pub fn perform_predictive_modeling(
    _framework: &EtdValidationFramework,
    claim: &EtdClaim,
    result: &mut ValidationResult,
    historical: &[f64],
) {
    result.methodology.push_str("Predictive Modeling: ");
    let n = historical.len();
    if n < 20 {
        result
            .risk_factors
            .push("Insufficient historical data for predictive modeling".into());
        return;
    }
    let xs: Vec<f64> = (1..=n).map(|i| i as f64).collect();
    let (mx, my) = (mean(&xs), mean(historical));
    let num: f64 = xs
        .iter()
        .zip(historical.iter())
        .map(|(x, y)| (x - mx) * (y - my))
        .sum();
    let den: f64 = xs.iter().map(|x| (x - mx).powi(2)).sum();
    let slope = if den == 0.0 { 0.0 } else { num / den };
    let intercept = my - slope * mx;
    let predicted = intercept + slope * (n + 1) as f64;
    let ss_res: f64 = xs
        .iter()
        .zip(historical.iter())
        .map(|(x, y)| (y - (intercept + slope * x)).powi(2))
        .sum();
    let ss_tot: f64 = historical.iter().map(|y| (y - my).powi(2)).sum();
    let r2 = if ss_tot > 0.0 {
        1.0 - ss_res / ss_tot
    } else {
        0.0
    };
    let error = (predicted - claim.annual_etd_usd).abs() / claim.annual_etd_usd;
    result.supporting_metrics.insert("r_squared".into(), r2);
    result
        .supporting_metrics
        .insert("predicted_etd".into(), predicted);
    result
        .supporting_metrics
        .insert("prediction_error".into(), error);
    if error < 0.2 {
        result.confidence_score += 0.1;
        result
            .methodology
            .push_str("Predictive model supports claim. ");
    }
}

/// Julia `make_validation_decision!`: thresholds by level — confidence
/// ≥ 0.7 (ALPHA 0.5, OMEGA 0.8), risk factors ≤ 2 (OMEGA 1), significance
/// ≥ 0.05 or exactly 0.
pub fn make_validation_decision(result: &mut ValidationResult) {
    let (mut min_conf, mut max_risk) = (0.7, 2usize);
    match result.validation_level {
        EtdValidationLevel::Alpha => {
            min_conf = 0.5;
        }
        EtdValidationLevel::Omega => {
            min_conf = 0.8;
            max_risk = 1;
        }
        _ => {}
    }
    let meets_conf = result.confidence_score >= min_conf;
    let acceptable_risk = result.risk_factors.len() <= max_risk;
    let significant =
        result.statistical_significance >= 0.05 || result.statistical_significance == 0.0;
    let provenance_ok = result.provenance == ProvenanceLabel::Measured;
    result.is_validated = meets_conf && acceptable_risk && significant && provenance_ok;
    if result.is_validated {
        result
            .recommendations
            .push("ETD claim successfully validated".into());
    } else {
        if !provenance_ok {
            result.recommendations.push(format!(
                "Provenance is '{}'; only measured claims can be validated",
                result.provenance.as_str()
            ));
        }
        if !meets_conf {
            result.recommendations.push(format!(
                "Increase confidence through additional validation (current: {:.3}, required: {})",
                result.confidence_score, min_conf
            ));
        }
        if !acceptable_risk {
            result.recommendations.push(format!(
                "Address risk factors (current: {}, maximum: {})",
                result.risk_factors.len(),
                max_risk
            ));
        }
        if !significant {
            result
                .recommendations
                .push("Statistical significance insufficient".into());
        }
    }
}

/// Julia `validate_etd_claim`: sanity → statistical (BETA+) →
/// multidimensional (GAMMA+) → Monte Carlo (DELTA+) → predictive
/// (OMEGA) → decision; the result is always recorded in history.
pub fn validate_etd_claim(
    framework: &mut EtdValidationFramework,
    claim: &EtdClaim,
    level: EtdValidationLevel,
    historical: Option<&[f64]>,
    rng: &mut Rng,
) -> ValidationResult {
    let mut result = ValidationResult::new(&claim.claim_id);
    result.provenance = claim.provenance;
    result.validation_level = level;
    if historical.is_none() {
        result.risk_factors.push(
            "No historical data provided; synthetic benchmark not used for validation".into(),
        );
    }
    if perform_sanity_checks(framework, claim, &mut result) {
        if let Some(h) = historical {
            if level.as_int() >= 2 {
                perform_statistical_analysis(framework, claim, &mut result, h);
            }
            if level.as_int() >= 3 {
                perform_multidimensional_analysis(framework, claim, &mut result);
            }
            if level.as_int() >= 4 {
                perform_monte_carlo_simulation(framework, claim, &mut result, rng);
            }
            if level == EtdValidationLevel::Omega {
                perform_predictive_modeling(framework, claim, &mut result, h);
            }
        } else {
            if level.as_int() >= 3 {
                perform_multidimensional_analysis(framework, claim, &mut result);
            }
            if level.as_int() >= 4 {
                perform_monte_carlo_simulation(framework, claim, &mut result, rng);
            }
        }
        make_validation_decision(&mut result);
        if historical.is_none() {
            result.is_validated = false;
            result
                .recommendations
                .push("Validation requires provided historical data".into());
        }
    }
    framework.validation_history.push(result.clone());
    result
}

/// Julia `generate_validation_report` + `get_validation_statistics`.
pub fn generate_validation_report(
    claim: &EtdClaim,
    result: &ValidationResult,
) -> BTreeMap<String, serde_json::Value> {
    let mut out = BTreeMap::new();
    out.insert("claim_id".into(), serde_json::json!(claim.claim_id));
    out.insert(
        "annual_etd_usd".into(),
        serde_json::json!(claim.annual_etd_usd),
    );
    out.insert(
        "provenance".into(),
        serde_json::json!(claim.provenance.as_str()),
    );
    out.insert(
        "is_validated".into(),
        serde_json::json!(result.is_validated),
    );
    out.insert(
        "confidence_score".into(),
        serde_json::json!(result.confidence_score),
    );
    out.insert(
        "risk_factors".into(),
        serde_json::json!(result.risk_factors),
    );
    out.insert(
        "recommendations".into(),
        serde_json::json!(result.recommendations),
    );
    out
}
pub fn get_validation_statistics(
    framework: &EtdValidationFramework,
) -> BTreeMap<String, serde_json::Value> {
    let total = framework.validation_history.len();
    let validated = framework
        .validation_history
        .iter()
        .filter(|r| r.is_validated)
        .count();
    let mut out = BTreeMap::new();
    out.insert("total_validations".into(), serde_json::json!(total));
    out.insert("validated_count".into(), serde_json::json!(validated));
    out.insert(
        "validation_rate".into(),
        serde_json::json!(if total == 0 {
            0.0
        } else {
            validated as f64 / total as f64
        }),
    );
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn claim(id: &str, amount: f64) -> EtdClaim {
        EtdClaim {
            claim_id: id.into(),
            annual_etd_usd: amount,
            dimensional_factor: 1.0,
            confidence_interval: (0.0, 0.0),
            data_sources: vec!["measurement".into()],
            timestamp_epoch: 0,
            namespace: "test".into(),
            consciousness_level: "gamma".into(),
            provenance: ProvenanceLabel::Measured,
            canonical_inputs: None,
        }
    }

    #[test]
    fn framework_defaults_match_source() {
        let f = EtdValidationFramework::default();
        assert_eq!(f.baseline_metrics["market_volatility"], 0.15);
        assert_eq!(f.dimensional_multipliers["11"], 3.8);
        assert_eq!(f.max_reasonable_etd, 1e12);
    }

    #[test]
    fn sanity_rejects_nonpositive_and_over_ceiling() {
        let f = EtdValidationFramework::default();
        let mut r = ValidationResult::new("x");
        assert!(!perform_sanity_checks(&f, &claim("x", 0.0), &mut r));
        let mut r2 = ValidationResult::new("y");
        assert!(!perform_sanity_checks(&f, &claim("y", 2e12), &mut r2));
        let mut r3 = ValidationResult::new("z");
        assert!(perform_sanity_checks(&f, &claim("z", 1e6), &mut r3));
    }

    #[test]
    fn canonical_disagreement_is_a_risk_factor() {
        let f = EtdValidationFramework::default();
        let mut c = claim("c", 9999.0);
        c.canonical_inputs = Some((40.0, 2.7, 150.0)); // canonical = 5595
        let mut r = ValidationResult::new("c");
        assert!(!perform_sanity_checks(&f, &c, &mut r));
        assert_eq!(r.supporting_metrics["canonical_etd"], 5595.0);
        let mut c2 = claim("c2", 5595.0);
        c2.canonical_inputs = Some((40.0, 2.7, 150.0));
        let mut r2 = ValidationResult::new("c2");
        assert!(perform_sanity_checks(&f, &c2, &mut r2));
    }

    #[test]
    fn provenance_labels_round_trip() {
        for (s, l) in [
            ("measured", ProvenanceLabel::Measured),
            ("hypothetical", ProvenanceLabel::Hypothetical),
            ("speculative-fiction", ProvenanceLabel::SpeculativeFiction),
            ("aspirational-unbased", ProvenanceLabel::AspirationalUnbased),
        ] {
            assert_eq!(ProvenanceLabel::parse(s), Some(l));
            assert_eq!(l.as_str(), s);
        }
        assert_eq!(ProvenanceLabel::parse("proven"), None);
    }

    #[test]
    fn normal_cdf_known_values() {
        assert!((normal_cdf(0.0) - 0.5).abs() < 1e-6);
        assert!((normal_cdf(1.96) - 0.975).abs() < 1e-3);
    }

    #[test]
    fn full_validation_records_history() {
        let mut f = EtdValidationFramework::default();
        let mut rng = Rng::new(7);
        // Claim near the benchmark mean should pass statistical phase.
        let benchmark = generate_benchmark_data(&mut Rng::new(7));
        let near_mean = mean(&benchmark);
        let result = validate_etd_claim(
            &mut f,
            &claim("ok", near_mean),
            EtdValidationLevel::Beta,
            Some(&benchmark),
            &mut rng,
        );
        assert!(result.supporting_metrics.contains_key("z_score"));
        assert_eq!(f.validation_history.len(), 1);
        let stats = get_validation_statistics(&f);
        assert_eq!(stats["total_validations"], serde_json::json!(1));
        let report = generate_validation_report(&claim("ok", near_mean), &result);
        assert_eq!(report["provenance"], serde_json::json!("measured"));
    }

    #[test]
    fn decision_thresholds_by_level() {
        let mut r = ValidationResult::new("d");
        r.validation_level = EtdValidationLevel::Alpha;
        r.confidence_score = 0.6;
        make_validation_decision(&mut r);
        assert!(r.is_validated);
        let mut r2 = ValidationResult::new("d2");
        r2.validation_level = EtdValidationLevel::Omega;
        r2.confidence_score = 0.6;
        make_validation_decision(&mut r2);
        assert!(!r2.is_validated);
    }
}
