//! Port of `010_template-patterns/emergence_metrics.jl`.
//!
//! Entropy, order-parameter, complexity and mutual-information formulas are
//! the source's own. Two representation notes: matrices are row-major
//! `Vec<Vec<f64>>`, and where the source flattens a matrix (`vec(state)` in
//! the Lempel–Ziv measure) Julia's column-major order is used, as noted at
//! the call site. The Kolmogorov estimate divides the length of the state's
//! SHA-256 hex (64) by the length of its string form — the source divides
//! the hex length by the length of Julia's `string(matrix)` rendering; this
//! port uses the Rust debug rendering length, so the ratio's scale is
//! comparable but not bit-identical.

use std::collections::HashMap;

use crate::num::{diff, mean, sigmoid};
use crate::sha256::sha256_hex;

/// Analyzes emergent properties in complex systems (Julia `EmergenceAnalyzer`).
#[derive(Debug, Clone)]
pub struct EmergenceAnalyzer {
    pub order_parameters: Vec<f64>,
    pub entropy_history: Vec<f64>,
    pub complexity_measures: HashMap<String, f64>,
    pub phase_transitions: Vec<usize>,
    pub blockchain_hash: String,
}

impl Default for EmergenceAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}

impl EmergenceAnalyzer {
    pub fn new() -> Self {
        EmergenceAnalyzer {
            order_parameters: Vec::new(),
            entropy_history: Vec::new(),
            complexity_measures: HashMap::new(),
            phase_transitions: Vec::new(),
            blockchain_hash: sha256_hex("emergence-analyzer"),
        }
    }

    /// Measure emergence indicators in a system state (rows = dimensions).
    /// Julia `measure_emergence`; returns the emergence score.
    pub fn measure_emergence(&mut self, system_state: &[Vec<f64>]) -> f64 {
        let order_param = calculate_order_parameter(system_state);
        self.order_parameters.push(order_param);

        let entropy = calculate_entropy(system_state);
        self.entropy_history.push(entropy);

        self.complexity_measures.insert(
            "kolmogorov".to_string(),
            estimate_kolmogorov_complexity(system_state),
        );
        self.complexity_measures.insert(
            "lempel_ziv".to_string(),
            lempel_ziv_complexity(system_state),
        );
        self.complexity_measures.insert(
            "mutual_info".to_string(),
            mutual_information(system_state),
        );

        if self.detect_phase_transition() {
            self.phase_transitions.push(self.order_parameters.len());
        }

        self.calculate_emergence_score()
    }

    /// Julia `detect_phase_transition`: a sudden change in the order
    /// parameter over the last three measurements.
    pub fn detect_phase_transition(&self) -> bool {
        if self.order_parameters.len() < 3 {
            return false;
        }
        let recent = &self.order_parameters[self.order_parameters.len() - 3..];
        let gradient = diff(recent);
        gradient[gradient.len() - 1].abs() > 2.0 * gradient[0].abs()
    }

    /// Julia `calculate_emergence_score`.
    pub fn calculate_emergence_score(&self) -> f64 {
        let mut scores: Vec<f64> = Vec::new();
        if self.entropy_history.len() > 1 {
            let growth = (self.entropy_history[self.entropy_history.len() - 1]
                - self.entropy_history[0])
                / self.entropy_history.len() as f64;
            scores.push(sigmoid(growth));
        }
        for complexity in self.complexity_measures.values() {
            scores.push(*complexity);
        }
        let transition_score = self.phase_transitions.len() as f64
            / (self.order_parameters.len()).max(1) as f64;
        scores.push(transition_score);
        if scores.is_empty() {
            0.0
        } else {
            mean(&scores)
        }
    }
}

/// Mean field as order parameter (Julia `calculate_order_parameter`).
pub fn calculate_order_parameter(state: &[Vec<f64>]) -> f64 {
    let flat: Vec<f64> = state.iter().flatten().copied().collect();
    mean(&flat)
}

fn entropy_of_values(values: &[f64]) -> f64 {
    // Source: probs = |flat| ./ sum(|flat| .+ 1e-10); -sum(p * log(p + 1e-10) for p > 0)
    let denom: f64 = values.iter().map(|v| v.abs() + 1e-10).sum();
    let mut entropy = 0.0;
    for v in values {
        let p = v.abs() / denom;
        if p > 0.0 {
            entropy -= p * (p + 1e-10).ln();
        }
    }
    entropy
}

/// Shannon entropy of the flattened state (Julia `calculate_entropy`).
pub fn calculate_entropy(state: &[Vec<f64>]) -> f64 {
    let flat: Vec<f64> = state.iter().flatten().copied().collect();
    entropy_of_values(&flat)
}

/// Compression-ratio approximation (Julia `estimate_kolmogorov_complexity`).
pub fn estimate_kolmogorov_complexity(state: &[Vec<f64>]) -> f64 {
    let data_str = format!("{state:?}");
    let compressed_size = sha256_hex(&data_str).len() as f64;
    compressed_size / data_str.len() as f64
}

/// Simplified Lempel–Ziv complexity (Julia `lempel_ziv_complexity`).
/// The state is binarised against its mean and flattened column-major,
/// matching Julia's `vec`.
pub fn lempel_ziv_complexity(state: &[Vec<f64>]) -> f64 {
    if state.is_empty() || state[0].is_empty() {
        return 0.0;
    }
    let threshold = calculate_order_parameter(state);
    let rows = state.len();
    let cols = state[0].len();
    let mut sequence: Vec<bool> = Vec::with_capacity(rows * cols);
    for c in 0..cols {
        for r in 0..rows {
            sequence.push(state[r][c] > threshold);
        }
    }
    let mut complexity = 1.0;
    let mut i = 0usize;
    while i < sequence.len() {
        let mut j = 1usize;
        while i + j <= sequence.len() && j < 10 {
            let window = &sequence[i..i + j];
            let start = i.saturating_sub(j);
            let previous = &sequence[start..i];
            if window == previous {
                complexity += 0.1;
            }
            j += 1;
        }
        i += 1;
    }
    complexity / sequence.len() as f64
}

/// Simplified mutual information between rows and columns
/// (Julia `mutual_information`).
pub fn mutual_information(state: &[Vec<f64>]) -> f64 {
    if state.is_empty() {
        return 0.0;
    }
    let row_means: Vec<f64> = state.iter().map(|r| mean(r)).collect();
    let cols = state[0].len();
    let col_means: Vec<f64> = (0..cols)
        .map(|c| mean(&state.iter().map(|r| r[c]).collect::<Vec<_>>()))
        .collect();
    entropy_of_values(&row_means) + entropy_of_values(&col_means) - calculate_entropy(state)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entropy_of_uniform_state_is_positive() {
        let state = vec![vec![1.0, 1.0], vec![1.0, 1.0]];
        let e = calculate_entropy(&state);
        // probs ≈ 0.25 each → entropy ≈ ln 4 ≈ 1.386
        assert!((e - std::f64::consts::LN_2 * 2.0).abs() < 0.01);
    }

    #[test]
    fn measure_emergence_records_history() {
        let mut analyzer = EmergenceAnalyzer::new();
        let state = vec![vec![0.1, 0.9], vec![0.4, 0.6]];
        let score = analyzer.measure_emergence(&state);
        assert_eq!(analyzer.order_parameters.len(), 1);
        assert_eq!(analyzer.entropy_history.len(), 1);
        assert!(analyzer.complexity_measures.contains_key("kolmogorov"));
        assert!(score >= 0.0);
    }

    #[test]
    fn phase_transition_detection() {
        let mut analyzer = EmergenceAnalyzer::new();
        analyzer.order_parameters = vec![1.0, 1.1, 3.0];
        assert!(analyzer.detect_phase_transition());
        analyzer.order_parameters = vec![1.0, 1.1, 1.2];
        assert!(!analyzer.detect_phase_transition());
    }
}
