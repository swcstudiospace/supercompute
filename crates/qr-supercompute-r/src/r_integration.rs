//! `060_applications/60_claude-code/SupercomputeR/src/RIntegration.jl`
//! (module `RIntegration`) — FFI boundary, like the Python bridge in
//! `qr-rainforest-core`.
//!
//! The Julia file's function is R interoperability via RCall.jl
//! (statistical modeling, visualisation pipelines, ML workflows through
//! R). No R interpreter is linked into this crate, so the module models
//! the bridge's API and reports capabilities honestly: interpreter-bound
//! operations return [`RBridgeError::Unavailable`]. The pure statistics
//! the source also implemented in Julia itself (`entropy`, `hist`) are
//! implemented for real, as is a native descriptive-statistics analysis
//! that does not claim to be R.

use std::collections::BTreeMap;

/// Errors from the R FFI boundary.
#[derive(Debug, Clone, PartialEq)]
pub enum RBridgeError {
    Unavailable(String),
}
impl std::fmt::Display for RBridgeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RBridgeError::Unavailable(m) => write!(f, "R bridge unavailable: {m}"),
        }
    }
}
impl std::error::Error for RBridgeError {}

fn unavailable(what: &str) -> RBridgeError {
    RBridgeError::Unavailable(format!("{what} requires a live R interpreter (RCall equivalent), which is not linked into this crate"))
}

/// Julia `RVisualizationConfig`.
#[derive(Debug, Clone, PartialEq)]
pub struct RVisualizationConfig {
    pub plot_type: String,
    pub width: i64,
    pub height: i64,
    pub theme: String,
}
impl Default for RVisualizationConfig {
    fn default() -> Self {
        RVisualizationConfig {
            plot_type: "ggplot".into(),
            width: 800,
            height: 600,
            theme: "minimal".into(),
        }
    }
}

/// Julia `RAnalysisResult`.
#[derive(Debug, Clone, PartialEq)]
pub struct RAnalysisResult {
    pub analysis_type: String,
    pub summary_statistics: BTreeMap<String, f64>,
    pub model_coefficients: BTreeMap<String, f64>,
    pub p_values: BTreeMap<String, f64>,
    pub r_squared: f64,
    pub performed_by: String,
}

/// Capability report for the R bridge.
#[derive(Debug, Clone, PartialEq)]
pub struct RCapabilities {
    pub r_linked: bool,
    pub statistical_modeling: bool,
    pub visualization: bool,
    pub ml_workflow: bool,
    pub native_statistics: bool,
}

/// Julia `RShowcase` + `initialize_r_session!`: the session state is the
/// capability report; initialisation never pretends R started.
#[derive(Debug, Clone, PartialEq)]
pub struct RShowcase {
    pub session_active: bool,
    pub capabilities: RCapabilities,
    pub visualization_config: RVisualizationConfig,
}
impl RShowcase {
    pub fn initialize() -> Self {
        RShowcase {
            session_active: false,
            capabilities: RCapabilities {
                r_linked: false,
                statistical_modeling: false,
                visualization: false,
                ml_workflow: false,
                native_statistics: true,
            },
            visualization_config: RVisualizationConfig::default(),
        }
    }
    /// Julia `demonstrate_r_capabilities` — interpreter-bound.
    pub fn demonstrate_r_capabilities(
        &self,
    ) -> Result<BTreeMap<String, serde_json::Value>, RBridgeError> {
        Err(unavailable("demonstrate_r_capabilities"))
    }
    /// Julia `julia_to_r_analysis_pipeline` — interpreter-bound.
    pub fn julia_to_r_analysis_pipeline(
        &self,
        _data: &[f64],
    ) -> Result<RAnalysisResult, RBridgeError> {
        Err(unavailable("julia_to_r_analysis_pipeline"))
    }
    /// Julia `r_to_julia_computation_pipeline` — interpreter-bound.
    pub fn r_to_julia_computation_pipeline(
        &self,
        _script: &str,
    ) -> Result<serde_json::Value, RBridgeError> {
        Err(unavailable("r_to_julia_computation_pipeline"))
    }
    /// Julia `advanced_statistical_analysis` via R — interpreter-bound.
    /// Use [`native_statistical_analysis`] for the native equivalent.
    pub fn advanced_statistical_analysis(
        &self,
        _data: &[f64],
    ) -> Result<RAnalysisResult, RBridgeError> {
        Err(unavailable("advanced_statistical_analysis (R)"))
    }
}

/// Native descriptive statistics — NOT R, and labelled as such in
/// `performed_by`. Mean/median/std/min/max plus a one-sample t-statistic
/// against 0.
pub fn native_statistical_analysis(data: &[f64]) -> RAnalysisResult {
    let mut summary = BTreeMap::new();
    let mean = crate::etd_validator::mean(data);
    let sd = crate::etd_validator::std_dev(data);
    summary.insert("mean".into(), mean);
    summary.insert("median".into(), crate::etd_validator::median(data));
    summary.insert("std".into(), sd);
    summary.insert(
        "min".into(),
        if data.is_empty() {
            0.0
        } else {
            data.iter().copied().fold(f64::INFINITY, f64::min)
        },
    );
    summary.insert(
        "max".into(),
        if data.is_empty() {
            0.0
        } else {
            data.iter().copied().fold(f64::NEG_INFINITY, f64::max)
        },
    );
    summary.insert("count".into(), data.len() as f64);
    let t_stat = if sd > 0.0 && !data.is_empty() {
        mean / (sd / (data.len() as f64).sqrt())
    } else {
        0.0
    };
    summary.insert("t_statistic_vs_zero".into(), t_stat);
    RAnalysisResult {
        analysis_type: "descriptive".into(),
        summary_statistics: summary,
        model_coefficients: BTreeMap::new(),
        p_values: BTreeMap::new(),
        r_squared: 0.0,
        performed_by: "native-rust (not R)".into(),
    }
}

/// Julia `entropy(x)`: Shannon entropy of the empirical distribution
/// (natural log), as written in the source file.
pub fn entropy(x: &[f64]) -> f64 {
    if x.is_empty() {
        return 0.0;
    }
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for v in x {
        *counts.entry(format!("{v}")).or_insert(0) += 1;
    }
    let n = x.len() as f64;
    counts
        .values()
        .map(|c| {
            let p = *c as f64 / n;
            -p * p.ln()
        })
        .sum()
}

/// Julia `hist(x, nbins)`: equal-width histogram returning (edges, counts).
pub fn hist(x: &[f64], nbins: usize) -> (Vec<f64>, Vec<usize>) {
    if x.is_empty() || nbins == 0 {
        return (Vec::new(), Vec::new());
    }
    let min = x.iter().copied().fold(f64::INFINITY, f64::min);
    let max = x.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let width = if max > min {
        (max - min) / nbins as f64
    } else {
        1.0
    };
    let edges: Vec<f64> = (0..=nbins).map(|i| min + width * i as f64).collect();
    let mut counts = vec![0usize; nbins];
    for v in x {
        let mut idx = ((v - min) / width) as usize;
        if idx >= nbins {
            idx = nbins - 1;
        }
        counts[idx] += 1;
    }
    (edges, counts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r_is_honestly_unavailable() {
        let s = RShowcase::initialize();
        assert!(!s.session_active);
        assert!(!s.capabilities.r_linked);
        assert!(s.capabilities.native_statistics);
        assert!(matches!(
            s.demonstrate_r_capabilities(),
            Err(RBridgeError::Unavailable(_))
        ));
        assert!(matches!(
            s.julia_to_r_analysis_pipeline(&[1.0]),
            Err(RBridgeError::Unavailable(_))
        ));
    }

    #[test]
    fn native_analysis_is_labelled_and_real() {
        let r = native_statistical_analysis(&[1.0, 2.0, 3.0, 4.0]);
        assert_eq!(r.summary_statistics["mean"], 2.5);
        assert_eq!(r.summary_statistics["median"], 2.5);
        assert_eq!(r.performed_by, "native-rust (not R)");
    }

    #[test]
    fn entropy_and_hist() {
        // Fair coin over two symbols: entropy = ln 2.
        assert!((entropy(&[0.0, 1.0, 0.0, 1.0]) - std::f64::consts::LN_2).abs() < 1e-12);
        assert_eq!(entropy(&[5.0, 5.0]), 0.0);
        let (edges, counts) = hist(&[0.0, 0.5, 1.0], 2);
        assert_eq!(edges.len(), 3);
        assert_eq!(counts.iter().sum::<usize>(), 3);
    }
}
