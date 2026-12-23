//! Port of `010_function-patterns/commands/shared/sdlc_types.jl`
//! (module `SDLCTypes`).
//!
//! Common data structures for the enterprise SDLC command system.
//! Julia `DateTime` fields are epoch seconds (`i64`); `CommandExecution`
//! keeps its generic result type parameter.

use std::collections::HashMap;

use serde_json::Value;

use qr_etd_core::rng::Rng;

/// Julia `@enum SDLCPhase`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SdlcPhase {
    Planning = 1,
    Requirements = 2,
    Architecture = 3,
    Development = 4,
    Testing = 5,
    Deployment = 6,
    Monitoring = 7,
    Maintenance = 8,
}

impl SdlcPhase {
    pub fn name(&self) -> &'static str {
        match self {
            SdlcPhase::Planning => "PLANNING",
            SdlcPhase::Requirements => "REQUIREMENTS",
            SdlcPhase::Architecture => "ARCHITECTURE",
            SdlcPhase::Development => "DEVELOPMENT",
            SdlcPhase::Testing => "TESTING",
            SdlcPhase::Deployment => "DEPLOYMENT",
            SdlcPhase::Monitoring => "MONITORING",
            SdlcPhase::Maintenance => "MAINTENANCE",
        }
    }
}

/// Julia `@enum TeamRole`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TeamRole {
    ProductOwner = 1,
    ScrumMaster = 2,
    Architect = 3,
    SeniorDeveloper = 4,
    Developer = 5,
    QaEngineer = 6,
    DevopsEngineer = 7,
    SecurityEngineer = 8,
    DataEngineer = 9,
    MlEngineer = 10,
}

impl TeamRole {
    pub fn name(&self) -> &'static str {
        match self {
            TeamRole::ProductOwner => "PRODUCT_OWNER",
            TeamRole::ScrumMaster => "SCRUM_MASTER",
            TeamRole::Architect => "ARCHITECT",
            TeamRole::SeniorDeveloper => "SENIOR_DEVELOPER",
            TeamRole::Developer => "DEVELOPER",
            TeamRole::QaEngineer => "QA_ENGINEER",
            TeamRole::DevopsEngineer => "DEVOPS_ENGINEER",
            TeamRole::SecurityEngineer => "SECURITY_ENGINEER",
            TeamRole::DataEngineer => "DATA_ENGINEER",
            TeamRole::MlEngineer => "ML_ENGINEER",
        }
    }
}

impl std::fmt::Display for TeamRole {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name())
    }
}

/// Julia `ProjectMetrics`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ProjectMetrics {
    pub velocity: f64,
    pub cycle_time: f64,
    pub defect_rate: f64,
    pub code_coverage: f64,
    pub technical_debt_ratio: f64,
    pub customer_satisfaction: f64,
    pub team_happiness: f64,
    pub deployment_frequency: f64,
    pub lead_time: f64,
    pub mttr: f64,
}

/// Julia `PerformanceProfile`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct PerformanceProfile {
    pub execution_time: f64,
    pub cpu_usage: f64,
    pub memory_usage: i64,
    pub network_io: i64,
    pub disk_io: i64,
    pub quantum_processing_time: f64,
    pub database_queries: i64,
    pub api_calls: i64,
    pub cache_hits: i64,
    pub cache_misses: i64,
}

/// Julia `QuantumMetrics` (the SDLC variant — eight fields, distinct
/// from `qr-protocol`'s four-field protocol metrics).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct QuantumMetrics {
    pub coherence_score: f64,
    pub branches_activated: i64,
    pub entanglement_efficiency: f64,
    pub superposition_states: i64,
    pub decoherence_rate: f64,
    pub crown_synthesis_score: f64,
    pub parallel_speedup: f64,
    pub quantum_advantage: f64,
}

/// Julia `ETDCalculation`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EtdCalculation {
    pub immediate_value: f64,
    pub compound_value: f64,
    pub annual_projection: f64,
    pub roi_percentage: f64,
    pub complexity_multiplier: f64,
    pub scale_multiplier: f64,
    pub accuracy_factor: f64,
    pub time_saved_hours: f64,
    pub knowledge_reuse_factor: f64,
    pub network_effect_multiplier: f64,
}

impl Default for EtdCalculation {
    /// The source's initialised-empty calculation (multipliers 1.0,
    /// accuracy 0.99).
    fn default() -> Self {
        EtdCalculation {
            immediate_value: 0.0,
            compound_value: 0.0,
            annual_projection: 0.0,
            roi_percentage: 0.0,
            complexity_multiplier: 1.0,
            scale_multiplier: 1.0,
            accuracy_factor: 0.99,
            time_saved_hours: 0.0,
            knowledge_reuse_factor: 1.0,
            network_effect_multiplier: 1.0,
        }
    }
}

/// Julia `CommandExecution{T}`.
#[derive(Debug, Clone, PartialEq)]
pub struct CommandExecution<T> {
    pub command_name: String,
    pub execution_id: String,
    /// Epoch seconds.
    pub timestamp: i64,
    pub user_id: String,
    pub team_id: String,
    pub project_id: String,
    pub phase: SdlcPhase,
    pub parameters: HashMap<String, Value>,
    pub result: T,
    pub performance_profile: PerformanceProfile,
    pub quantum_metrics: QuantumMetrics,
    pub etd_calculation: EtdCalculation,
    pub success: bool,
    pub error_message: Option<String>,
}

/// Julia `QualityGate`.
#[derive(Debug, Clone, PartialEq)]
pub struct QualityGate {
    pub gate_id: String,
    pub name: String,
    pub phase: SdlcPhase,
    pub criteria: HashMap<String, Value>,
    pub threshold_values: HashMap<String, f64>,
    pub actual_values: HashMap<String, f64>,
    pub passed: bool,
    pub blockers: Vec<String>,
    pub warnings: Vec<String>,
    /// Epoch seconds.
    pub evaluation_timestamp: i64,
    pub evaluator: String,
}

/// Julia `ComplianceCheck`.
#[derive(Debug, Clone, PartialEq)]
pub struct ComplianceCheck {
    pub regulation: String,
    pub requirement: String,
    /// "compliant" | "non_compliant" | "pending"
    pub status: String,
    pub evidence: Vec<String>,
    pub remediation_actions: Vec<String>,
    /// "low" | "medium" | "high" | "critical"
    pub severity: String,
    /// Epoch seconds.
    pub due_date: Option<i64>,
    pub responsible_team: String,
    pub audit_trail: Vec<Value>,
}

/// Julia `RiskAssessment`.
#[derive(Debug, Clone, PartialEq)]
pub struct RiskAssessment {
    pub risk_id: String,
    pub category: String,
    pub description: String,
    pub probability: f64,
    pub impact: f64,
    pub risk_score: f64,
    pub mitigation_strategies: Vec<String>,
    pub contingency_plans: Vec<String>,
    pub owner: String,
    pub status: String,
    /// Epoch seconds.
    pub identified_date: i64,
    pub target_resolution_date: Option<i64>,
    pub last_review_date: i64,
}

/// Julia `StoryPoint`.
#[derive(Debug, Clone, PartialEq)]
pub struct StoryPoint {
    pub estimate: f64,
    pub confidence_interval: (f64, f64),
    pub complexity_factors: HashMap<String, f64>,
    pub historical_velocity: f64,
    pub team_capacity: f64,
    pub estimation_method: String,
    pub estimators: Vec<String>,
}

/// Julia `TestResult`.
#[derive(Debug, Clone, PartialEq)]
pub struct TestResult {
    pub test_suite: String,
    pub test_case: String,
    pub status: String,
    pub execution_time: f64,
    pub assertion_count: i64,
    pub error_message: Option<String>,
    pub stack_trace: Option<String>,
    pub coverage_delta: f64,
    pub performance_benchmark: Option<f64>,
    pub flaky_score: f64,
}

/// Julia `DeploymentMetrics`.
#[derive(Debug, Clone, PartialEq)]
pub struct DeploymentMetrics {
    pub pipeline_duration: f64,
    pub build_time: f64,
    pub test_time: f64,
    pub deploy_time: f64,
    pub rollback_time: Option<f64>,
    pub success_rate: f64,
    pub failure_reasons: Vec<String>,
    pub environment: String,
    pub artifact_size: i64,
    pub health_check_duration: f64,
}

/// Julia `SecurityScanResult`.
#[derive(Debug, Clone, PartialEq)]
pub struct SecurityScanResult {
    pub scan_type: String,
    pub tool_name: String,
    pub vulnerabilities_found: i64,
    pub critical_count: i64,
    pub high_count: i64,
    pub medium_count: i64,
    pub low_count: i64,
    pub false_positive_count: i64,
    pub remediation_time_estimate: f64,
    pub compliance_impact: Vec<String>,
    pub scan_duration: f64,
}

/// Julia `generate_execution_id` — `exec_<millis>_<randstring(6)>`.
/// The source's global RNG is a clock-seeded generator here.
pub fn generate_execution_id() -> String {
    let millis = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    let mut rng = Rng::from_time();
    format!("exec_{}_{}", millis, rng.rand_string(6))
}

/// Julia `create_command_execution` — a fresh execution context with
/// zeroed profiles and a `None` result (the source constructs
/// `CommandExecution{Nothing}`).
pub fn create_command_execution(
    command_name: &str,
    user_id: &str,
    team_id: &str,
    project_id: &str,
    phase: SdlcPhase,
    parameters: HashMap<String, Value>,
) -> CommandExecution<Option<Value>> {
    CommandExecution {
        command_name: command_name.to_string(),
        execution_id: generate_execution_id(),
        timestamp: qr_etd_core::rng::now_epoch_secs(),
        user_id: user_id.to_string(),
        team_id: team_id.to_string(),
        project_id: project_id.to_string(),
        phase,
        parameters,
        result: None,
        performance_profile: PerformanceProfile::default(),
        quantum_metrics: QuantumMetrics::default(),
        etd_calculation: EtdCalculation::default(),
        success: false,
        error_message: None,
    }
}

/// Julia `calculate_project_health_score` — the weighted, normalised
/// health score, clamped to [0, 1]. Weights and normalisation caps are
/// the source's.
pub fn calculate_project_health_score(m: &ProjectMetrics) -> f64 {
    let weighted = [
        (0.15, (m.velocity / 50.0).min(1.0)),
        (0.10, (1.0 - m.cycle_time / 168.0).max(0.0)),
        (0.15, (1.0 - m.defect_rate / 10.0).max(0.0)),
        (0.10, m.code_coverage),
        (0.10, (1.0 - m.technical_debt_ratio / 0.30).max(0.0)),
        (0.20, m.customer_satisfaction),
        (0.10, m.team_happiness),
        (0.05, (m.deployment_frequency / 10.0).min(1.0)),
        (0.03, (1.0 - m.lead_time / 72.0).max(0.0)),
        (0.02, (1.0 - m.mttr / 4.0).max(0.0)),
    ];
    let score: f64 = weighted.iter().map(|(w, s)| w * s).sum();
    score.clamp(0.0, 1.0)
}

/// Julia `format_etd_summary` — the source's exact summary layout
/// (Julia's `round(x, digits=2)` is round-half-to-even; Rust's
/// `format!("{:.2}")` rounds half-to-even as well for display).
pub fn format_etd_summary(etd: &EtdCalculation) -> String {
    format!(
        "ETD Value Summary:\n==================\nImmediate Value: ${:.2}\nCompound Value: ${:.2}\nAnnual Projection: ${:.2}\nROI: {:.1}%\nTime Saved: {:.2} hours\nNetwork Effect: {:.2}x\n",
        etd.immediate_value,
        etd.compound_value,
        etd.annual_projection,
        etd.roi_percentage,
        etd.time_saved_hours,
        etd.network_effect_multiplier
    )
}

/// Julia `validate_quality_gate` — every threshold must be met by the
/// gate's actual values (missing criteria count as 0.0).
pub fn validate_quality_gate(gate: &QualityGate) -> bool {
    gate.threshold_values
        .iter()
        .all(|(criterion, threshold)| gate.actual_values.get(criterion).copied().unwrap_or(0.0) >= *threshold)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_metrics() -> ProjectMetrics {
        ProjectMetrics {
            velocity: 50.0,
            cycle_time: 0.0,
            defect_rate: 0.0,
            code_coverage: 1.0,
            technical_debt_ratio: 0.0,
            customer_satisfaction: 1.0,
            team_happiness: 1.0,
            deployment_frequency: 10.0,
            lead_time: 0.0,
            mttr: 0.0,
        }
    }

    #[test]
    fn health_score_extremes() {
        assert_eq!(calculate_project_health_score(&sample_metrics()), 1.0);
        let worst = ProjectMetrics {
            velocity: 0.0,
            cycle_time: 168.0,
            defect_rate: 10.0,
            code_coverage: 0.0,
            technical_debt_ratio: 0.30,
            customer_satisfaction: 0.0,
            team_happiness: 0.0,
            deployment_frequency: 0.0,
            lead_time: 72.0,
            mttr: 4.0,
        };
        assert_eq!(calculate_project_health_score(&worst), 0.0);
    }

    #[test]
    fn health_score_weighting() {
        // Only customer satisfaction (weight 0.20) at 1.0.
        let mut m = ProjectMetrics {
            velocity: 0.0,
            cycle_time: 168.0,
            defect_rate: 10.0,
            code_coverage: 0.0,
            technical_debt_ratio: 0.30,
            customer_satisfaction: 1.0,
            team_happiness: 0.0,
            deployment_frequency: 0.0,
            lead_time: 72.0,
            mttr: 4.0,
        };
        assert!((calculate_project_health_score(&m) - 0.20).abs() < 1e-12);
        m.velocity = 25.0; // half of the 50 cap → 0.15 × 0.5 = 0.075
        assert!((calculate_project_health_score(&m) - 0.275).abs() < 1e-12);
    }

    #[test]
    fn create_execution_defaults() {
        let exec = create_command_execution(
            "deploy",
            "u1",
            "t1",
            "p1",
            SdlcPhase::Deployment,
            HashMap::new(),
        );
        assert!(exec.execution_id.starts_with("exec_"));
        assert!(!exec.success);
        assert!(exec.result.is_none());
        assert_eq!(exec.etd_calculation.accuracy_factor, 0.99);
        assert_eq!(exec.phase, SdlcPhase::Deployment);
    }

    #[test]
    fn quality_gate_validation() {
        let mut gate = QualityGate {
            gate_id: "g1".into(),
            name: "Coverage".into(),
            phase: SdlcPhase::Testing,
            criteria: HashMap::new(),
            threshold_values: HashMap::from([("coverage".into(), 0.8), ("perf".into(), 2.0)]),
            actual_values: HashMap::from([("coverage".into(), 0.9), ("perf".into(), 2.0)]),
            passed: false,
            blockers: vec![],
            warnings: vec![],
            evaluation_timestamp: 0,
            evaluator: "ci".into(),
        };
        assert!(validate_quality_gate(&gate));
        gate.actual_values.insert("coverage".into(), 0.7);
        assert!(!validate_quality_gate(&gate));
        gate.actual_values.remove("perf");
        gate.actual_values.insert("coverage".into(), 0.9);
        assert!(!validate_quality_gate(&gate)); // missing counts as 0.0
    }

    #[test]
    fn etd_summary_format() {
        let etd = EtdCalculation {
            immediate_value: 100.0,
            compound_value: 500.0,
            annual_projection: 125_000.0,
            roi_percentage: 400.0,
            time_saved_hours: 2.5,
            network_effect_multiplier: 1.25,
            ..EtdCalculation::default()
        };
        let s = format_etd_summary(&etd);
        assert!(s.contains("Immediate Value: $100.00"));
        assert!(s.contains("ROI: 400.0%"));
        assert!(s.contains("Time Saved: 2.50 hours"));
        assert!(s.contains("Network Effect: 1.25x"));
    }

    #[test]
    fn enum_names_and_values() {
        assert_eq!(SdlcPhase::Planning as i32, 1);
        assert_eq!(SdlcPhase::Maintenance as i32, 8);
        assert_eq!(TeamRole::MlEngineer as i32, 10);
        assert_eq!(TeamRole::ScrumMaster.name(), "SCRUM_MASTER");
    }
}
