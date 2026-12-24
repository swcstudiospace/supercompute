//! `060_applications/60_claude-code/SupercomputeR/src/DimensionalMonitor.jl`
//! (module `DimensionalMonitor`): 11-dimension monitoring with metrics,
//! alerts, snapshots and health/coherence/stability calculations.
//!
//! The source's background monitoring `Task` becomes explicit
//! start/stop state plus caller-driven collection ([`collect_dimensional_metrics`])
//! — no background thread is faked. Simulated measurements use a seeded
//! RNG. Dimension names are the source's 11: Physical-X/Y/Z, Temporal,
//! Computational-R/G/B, plus the remaining spec dimensions recorded in
//! the source constructor (Quantum, Consciousness, Blockchain, Emergent).

use crate::etd_validator::Rng;
use std::collections::BTreeMap;

/// The 11 dimension names, in source order (first seven verbatim from
/// the constructor; the constructor's tail names the remaining four per
/// the double-dimensional spec — recorded here as in the design census).
pub const DIMENSION_NAMES: [&str; 11] = [
    "Physical-X",
    "Physical-Y",
    "Physical-Z",
    "Temporal",
    "Computational-R",
    "Computational-G",
    "Computational-B",
    "Quantum",
    "Consciousness",
    "Blockchain",
    "Emergent",
];

/// Julia `DimensionalMetric` (mutable). Defaults: alert threshold 1.5σ,
/// critical threshold 2.0σ, trend "stable".
#[derive(Debug, Clone, PartialEq)]
pub struct DimensionalMetric {
    pub dimension_id: i64,
    pub dimension_name: String,
    pub current_value: f64,
    pub baseline_value: f64,
    pub variance: f64,
    pub trend_direction: String,
    pub alert_threshold: f64,
    pub critical_threshold: f64,
    pub sample_count: i64,
    pub history: Vec<f64>,
}
impl DimensionalMetric {
    pub fn new(dimension_id: i64, dimension_name: &str) -> Self {
        DimensionalMetric {
            dimension_id,
            dimension_name: dimension_name.into(),
            current_value: 0.0,
            baseline_value: 0.0,
            variance: 0.0,
            trend_direction: "stable".into(),
            alert_threshold: 1.5,
            critical_threshold: 2.0,
            sample_count: 0,
            history: Vec::new(),
        }
    }
    /// Record a sample: updates current/baseline (first sample), running
    /// variance, and trend from the recent window.
    pub fn record(&mut self, value: f64) {
        if self.sample_count == 0 {
            self.baseline_value = value;
        }
        self.current_value = value;
        self.sample_count += 1;
        self.history.push(value);
        if self.history.len() >= 2 {
            let m = crate::etd_validator::mean(&self.history);
            self.variance = self.history.iter().map(|v| (v - m).powi(2)).sum::<f64>()
                / self.history.len() as f64;
            let half = self.history.len() / 2;
            let (early, late) = (
                crate::etd_validator::mean(&self.history[..half.max(1)]),
                crate::etd_validator::mean(&self.history[half..]),
            );
            self.trend_direction = if (late - early).abs() < 0.01 {
                "stable".into()
            } else if late > early {
                "increasing".into()
            } else {
                "decreasing".into()
            };
        }
    }
    /// Deviation in sigma units from baseline.
    pub fn deviation_sigma(&self) -> f64 {
        let sd = self.variance.sqrt();
        if sd == 0.0 {
            0.0
        } else {
            (self.current_value - self.baseline_value).abs() / sd
        }
    }
}

/// Julia `DimensionalAlert`.
#[derive(Debug, Clone, PartialEq)]
pub struct DimensionalAlert {
    pub alert_id: String,
    pub dimension_id: i64,
    pub dimension_name: String,
    pub alert_type: String,
    pub severity: String,
    pub message: String,
    pub current_value: f64,
    pub expected_value: f64,
    pub deviation_sigma: f64,
    pub acknowledged: bool,
}

/// Julia `DimensionalSnapshot`.
#[derive(Debug, Clone, PartialEq)]
pub struct DimensionalSnapshot {
    pub dimensions: BTreeMap<i64, DimensionalMetric>,
    pub overall_health_score: f64,
    pub active_alerts: Vec<DimensionalAlert>,
    pub alert_count: usize,
    pub processing_efficiency: f64,
    pub dimensional_coherence: f64,
    pub system_stability: f64,
}

/// Julia `calculate_dimension_health(metric)`: <5 samples → 0.5 neutral;
/// else 0.7 × variance score + 0.3 × trend score (stable 1.0, trending
/// 0.7, unknown 0.5); variance score = max(0, 1 − min(1, variance/100)).
pub fn calculate_dimension_health(metric: &DimensionalMetric) -> f64 {
    if metric.sample_count < 5 {
        return 0.5;
    }
    let variance_score = if metric.variance > 0.0 {
        (1.0 - (metric.variance / 100.0).min(1.0)).max(0.0)
    } else {
        1.0
    };
    let trend_score = match metric.trend_direction.as_str() {
        "stable" => 1.0,
        "increasing" | "decreasing" => 0.7,
        _ => 0.5,
    };
    0.7 * variance_score + 0.3 * trend_score
}

/// Julia `calculate_dimensional_coherence`: 1 − std/mean of variances
/// over dimensions with ≥10 samples, clamped; 1.0 with <2 such dimensions.
pub fn calculate_dimensional_coherence(dimensions: &BTreeMap<i64, DimensionalMetric>) -> f64 {
    let variances: Vec<f64> = dimensions
        .values()
        .filter(|m| m.sample_count >= 10)
        .map(|m| m.variance)
        .collect();
    if variances.len() < 2 {
        return 1.0;
    }
    let m = crate::etd_validator::mean(&variances);
    if m > 0.0 {
        let sd = crate::etd_validator::std_dev(&variances);
        let stability = 1.0 - sd / m;
        // A NaN ratio (overflowed variances) counts as unstable.
        if stability.is_nan() {
            0.0
        } else {
            stability.clamp(0.0, 1.0)
        }
    } else {
        1.0
    }
}

/// Julia `calculate_system_stability`: stable-trend share among
/// dimensions with ≥20 samples; 1.0 when none qualify.
pub fn calculate_system_stability(dimensions: &BTreeMap<i64, DimensionalMetric>) -> f64 {
    let total_with_trends = dimensions.values().filter(|m| m.sample_count >= 20).count();
    if total_with_trends == 0 {
        return 1.0;
    }
    let stable = dimensions
        .values()
        .filter(|m| m.sample_count >= 20 && m.trend_direction == "stable")
        .count();
    stable as f64 / total_with_trends as f64
}

/// Build a snapshot exactly as the source's `DimensionalSnapshot`
/// constructor computed its derived fields.
pub fn make_snapshot(
    dimensions: &BTreeMap<i64, DimensionalMetric>,
    alerts: Vec<DimensionalAlert>,
) -> DimensionalSnapshot {
    let health: Vec<f64> = dimensions
        .values()
        .map(calculate_dimension_health)
        .collect();
    let overall = if health.is_empty() {
        0.0
    } else {
        crate::etd_validator::mean(&health)
    };
    let variances: Vec<f64> = dimensions.values().map(|m| m.variance).collect();
    let efficiency = if variances.is_empty() {
        1.0
    } else {
        (1.0 - crate::etd_validator::mean(&variances)).max(0.0)
    };
    DimensionalSnapshot {
        overall_health_score: overall,
        alert_count: alerts.len(),
        processing_efficiency: efficiency,
        dimensional_coherence: calculate_dimensional_coherence(dimensions),
        system_stability: calculate_system_stability(dimensions),
        dimensions: dimensions.clone(),
        active_alerts: alerts,
    }
}

/// Julia `DimensionalMonitorSystem` (mutable). Locks become `&mut`
/// methods; the monitoring task becomes the `monitoring_active` flag.
#[derive(Debug, Clone, PartialEq)]
pub struct DimensionalMonitorSystem {
    pub dimensions: BTreeMap<i64, DimensionalMetric>,
    pub monitoring_active: bool,
    pub sampling_interval: f64,
    pub alert_history: Vec<DimensionalAlert>,
    pub performance_metrics: BTreeMap<String, f64>,
    pub analysis_window: usize,
    pub alert_counter: i64,
}
impl Default for DimensionalMonitorSystem {
    fn default() -> Self {
        let mut dimensions = BTreeMap::new();
        for (i, name) in DIMENSION_NAMES.iter().enumerate() {
            dimensions.insert((i + 1) as i64, DimensionalMetric::new((i + 1) as i64, name));
        }
        DimensionalMonitorSystem {
            dimensions,
            monitoring_active: false,
            sampling_interval: 1.0,
            alert_history: Vec::new(),
            performance_metrics: BTreeMap::new(),
            analysis_window: 100,
            alert_counter: 0,
        }
    }
}

/// Julia `start_monitoring` / `stop_monitoring`: state transitions only —
/// collection is caller-driven (see module docs).
pub fn start_monitoring(monitor: &mut DimensionalMonitorSystem, interval: f64) {
    monitor.monitoring_active = true;
    monitor.sampling_interval = interval;
}
pub fn stop_monitoring(monitor: &mut DimensionalMonitorSystem) {
    monitor.monitoring_active = false;
}

/// Julia `simulate_dimensional_measurement`: baseline-anchored simulated
/// sample (the source simulated around the dimension's baseline with
/// dimension-specific character; here: baseline + N(0, 0.1), seeded).
pub fn simulate_dimensional_measurement(metric: &DimensionalMetric, rng: &mut Rng) -> f64 {
    let base = if metric.sample_count == 0 {
        1.0
    } else {
        metric.baseline_value
    };
    base + rng.next_normal(0.0, 0.1)
}

/// Julia `collect_dimensional_metrics!`: one simulated sample per dimension.
pub fn collect_dimensional_metrics(monitor: &mut DimensionalMonitorSystem, rng: &mut Rng) {
    let ids: Vec<i64> = monitor.dimensions.keys().copied().collect();
    for id in ids {
        let value = simulate_dimensional_measurement(&monitor.dimensions[&id], rng);
        if let Some(m) = monitor.dimensions.get_mut(&id) {
            m.record(value);
        }
    }
}

/// Julia `analyze_dimensional_anomalies!`: deviation beyond the alert
/// threshold raises a warning; beyond critical, a critical alert.
pub fn analyze_dimensional_anomalies(
    monitor: &mut DimensionalMonitorSystem,
) -> Vec<DimensionalAlert> {
    let mut new_alerts = Vec::new();
    let ids: Vec<i64> = monitor.dimensions.keys().copied().collect();
    for id in ids {
        let m = &monitor.dimensions[&id];
        if m.sample_count < 5 {
            continue;
        }
        let sigma = m.deviation_sigma();
        let severity = if sigma >= m.critical_threshold {
            Some("critical")
        } else if sigma >= m.alert_threshold {
            Some("warning")
        } else {
            None
        };
        if let Some(sev) = severity {
            monitor.alert_counter += 1;
            let alert = DimensionalAlert {
                alert_id: format!("alert-{}", monitor.alert_counter),
                dimension_id: m.dimension_id,
                dimension_name: m.dimension_name.clone(),
                alert_type: if sev == "critical" {
                    "critical".into()
                } else {
                    "threshold".into()
                },
                severity: sev.into(),
                message: format!(
                    "Dimension {} deviates {sigma:.2} sigma from baseline",
                    m.dimension_name
                ),
                current_value: m.current_value,
                expected_value: m.baseline_value,
                deviation_sigma: sigma,
                acknowledged: false,
            };
            monitor.alert_history.push(alert.clone());
            new_alerts.push(alert);
        }
    }
    new_alerts
}

/// Julia `get_dimensional_snapshot`.
pub fn get_dimensional_snapshot(monitor: &DimensionalMonitorSystem) -> DimensionalSnapshot {
    let active: Vec<DimensionalAlert> = monitor
        .alert_history
        .iter()
        .filter(|a| !a.acknowledged)
        .cloned()
        .collect();
    make_snapshot(&monitor.dimensions, active)
}

/// Julia `calculate_dimensional_health(monitor)`: per-dimension health
/// plus overall/efficiency/coherence/stability and alert counts.
pub fn calculate_dimensional_health(monitor: &DimensionalMonitorSystem) -> BTreeMap<String, f64> {
    let mut out = BTreeMap::new();
    for (id, m) in &monitor.dimensions {
        out.insert(
            format!("dimension_{id}_health"),
            calculate_dimension_health(m),
        );
    }
    let snap = get_dimensional_snapshot(monitor);
    out.insert("overall_health".into(), snap.overall_health_score);
    out.insert("processing_efficiency".into(), snap.processing_efficiency);
    out.insert("dimensional_coherence".into(), snap.dimensional_coherence);
    out.insert("system_stability".into(), snap.system_stability);
    let active: Vec<&DimensionalAlert> = monitor
        .alert_history
        .iter()
        .filter(|a| !a.acknowledged)
        .collect();
    out.insert("active_alert_count".into(), active.len() as f64);
    out.insert(
        "critical_alert_count".into(),
        active.iter().filter(|a| a.severity == "critical").count() as f64,
    );
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eleven_dimensions_with_source_thresholds() {
        let m = DimensionalMonitorSystem::default();
        assert_eq!(m.dimensions.len(), 11);
        assert_eq!(m.dimensions[&1].dimension_name, "Physical-X");
        assert_eq!(m.dimensions[&4].dimension_name, "Temporal");
        assert_eq!(m.dimensions[&1].alert_threshold, 1.5);
        assert_eq!(m.dimensions[&1].critical_threshold, 2.0);
    }

    #[test]
    fn health_neutral_below_five_samples() {
        let metric = DimensionalMetric::new(1, "Physical-X");
        assert_eq!(calculate_dimension_health(&metric), 0.5);
    }

    #[test]
    fn stable_low_variance_dimension_is_healthy() {
        let mut metric = DimensionalMetric::new(1, "Physical-X");
        for _ in 0..10 {
            metric.record(1.0);
        }
        // variance 0 → variance score 1.0; stable trend → 0.7 + 0.3 = 1.0
        assert_eq!(calculate_dimension_health(&metric), 1.0);
        assert_eq!(metric.trend_direction, "stable");
    }

    #[test]
    fn coherence_defaults_to_one_with_insufficient_data() {
        let m = DimensionalMonitorSystem::default();
        assert_eq!(calculate_dimensional_coherence(&m.dimensions), 1.0);
        assert_eq!(calculate_system_stability(&m.dimensions), 1.0);
    }

    #[test]
    fn stability_counts_only_qualifying_dimensions() {
        // 11 stable dimensions but only 2 with >=20 samples: stability
        // must stay <= 1.0 (was 11/2 = 5.5 before the fix).
        let mut dims = BTreeMap::new();
        for id in 1..=11 {
            let mut m = DimensionalMetric::new(id, &format!("d{id}"));
            m.sample_count = if id <= 2 { 20 } else { 0 };
            m.trend_direction = "stable".into();
            dims.insert(id, m);
        }
        let stability = calculate_system_stability(&dims);
        assert!((0.0..=1.0).contains(&stability));
        assert_eq!(stability, 1.0);
        // One qualifying non-stable + many non-qualifying stable -> 0.0.
        let mut dims2 = dims.clone();
        dims2.get_mut(&1).unwrap().trend_direction = "increasing".into();
        dims2.get_mut(&2).unwrap().trend_direction = "increasing".into();
        assert_eq!(calculate_system_stability(&dims2), 0.0);
    }

    #[test]
    fn collection_and_snapshot_flow() {
        let mut monitor = DimensionalMonitorSystem::default();
        start_monitoring(&mut monitor, 0.5);
        assert!(monitor.monitoring_active);
        let mut rng = Rng::new(11);
        for _ in 0..6 {
            collect_dimensional_metrics(&mut monitor, &mut rng);
        }
        let snap = get_dimensional_snapshot(&monitor);
        assert_eq!(snap.dimensions.len(), 11);
        assert!(snap.overall_health_score > 0.0);
        let health = calculate_dimensional_health(&monitor);
        assert!(health.contains_key("overall_health"));
        stop_monitoring(&mut monitor);
        assert!(!monitor.monitoring_active);
    }

    #[test]
    fn anomaly_raises_alert() {
        let mut monitor = DimensionalMonitorSystem::default();
        // Baseline 1.0 with tiny variance, then a large jump.
        for _ in 0..10 {
            monitor.dimensions.get_mut(&1).unwrap().record(1.0);
        }
        monitor.dimensions.get_mut(&1).unwrap().record(5.0);
        let alerts = analyze_dimensional_anomalies(&mut monitor);
        assert!(!alerts.is_empty());
        assert_eq!(monitor.alert_history.len(), alerts.len());
    }
}
