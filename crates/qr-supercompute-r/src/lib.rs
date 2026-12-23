//! qr-supercompute-r — the SupercomputeR package.
//!
//! Rust rewrite of `060_applications/60_claude-code/SupercomputeR/src/`:
//!
//! | Julia source | Module |
//! |---|---|
//! | `SupercomputeR.jl` (crate root) | this file ([`SupercomputeRApp`]) |
//! | `DimensionalMonitor.jl` | [`dimensional_monitor`] |
//! | `ETDValidator.jl` | [`etd_validator`] |
//! | `RIntegration.jl` | [`r_integration`] (FFI boundary) |
//! | `WebInterface.jl` | [`web_interface`] (route table, no live server) |
//! | `XMLTransformer.jl` | [`xml_transformer`] |
//! | `XMLTransformerSimple.jl` | [`xml_transformer`] (Simple engine) |
//!
//! Dependency: `qr-etd-core` only (per §6.1) — the ETD validator's
//! semantics agree with its canonical formula and provenance vocabulary.

pub mod dimensional_monitor;
pub mod etd_validator;
pub mod r_integration;
pub mod web_interface;
pub mod xml_transformer;

pub use dimensional_monitor::{
    calculate_dimensional_health, get_dimensional_snapshot, DimensionalAlert, DimensionalMetric,
    DimensionalMonitorSystem, DimensionalSnapshot,
};
pub use etd_validator::{
    generate_validation_report, get_validation_statistics, validate_etd_claim, EtdClaim,
    EtdValidationFramework, EtdValidationLevel, ProvenanceLabel, ValidationResult,
};
pub use r_integration::{native_statistical_analysis, RBridgeError, RAnalysisResult, RShowcase};
pub use web_interface::{create_api_documentation, initialize_web_interface, Route, WebInterfaceApp};
pub use xml_transformer::{
    transform_simple, transform_to_data_science_format, validate_xml_input,
    SimpleXmlTransformationEngine, XmlTransformationEngine,
};

use std::collections::BTreeMap;

/// Julia `SupercomputeRApp`: the three core components the source's app
/// assembled (validator, simple XML transformer, dimensional monitor),
/// plus the web route table.
#[derive(Debug, Clone, PartialEq)]
pub struct SupercomputeRApp {
    pub etd_validator: EtdValidationFramework,
    pub xml_transformer: SimpleXmlTransformationEngine,
    pub dimensional_monitor: DimensionalMonitorSystem,
    pub web_interface: WebInterfaceApp,
}

impl Default for SupercomputeRApp {
    fn default() -> Self {
        SupercomputeRApp {
            etd_validator: EtdValidationFramework::default(),
            xml_transformer: SimpleXmlTransformationEngine::default(),
            dimensional_monitor: DimensionalMonitorSystem::default(),
            web_interface: initialize_web_interface(),
        }
    }
}

/// Convenience matching the source's exported `validate_etd_claim`.
pub fn validate_claim(app: &mut SupercomputeRApp, claim: &EtdClaim, level: EtdValidationLevel) -> ValidationResult {
    let mut rng = etd_validator::Rng::new(42);
    validate_etd_claim(&mut app.etd_validator, claim, level, None, &mut rng)
}

/// Convenience matching the source's exported `transform_xml_data`.
pub fn transform_xml_data(app: &SupercomputeRApp, xml_content: &str) -> BTreeMap<String, serde_json::Value> {
    transform_simple(&app.xml_transformer, xml_content)
}

/// Convenience matching the source's exported `monitor_dimensions`.
pub fn monitor_dimensions(app: &SupercomputeRApp) -> BTreeMap<String, f64> {
    calculate_dimensional_health(&app.dimensional_monitor)
}

/// Julia `demonstrate_capabilities(app)`, as data: runs the source's
/// demo claim ($25M, 11.0 dimensional factor, gamma) through validation,
/// transforms the source's sample XML, and snapshots the monitor.
pub fn demonstrate_capabilities(app: &mut SupercomputeRApp) -> BTreeMap<String, serde_json::Value> {
    let claim = EtdClaim {
        claim_id: "DEMO_001".into(),
        annual_etd_usd: 25_000_000.0,
        dimensional_factor: 11.0,
        confidence_interval: (0.0, 0.0),
        data_sources: vec!["julia_computation".into(), "statistical_analysis".into()],
        timestamp_epoch: 0,
        namespace: "demo".into(),
        consciousness_level: "gamma".into(),
        provenance: ProvenanceLabel::Hypothetical,
        canonical_inputs: None,
    };
    let result = validate_claim(app, &claim, EtdValidationLevel::Gamma);
    let sample_xml = "<supercomputer-data dimensions=\"11\" consciousness=\"gamma\"><etd-metrics annual-target=\"25000000\"><validation-framework>Statistical Monte Carlo</validation-framework></etd-metrics></supercomputer-data>";
    let transformation = transform_xml_data(app, sample_xml);
    let snapshot = get_dimensional_snapshot(&app.dimensional_monitor);
    let mut out = BTreeMap::new();
    out.insert("etd_validation".into(), serde_json::json!({
        "is_validated": result.is_validated,
        "confidence_score": result.confidence_score,
        "provenance": claim.provenance.as_str(),
    }));
    out.insert("xml_transformation_sections".into(), serde_json::json!(transformation.len()));
    out.insert("dimensional_monitoring".into(), serde_json::json!({
        "alert_count": snapshot.alert_count,
        "overall_health_score": snapshot.overall_health_score,
    }));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_assembles_all_components() {
        let app = SupercomputeRApp::default();
        assert_eq!(app.dimensional_monitor.dimensions.len(), 11);
        assert!(!app.web_interface.routes.is_empty());
        let health = monitor_dimensions(&app);
        assert!(health.contains_key("overall_health"));
    }

    #[test]
    fn demonstration_runs_end_to_end() {
        let mut app = SupercomputeRApp::default();
        let demo = demonstrate_capabilities(&mut app);
        assert!(demo.contains_key("etd_validation"));
        assert_eq!(demo["etd_validation"]["provenance"], serde_json::json!("hypothetical"));
        assert_eq!(app.etd_validator.validation_history.len(), 1);
    }
}
