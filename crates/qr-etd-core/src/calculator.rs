//! Port of `010_function-patterns/lib/etd_calculator.jl` (module `ETDCalculation`).
//!
//! Julia's `result::Dict{String,Any}` parameter is modelled as the typed
//! [`EtdContext`] struct — every key the Julia code reads (`complexity`,
//! `scope`, `complexity_level`, `scale`, `quantum_metrics.parallel_speedup`,
//! `quantum_enabled`, `accuracy`, `confidence`) has a corresponding field.
//! Julia's `DateTime` timestamp is epoch seconds.

use std::collections::HashMap;

use crate::rng::now_epoch_secs;

/// Detailed ETD calculation metrics (Julia `ETDMetrics`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EtdMetrics {
    pub time_saved_seconds: f64,
    pub time_saved_hours: f64,
    pub manual_estimate_hours: f64,
    pub automation_time_seconds: f64,
    pub efficiency_gain_percentage: f64,
    pub accuracy_factor: f64,
    pub complexity_multiplier: f64,
    pub scale_multiplier: f64,
    pub quantum_enhancement: f64,
}

/// Comprehensive ETD value report with projections (Julia `ETDReport`).
#[derive(Debug, Clone, PartialEq)]
pub struct EtdReport {
    pub immediate_value_usd: f64,
    pub compound_value_usd: f64,
    pub annual_projection_usd: f64,
    pub roi_percentage: f64,
    pub break_even_uses: i64,
    pub metrics: EtdMetrics,
    pub confidence_interval: (f64, f64),
    /// Epoch seconds (Julia: `DateTime`).
    pub timestamp: i64,
}

/// The typed stand-in for the Julia `result::Dict` argument.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EtdContext {
    /// `result["complexity"]` — multiplicative adjustment to the base manual estimate.
    pub complexity: Option<f64>,
    /// `result["scope"]` — `"enterprise"` ×3.0, `"team"` ×1.5 in manual-time estimation.
    pub scope: Option<String>,
    /// `result["complexity_level"]` — key into the complexity-multiplier table.
    pub complexity_level: Option<String>,
    /// `result["scale"]` — key into the scale-factor table.
    pub scale: Option<String>,
    /// `result["quantum_metrics"]["parallel_speedup"]`.
    pub quantum_parallel_speedup: Option<f64>,
    /// `result["quantum_enabled"]`.
    pub quantum_enabled: bool,
    /// `result["accuracy"]`.
    pub accuracy: Option<f64>,
    /// `result["confidence"]` — used as accuracy when `accuracy` is absent.
    pub confidence: Option<f64>,
}

impl EtdContext {
    /// Rendered form used by the Julia scale-inference fallback, which
    /// stringifies the whole result dict and searches it for
    /// "enterprise"/"team".
    fn rendered(&self) -> String {
        format!("{self:?}").to_lowercase()
    }
}

/// Main ETD calculation engine with configurable parameters (Julia `ETDCalculator`).
#[derive(Debug, Clone, PartialEq)]
pub struct EtdCalculator {
    pub base_hourly_rate: f64,
    pub complexity_multipliers: HashMap<String, f64>,
    pub scale_factors: HashMap<String, f64>,
    pub quantum_factors: HashMap<String, f64>,
    pub knowledge_reuse_multiplier: f64,
    pub annual_working_days: i64,
    pub confidence_level: f64,
    pub historical_data: Vec<EtdReport>,
    pub calibration_factor: f64,
}

impl Default for EtdCalculator {
    fn default() -> Self {
        Self::new(150.0, 250)
    }
}

impl EtdCalculator {
    /// Julia: `ETDCalculator(; hourly_rate=150.0, working_days=250)`.
    pub fn new(hourly_rate: f64, working_days: i64) -> Self {
        let complexity_multipliers = HashMap::from([
            ("trivial".to_string(), 1.0),
            ("simple".to_string(), 2.0),
            ("moderate".to_string(), 3.5),
            ("complex".to_string(), 5.0),
            ("expert".to_string(), 8.0),
            ("research".to_string(), 10.0),
            ("alignment".to_string(), 5.0),
            ("diligence".to_string(), 8.0),
            ("meta".to_string(), 10.0),
            ("optimize".to_string(), 4.0),
            ("deploy".to_string(), 3.0),
            ("test".to_string(), 2.0),
            ("doc".to_string(), 2.5),
        ]);
        let scale_factors = HashMap::from([
            ("individual".to_string(), 1.0),
            ("team".to_string(), 5.0),
            ("department".to_string(), 15.0),
            ("enterprise".to_string(), 50.0),
            ("global".to_string(), 100.0),
        ]);
        let quantum_factors = HashMap::from([
            ("none".to_string(), 1.0),
            ("basic".to_string(), 2.0),
            ("enhanced".to_string(), 4.0),
            ("full".to_string(), 8.0),
            ("superintelligence".to_string(), 16.0),
        ]);
        EtdCalculator {
            base_hourly_rate: hourly_rate,
            complexity_multipliers,
            scale_factors,
            quantum_factors,
            knowledge_reuse_multiplier: 5.0,
            annual_working_days: working_days,
            confidence_level: 0.95,
            historical_data: Vec::new(),
            calibration_factor: 1.0,
        }
    }

    /// Estimate manual execution time in seconds (Julia `estimate_manual_time`).
    pub fn estimate_manual_time(&self, command: &str, result: &EtdContext) -> f64 {
        let base_times: HashMap<&str, f64> = HashMap::from([
            ("alignment", 14400.0), // 4 hours
            ("research", 7200.0),   // 2 hours
            ("optimize", 7200.0),   // 2 hours
            ("deploy", 3600.0),     // 1 hour
            ("test", 1800.0),       // 30 minutes
            ("doc", 3600.0),        // 1 hour
            ("diligence", 28800.0), // 8 hours
            ("meta", 10800.0),      // 3 hours
            ("security", 7200.0),   // 2 hours
            ("monitor", 1800.0),    // 30 minutes
            ("data", 3600.0),       // 1 hour
            ("cli", 900.0),         // 15 minutes
            ("comms", 1800.0),      // 30 minutes
            ("legal", 10800.0),     // 3 hours
            ("lit", 7200.0),        // 2 hours
            ("marketing", 3600.0),  // 1 hour
        ]);
        let mut base_time = *base_times.get(command).unwrap_or(&3600.0);
        if let Some(complexity_factor) = result.complexity {
            base_time *= complexity_factor;
        }
        if let Some(scope) = &result.scope {
            if scope == "enterprise" {
                base_time *= 3.0;
            } else if scope == "team" {
                base_time *= 1.5;
            }
        }
        base_time
    }

    /// Julia `get_complexity_multiplier`.
    pub fn get_complexity_multiplier(&self, command: &str, result: &EtdContext) -> f64 {
        if let Some(level) = &result.complexity_level {
            return *self.complexity_multipliers.get(level).unwrap_or(&2.5);
        }
        *self.complexity_multipliers.get(command).unwrap_or(&2.5)
    }

    /// Julia `get_scale_multiplier`.
    pub fn get_scale_multiplier(&self, result: &EtdContext) -> f64 {
        if let Some(scale) = &result.scale {
            return *self.scale_factors.get(scale).unwrap_or(&1.0);
        }
        let rendered = result.rendered();
        if rendered.contains("enterprise") {
            self.scale_factors["enterprise"]
        } else if rendered.contains("team") {
            self.scale_factors["team"]
        } else {
            self.scale_factors["individual"]
        }
    }

    /// Julia `get_quantum_enhancement`.
    pub fn get_quantum_enhancement(&self, result: &EtdContext) -> f64 {
        if let Some(speedup) = result.quantum_parallel_speedup {
            return speedup;
        }
        if result.quantum_enabled {
            return self.quantum_factors["enhanced"];
        }
        self.quantum_factors["none"]
    }

    /// Julia `calculate_immediate_value`.
    pub fn calculate_immediate_value(&self, metrics: &EtdMetrics) -> f64 {
        let value = metrics.time_saved_hours
            * self.base_hourly_rate
            * metrics.complexity_multiplier
            * metrics.accuracy_factor
            * metrics.scale_multiplier
            * metrics.quantum_enhancement
            * self.calibration_factor;
        value.max(0.0)
    }

    /// Julia `calculate_compound_value`.
    pub fn calculate_compound_value(&self, immediate: f64, metrics: &EtdMetrics) -> f64 {
        let base_compound = immediate * self.knowledge_reuse_multiplier;
        let quantum_bonus = base_compound * (metrics.quantum_enhancement - 1.0) * 0.1;
        base_compound + quantum_bonus
    }

    /// Julia `calculate_annual_projection` (assumes 2 uses per day).
    pub fn calculate_annual_projection(&self, compound: f64) -> f64 {
        let daily_uses = 2.0;
        compound * daily_uses * self.annual_working_days as f64
    }

    /// Julia `calculate_confidence_interval`.
    pub fn calculate_confidence_interval(&self, value: f64, metrics: &EtdMetrics) -> (f64, f64) {
        let margin = if self.historical_data.len() >= 10 {
            let values: Vec<f64> = self
                .historical_data
                .iter()
                .map(|r| r.compound_value_usd)
                .collect();
            1.96 * std_dev(&values)
        } else {
            let mut uncertainty = 0.15;
            if metrics.quantum_enhancement > 1.0 {
                uncertainty *= 0.8;
            }
            value * uncertainty
        };
        ((value - margin).max(0.0), value + margin)
    }

    /// Julia `calculate_break_even`.
    pub fn calculate_break_even(&self, immediate_value: f64) -> i64 {
        if immediate_value <= 0.0 {
            return i64::MAX; // Julia: typemax(Int)
        }
        let development_cost = self.base_hourly_rate * 1.0;
        (development_cost / immediate_value).ceil() as i64
    }

    /// Julia `update_calibration_factor!` (exponential smoothing; a no-op
    /// below 20 historical reports, and — as in the source — the smoothing
    /// target is the constant 1.0).
    pub fn update_calibration_factor(&mut self) {
        if self.historical_data.len() < 20 {
            return;
        }
        let alpha = 0.1;
        let recent: Vec<f64> = self.historical_data[self.historical_data.len() - 20..]
            .iter()
            .map(|r| r.compound_value_usd)
            .collect();
        let avg_recent = mean(&recent);
        if avg_recent > 0.0 {
            self.calibration_factor = alpha * 1.0 + (1.0 - alpha) * self.calibration_factor;
        }
    }
}

/// Julia `get_accuracy_factor`.
pub fn get_accuracy_factor(result: &EtdContext) -> f64 {
    if let Some(a) = result.accuracy {
        return a;
    }
    if let Some(c) = result.confidence {
        return c;
    }
    0.99
}

/// Julia `calculate_roi`.
pub fn calculate_roi(immediate: f64, compound: f64) -> f64 {
    if immediate <= 0.0 {
        return 0.0;
    }
    ((compound - immediate) / immediate) * 100.0
}

/// Calculate comprehensive ETD value for a command execution
/// (Julia `calculate_etd`).
pub fn calculate_etd(
    calc: &mut EtdCalculator,
    command: &str,
    execution_time: f64,
    result: &EtdContext,
) -> EtdReport {
    let manual_time = calc.estimate_manual_time(command, result);
    let time_saved = (manual_time - execution_time).max(0.0);

    let complexity = calc.get_complexity_multiplier(command, result);
    let scale = calc.get_scale_multiplier(result);
    let quantum = calc.get_quantum_enhancement(result);
    let accuracy = get_accuracy_factor(result);

    let metrics = EtdMetrics {
        time_saved_seconds: time_saved,
        time_saved_hours: time_saved / 3600.0,
        manual_estimate_hours: manual_time / 3600.0,
        automation_time_seconds: execution_time,
        efficiency_gain_percentage: (time_saved / manual_time.max(1.0)) * 100.0,
        accuracy_factor: accuracy,
        complexity_multiplier: complexity,
        scale_multiplier: scale,
        quantum_enhancement: quantum,
    };

    let immediate_value = calc.calculate_immediate_value(&metrics);
    let compound_value = calc.calculate_compound_value(immediate_value, &metrics);
    let annual_projection = calc.calculate_annual_projection(compound_value);
    let roi = calculate_roi(immediate_value, compound_value);
    let confidence_interval = calc.calculate_confidence_interval(compound_value, &metrics);
    let break_even = calc.calculate_break_even(immediate_value);

    let report = EtdReport {
        immediate_value_usd: immediate_value,
        compound_value_usd: compound_value,
        annual_projection_usd: annual_projection,
        roi_percentage: roi,
        break_even_uses: break_even,
        metrics,
        confidence_interval,
        timestamp: now_epoch_secs(),
    };

    calc.historical_data.push(report.clone());
    if calc.historical_data.len() > 100 {
        calc.historical_data.remove(0); // Julia: popfirst!
    }
    calc.update_calibration_factor();

    report
}

/// Generate a formatted ETD report from multiple executions
/// (Julia `generate_etd_report`).
pub fn generate_etd_report(reports: &[EtdReport]) -> String {
    if reports.is_empty() {
        return "No ETD data available".to_string();
    }
    let total_immediate: f64 = reports.iter().map(|r| r.immediate_value_usd).sum();
    let total_compound: f64 = reports.iter().map(|r| r.compound_value_usd).sum();
    let total_annual: f64 = reports.iter().map(|r| r.annual_projection_usd).sum();
    let avg_roi = mean(&reports.iter().map(|r| r.roi_percentage).collect::<Vec<_>>());
    let total_time_saved: f64 = reports.iter().map(|r| r.metrics.time_saved_hours).sum();

    let mut report = String::new();
    report.push_str("═══════════════════════════════════════════════════════════════════\n");
    report.push_str("                       ETD VALUE REPORT\n");
    report.push_str("═══════════════════════════════════════════════════════════════════\n\n");
    report.push_str("SUMMARY METRICS\n");
    report.push_str("───────────────────────────────────────────────────────────────────\n");
    report.push_str(&format!("Total Executions:        {}\n", reports.len()));
    report.push_str(&format!(
        "Total Time Saved:        {:.2} hours\n\n",
        total_time_saved
    ));
    report.push_str("FINANCIAL IMPACT\n");
    report.push_str("───────────────────────────────────────────────────────────────────\n");
    report.push_str(&format!(
        "Immediate Value:         ${:.2}\n",
        total_immediate
    ));
    report.push_str(&format!(
        "Compound Value:          ${:.2}\n",
        total_compound
    ));
    report.push_str(&format!("Annual Projection:       ${:.2}\n", total_annual));
    report.push_str(&format!("Average ROI:             {:.1}%\n\n", avg_roi));
    report.push_str("EFFICIENCY METRICS\n");
    report.push_str("───────────────────────────────────────────────────────────────────\n");

    let mut sorted = reports.to_vec();
    sorted.sort_by(|a, b| {
        b.compound_value_usd
            .partial_cmp(&a.compound_value_usd)
            .unwrap()
    });
    report.push_str("\nTOP VALUE GENERATORS:\n");
    for (i, r) in sorted.iter().take(5).enumerate() {
        report.push_str(&format!(
            "  {}. ${:.2} - {:.2} hours saved\n",
            i + 1,
            r.compound_value_usd,
            r.metrics.time_saved_hours
        ));
    }
    report.push_str("\n═══════════════════════════════════════════════════════════════════\n");
    report
}

/// Project annual ETD value based on expected daily usage patterns
/// (Julia `project_annual_value`). Note: as in the source, each per-command
/// estimate is itself recorded into the calculator's history by
/// [`calculate_etd`].
pub fn project_annual_value(calc: &mut EtdCalculator, daily_uses: &HashMap<String, f64>) -> f64 {
    let mut total_annual = 0.0;
    for (command, uses_per_day) in daily_uses {
        let mock_result = EtdContext::default();
        let exec_time = 10.0; // 10 seconds average
        let report = calculate_etd(calc, command, exec_time, &mock_result);
        total_annual += report.compound_value_usd * uses_per_day * calc.annual_working_days as f64;
    }
    total_annual
}

pub(crate) fn mean(values: &[f64]) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    values.iter().sum::<f64>() / values.len() as f64
}

pub(crate) fn std_dev(values: &[f64]) -> f64 {
    if values.len() < 2 {
        return 0.0;
    }
    let m = mean(values);
    let var = values.iter().map(|v| (v - m) * (v - m)).sum::<f64>() / (values.len() - 1) as f64;
    var.sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_tables_match_source() {
        let calc = EtdCalculator::default();
        assert_eq!(calc.base_hourly_rate, 150.0);
        assert_eq!(calc.complexity_multipliers["research"], 10.0);
        assert_eq!(calc.scale_factors["enterprise"], 50.0);
        assert_eq!(calc.quantum_factors["superintelligence"], 16.0);
        assert_eq!(calc.knowledge_reuse_multiplier, 5.0);
    }

    #[test]
    fn manual_time_estimates() {
        let calc = EtdCalculator::default();
        let ctx = EtdContext::default();
        assert_eq!(calc.estimate_manual_time("alignment", &ctx), 14400.0);
        assert_eq!(calc.estimate_manual_time("unknown-command", &ctx), 3600.0);
        let scoped = EtdContext {
            scope: Some("enterprise".into()),
            ..Default::default()
        };
        assert_eq!(calc.estimate_manual_time("deploy", &scoped), 10800.0);
    }

    #[test]
    fn calculate_etd_pipeline() {
        let mut calc = EtdCalculator::default();
        let ctx = EtdContext::default();
        // "test": manual 1800s, exec 60s → 1740s saved = 0.48333h;
        // complexity for "test" = 2.0, accuracy 0.99, scale 1.0, quantum 1.0.
        let report = calculate_etd(&mut calc, "test", 60.0, &ctx);
        let expected_immediate = (1740.0 / 3600.0) * 150.0 * 2.0 * 0.99;
        assert!((report.immediate_value_usd - expected_immediate).abs() < 1e-9);
        assert!((report.compound_value_usd - expected_immediate * 5.0).abs() < 1e-9);
        assert_eq!(report.break_even_uses, 2); // ceil(150 / 143.55)
        assert_eq!(calc.historical_data.len(), 1);
    }

    #[test]
    fn roi_and_break_even_edges() {
        assert_eq!(calculate_roi(0.0, 10.0), 0.0);
        assert_eq!(calculate_roi(100.0, 500.0), 400.0);
        let calc = EtdCalculator::default();
        assert_eq!(calc.calculate_break_even(0.0), i64::MAX);
    }

    #[test]
    fn report_rendering() {
        assert_eq!(generate_etd_report(&[]), "No ETD data available");
        let mut calc = EtdCalculator::default();
        let r = calculate_etd(&mut calc, "doc", 10.0, &EtdContext::default());
        let text = generate_etd_report(&[r]);
        assert!(text.contains("ETD VALUE REPORT"));
        assert!(text.contains("TOP VALUE GENERATORS:"));
    }

    #[test]
    fn annual_projection_uses_daily_uses() {
        let mut calc = EtdCalculator::default();
        let uses = HashMap::from([("test".to_string(), 1.0)]);
        let total = project_annual_value(&mut calc, &uses);
        assert!(total > 0.0);
    }
}
