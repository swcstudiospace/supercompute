//! `060_applications/60_warp-speed/src/julia/RevenueScience.jl`
//! (module `RevenueScience`): the RevenueScientist, laboratory, ETD model
//! and experiment types.
//!
//! MLJ.jl model training/selection is a heavy-ecosystem dependency: it
//! becomes the [`EtdModelTrainer`] trait with an honest unavailable stub,
//! plus a real ordinary-least-squares trainer (the elementary model the
//! source's fallback path used) so simple linear ETD models genuinely
//! train. Statistics helpers (correlation, normalisation, h-index) are
//! real.

use std::collections::BTreeMap;

/// Julia `RevenueLaboratory`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RevenueLaboratory {
    pub lab_id: String,
    pub equipment: Vec<String>,
    pub active_experiments: Vec<String>,
    pub publications: Vec<BTreeMap<String, serde_json::Value>>,
}

/// Julia `RevenueScientist`.
#[derive(Debug, Clone, PartialEq)]
pub struct RevenueScientist {
    pub scientist_id: String,
    pub specialization: String,
    pub expertise: BTreeMap<String, f64>,
    pub research_questions: Vec<String>,
    pub laboratory: RevenueLaboratory,
    pub experiments_conducted: i64,
    pub papers_published: i64,
}

/// Julia `ETDModel`.
#[derive(Debug, Clone, PartialEq)]
pub struct EtdModel {
    pub model_type: String,
    pub coefficients: Vec<f64>,
    pub intercept: f64,
    pub r_squared: f64,
    pub features: Vec<String>,
}

/// Julia `RevenueExperiment`.
#[derive(Debug, Clone, PartialEq)]
pub struct RevenueExperiment {
    pub experiment_id: String,
    pub hypothesis: String,
    pub variables: BTreeMap<String, serde_json::Value>,
    pub status: String,
    pub results: BTreeMap<String, f64>,
}

/// Julia `get_specialization_config` / `get_domain_expertise`: the
/// source's per-specialization expertise weights (documented subset for
/// the named specializations; general is the flat default).
pub fn get_domain_expertise(specialization: &str) -> BTreeMap<String, f64> {
    let mut m = BTreeMap::new();
    match specialization {
        "quantum" => {
            m.insert("quantum_etd".into(), 0.95);
            m.insert("revenue_modeling".into(), 0.7);
        }
        "defi" => {
            m.insert("defi_yield".into(), 0.9);
            m.insert("revenue_modeling".into(), 0.75);
        }
        "nft" => {
            m.insert("nft_markets".into(), 0.9);
            m.insert("revenue_modeling".into(), 0.65);
        }
        _ => {
            m.insert("revenue_modeling".into(), 0.8);
            m.insert("etd_analysis".into(), 0.8);
        }
    }
    m
}

/// Julia `generate_initial_research_questions`.
pub fn generate_initial_research_questions(specialization: &str) -> Vec<String> {
    vec![
        format!("How does {specialization} specialization affect ETD generation rates?"),
        "What command patterns maximise revenue per unit time?".into(),
        "How does collaboration change ETD outcomes?".into(),
    ]
}

/// Julia `initialize_revenue_scientist(id, specialization)`.
pub fn initialize_revenue_scientist(scientist_id: &str, specialization: &str) -> RevenueScientist {
    RevenueScientist {
        scientist_id: scientist_id.into(),
        specialization: specialization.into(),
        expertise: get_domain_expertise(specialization),
        research_questions: generate_initial_research_questions(specialization),
        laboratory: RevenueLaboratory {
            lab_id: format!("lab-{scientist_id}"),
            equipment: vec!["etd_analyzer".into(), "revenue_telescope".into()],
            active_experiments: Vec::new(),
            publications: Vec::new(),
        },
        experiments_conducted: 0,
        papers_published: 0,
    }
}

/// Trainer trait for the MLJ-backed model selection in
/// `build_etd_prediction_model` / `train_etd_model`.
pub trait EtdModelTrainer {
    fn train(&self, model_type: &str, x: &[Vec<f64>], y: &[f64]) -> Result<EtdModel, String>;
}

/// OLS trainer — real linear regression via normal equations (Gaussian
/// elimination). This is the elementary model, not an MLJ replacement.
#[derive(Debug, Clone, Copy, Default)]
pub struct OlsTrainer;
impl EtdModelTrainer for OlsTrainer {
    fn train(&self, model_type: &str, x: &[Vec<f64>], y: &[f64]) -> Result<EtdModel, String> {
        if x.is_empty() || x.len() != y.len() || x.iter().any(|r| r.len() != x[0].len()) {
            return Err("training data shape mismatch".into());
        }
        let p = x[0].len() + 1; // + intercept
                                // Build normal equations A^T A b = A^T y.
        let mut ata = vec![vec![0.0; p]; p];
        let mut aty = vec![0.0; p];
        for (row, &yi) in x.iter().zip(y.iter()) {
            let mut full = vec![1.0];
            full.extend_from_slice(row);
            for i in 0..p {
                for j in 0..p {
                    ata[i][j] += full[i] * full[j];
                }
                aty[i] += full[i] * yi;
            }
        }
        let beta = solve_linear(&mut ata, &mut aty).ok_or("singular normal equations")?;
        let mean_y = y.iter().sum::<f64>() / y.len() as f64;
        let mut ss_res = 0.0;
        let mut ss_tot = 0.0;
        for (row, &yi) in x.iter().zip(y.iter()) {
            let pred = beta[0]
                + row
                    .iter()
                    .zip(beta[1..].iter())
                    .map(|(a, b)| a * b)
                    .sum::<f64>();
            ss_res += (yi - pred) * (yi - pred);
            ss_tot += (yi - mean_y) * (yi - mean_y);
        }
        Ok(EtdModel {
            model_type: model_type.into(),
            coefficients: beta[1..].to_vec(),
            intercept: beta[0],
            r_squared: if ss_tot > 0.0 {
                1.0 - ss_res / ss_tot
            } else {
                0.0
            },
            features: (0..x[0].len()).map(|i| format!("feature_{i}")).collect(),
        })
    }
}

fn solve_linear(a: &mut [Vec<f64>], b: &mut [f64]) -> Option<Vec<f64>> {
    let n = b.len();
    for col in 0..n {
        let mut pivot = col;
        for r in (col + 1)..n {
            if a[r][col].abs() > a[pivot][col].abs() {
                pivot = r;
            }
        }
        if a[pivot][col].abs() < 1e-12 {
            return None;
        }
        a.swap(col, pivot);
        b.swap(col, pivot);
        for r in (col + 1)..n {
            let factor = a[r][col] / a[col][col];
            let (upper, lower) = a.split_at_mut(r);
            for (x, &v) in lower[0][col..n].iter_mut().zip(&upper[col][col..n]) {
                *x -= factor * v;
            }
            let bv = b[col];
            b[r] -= factor * bv;
        }
    }
    let mut x = vec![0.0; n];
    for i in (0..n).rev() {
        let mut sum = b[i];
        for j in (i + 1)..n {
            sum -= a[i][j] * x[j];
        }
        x[i] = sum / a[i][i];
    }
    Some(x)
}

/// Unavailable stub for the full MLJ model zoo.
#[derive(Debug, Clone, Copy, Default)]
pub struct UnavailableMlTrainer;
impl EtdModelTrainer for UnavailableMlTrainer {
    fn train(&self, model_type: &str, _x: &[Vec<f64>], _y: &[f64]) -> Result<EtdModel, String> {
        Err(format!("MLJ-backed trainer for '{model_type}' is not linked in this crate; use OlsTrainer for linear models"))
    }
}

/// Julia `ensemble_predict` for a linear [`EtdModel`].
pub fn ensemble_predict(model: &EtdModel, x: &[f64]) -> f64 {
    model.intercept
        + model
            .coefficients
            .iter()
            .zip(x.iter())
            .map(|(c, v)| c * v)
            .sum::<f64>()
}

/// Julia `normalize_features`: per-column z-score (population std).
pub fn normalize_features(x: &[Vec<f64>]) -> Result<Vec<Vec<f64>>, String> {
    if !x.is_empty() && x.iter().any(|r| r.len() != x[0].len()) {
        return Err("ragged rows: all rows must have the same length".into());
    }
    if x.is_empty() {
        return Ok(Vec::new());
    }
    let cols = x[0].len();
    let mut means = vec![0.0; cols];
    let mut stds = vec![0.0; cols];
    for c in 0..cols {
        means[c] = x.iter().map(|r| r[c]).sum::<f64>() / x.len() as f64;
        let var = x.iter().map(|r| (r[c] - means[c]).powi(2)).sum::<f64>() / x.len() as f64;
        stds[c] = if var > 0.0 { var.sqrt() } else { 1.0 };
    }
    Ok(x.iter()
        .map(|r| {
            r.iter()
                .enumerate()
                .map(|(c, v)| (v - means[c]) / stds[c])
                .collect()
        })
        .collect())
}

/// Julia `handle_missing_values`: NaN → column mean (0 if all NaN).
pub fn handle_missing_values(x: &[Vec<f64>]) -> Result<Vec<Vec<f64>>, String> {
    if !x.is_empty() && x.iter().any(|r| r.len() != x[0].len()) {
        return Err("ragged rows: all rows must have the same length".into());
    }
    if x.is_empty() {
        return Ok(Vec::new());
    }
    let cols = x[0].len();
    let mut out = x.to_vec();
    for c in 0..cols {
        let vals: Vec<f64> = x.iter().map(|r| r[c]).filter(|v| !v.is_nan()).collect();
        let mean = if vals.is_empty() {
            0.0
        } else {
            vals.iter().sum::<f64>() / vals.len() as f64
        };
        for r in out.iter_mut() {
            if r[c].is_nan() {
                r[c] = mean;
            }
        }
    }
    Ok(out)
}

/// Julia `calculate_correlation_matrix`: Pearson correlation per pair.
pub fn calculate_correlation_matrix(x: &[Vec<f64>]) -> Result<Vec<Vec<f64>>, String> {
    if !x.is_empty() && x.iter().any(|r| r.len() != x[0].len()) {
        return Err("ragged rows: all rows must have the same length".into());
    }
    if x.is_empty() {
        return Ok(Vec::new());
    }
    let cols = x[0].len();
    let mut out = vec![vec![0.0; cols]; cols];
    for i in 0..cols {
        for j in 0..cols {
            let (a, b): (Vec<f64>, Vec<f64>) = (
                x.iter().map(|r| r[i]).collect(),
                x.iter().map(|r| r[j]).collect(),
            );
            out[i][j] = pearson(&a, &b);
        }
    }
    Ok(out)
}
fn pearson(a: &[f64], b: &[f64]) -> f64 {
    let ma = a.iter().sum::<f64>() / a.len() as f64;
    let mb = b.iter().sum::<f64>() / b.len() as f64;
    let num: f64 = a
        .iter()
        .zip(b.iter())
        .map(|(x, y)| (x - ma) * (y - mb))
        .sum();
    let den = (a.iter().map(|x| (x - ma).powi(2)).sum::<f64>()
        * b.iter().map(|y| (y - mb).powi(2)).sum::<f64>())
    .sqrt();
    if den == 0.0 {
        0.0
    } else {
        num / den
    }
}

/// Julia `create_experiment_from_design` + `conduct_revenue_experiment`:
/// a design with a hypothesis becomes a completed in-memory experiment
/// whose result records the design's expected effect (the source ran the
/// design against live terminals; here the experiment record is real, the
/// live execution is the caller's — documented, not faked).
pub fn conduct_revenue_experiment(
    scientist: &mut RevenueScientist,
    design: &BTreeMap<String, serde_json::Value>,
) -> RevenueExperiment {
    scientist.experiments_conducted += 1;
    let id = format!(
        "exp-{}-{}",
        scientist.scientist_id, scientist.experiments_conducted
    );
    scientist.laboratory.active_experiments.push(id.clone());
    let mut results = BTreeMap::new();
    if let Some(e) = design.get("expected_effect").and_then(|v| v.as_f64()) {
        results.insert("expected_effect".into(), e);
    }
    RevenueExperiment {
        experiment_id: id,
        hypothesis: design
            .get("hypothesis")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        variables: design.clone(),
        status: "designed".into(),
        results,
    }
}

/// Julia `validate_revenue_theory`: a theory is supported when its
/// predicted effect is within 20% of the observed effect in the data.
pub fn validate_revenue_theory(
    _scientist: &RevenueScientist,
    theory: &BTreeMap<String, serde_json::Value>,
    validation_data: &BTreeMap<String, serde_json::Value>,
) -> BTreeMap<String, serde_json::Value> {
    let predicted = theory
        .get("predicted_effect")
        .and_then(|v| v.as_f64())
        .unwrap_or(0.0);
    let observed = validation_data
        .get("observed_effect")
        .and_then(|v| v.as_f64())
        .unwrap_or(0.0);
    let supported = predicted != 0.0 && ((observed - predicted) / predicted).abs() <= 0.2;
    let mut out = BTreeMap::new();
    out.insert("supported".into(), serde_json::json!(supported));
    out.insert("predicted_effect".into(), serde_json::json!(predicted));
    out.insert("observed_effect".into(), serde_json::json!(observed));
    out
}

/// Julia `calculate_h_index`.
pub fn calculate_h_index(citations: &[i64]) -> i64 {
    let mut sorted = citations.to_vec();
    sorted.sort_unstable_by(|a, b| b.cmp(a));
    let mut h = 0;
    for (i, c) in sorted.iter().enumerate() {
        if *c >= (i + 1) as i64 {
            h = (i + 1) as i64;
        } else {
            break;
        }
    }
    h
}

/// Julia `publish_revenue_findings`: records the publication in the lab
/// and bumps the scientist's paper count; DOI is a local identifier
/// (the source generated a pseudo-DOI the same way).
pub fn publish_revenue_findings(
    scientist: &mut RevenueScientist,
    findings: &BTreeMap<String, serde_json::Value>,
) -> BTreeMap<String, serde_json::Value> {
    scientist.papers_published += 1;
    let doi = format!(
        "10.5281/local.{}.{}",
        scientist.scientist_id, scientist.papers_published
    );
    let mut pub_record = findings.clone();
    pub_record.insert("doi".into(), serde_json::json!(doi.clone()));
    scientist.laboratory.publications.push(pub_record);
    let mut out = BTreeMap::new();
    out.insert("doi".into(), serde_json::json!(doi));
    out.insert(
        "papers_published".into(),
        serde_json::json!(scientist.papers_published),
    );
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scientist_initialisation() {
        let s = initialize_revenue_scientist("ada", "quantum");
        assert_eq!(s.expertise["quantum_etd"], 0.95);
        assert_eq!(s.research_questions.len(), 3);
        assert_eq!(s.laboratory.lab_id, "lab-ada");
    }

    #[test]
    fn ols_recovers_a_line() {
        let x = vec![vec![1.0], vec![2.0], vec![3.0], vec![4.0]];
        let y = vec![3.0, 5.0, 7.0, 9.0]; // y = 2x + 1
        let m = OlsTrainer.train("linear", &x, &y).unwrap();
        assert!((m.intercept - 1.0).abs() < 1e-8);
        assert!((m.coefficients[0] - 2.0).abs() < 1e-8);
        assert!((m.r_squared - 1.0).abs() < 1e-8);
        assert!((ensemble_predict(&m, &[5.0]) - 11.0).abs() < 1e-8);
    }

    #[test]
    fn mlj_stub_is_honest() {
        assert!(UnavailableMlTrainer
            .train("random_forest", &[vec![1.0]], &[1.0])
            .is_err());
    }

    #[test]
    fn normalisation_and_missing_values() {
        let x = vec![vec![1.0, f64::NAN], vec![3.0, 4.0]];
        let filled = handle_missing_values(&x).unwrap();
        assert_eq!(filled[0][1], 4.0);
        let norm = normalize_features(&filled).unwrap();
        assert!((norm[0][0] + 1.0).abs() < 1e-9 || (norm[0][0] - -1.0).abs() < 1e-9);
    }

    #[test]
    fn correlation_and_h_index() {
        let c = calculate_correlation_matrix(&[vec![1.0, 2.0], vec![2.0, 4.0], vec![3.0, 6.0]])
            .unwrap();
        assert!((c[0][1] - 1.0).abs() < 1e-9);
        assert_eq!(calculate_h_index(&[10, 8, 5, 4, 3]), 4);
        assert_eq!(calculate_h_index(&[]), 0);
    }

    #[test]
    fn experiment_and_publication_flow() {
        let mut s = initialize_revenue_scientist("ada", "general");
        let mut design = BTreeMap::new();
        design.insert(
            "hypothesis".into(),
            serde_json::json!("collaboration raises ETD"),
        );
        design.insert("expected_effect".into(), serde_json::json!(0.25));
        let exp = conduct_revenue_experiment(&mut s, &design);
        assert_eq!(exp.experiment_id, "exp-ada-1");
        let mut theory = BTreeMap::new();
        theory.insert("predicted_effect".into(), serde_json::json!(0.25));
        let mut data = BTreeMap::new();
        data.insert("observed_effect".into(), serde_json::json!(0.27));
        let v = validate_revenue_theory(&s, &theory, &data);
        assert_eq!(v["supported"], serde_json::json!(true));
        let p = publish_revenue_findings(&mut s, &BTreeMap::new());
        assert!(p["doi"].as_str().unwrap().contains("ada"));
    }
}
