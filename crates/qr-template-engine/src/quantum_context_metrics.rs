//! Port of `010_template-patterns/quantum_context_metrics.jl`.
//!
//! State vectors and density matrices are explicit `C64` vectors/matrices;
//! the von Neumann entropy uses the Hermitian Jacobi eigensolver in
//! [`crate::num`] in place of `LinearAlgebra.eigvals`. Gate application
//! reproduces the source's simplification exactly: the gate matrix is
//! applied to the first `gate_dim` components of the state vector as a
//! block (the source does not do a tensor-product gate application either).

use crate::num::{hermitian_eigenvalues, normalize_complex, sigmoid, std_dev, C64};
use crate::rng::Rng;
use crate::sha256::sha256_hex;

/// Tracks quantum properties of context states (Julia `QuantumMetrics`).
#[derive(Debug, Clone)]
pub struct QuantumMetrics {
    pub state_vector: Vec<C64>,
    pub density_matrix: Vec<Vec<C64>>,
    pub entanglement_entropy: f64,
    pub coherence_measure: f64,
    pub fidelity_history: Vec<f64>,
    pub blockchain_hash: String,
}

/// The gates the source's `apply_quantum_gate` accepts as symbols.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuantumGate {
    Hadamard,
    Phase,
    Cnot,
}

impl QuantumMetrics {
    /// Julia `QuantumMetrics(dim=8)`: a random normalised state.
    pub fn new(dim: usize) -> Self {
        Self::with_seed(dim, 0x9AE7)
    }

    pub fn with_seed(dim: usize, seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let raw: Vec<C64> = (0..dim)
            .map(|_| C64::new(rng.next_gaussian(), rng.next_gaussian()))
            .collect();
        let state_vector = normalize_complex(&raw);
        let density_matrix = density_from_state(&state_vector);
        QuantumMetrics {
            blockchain_hash: sha256_hex(&format!("{state_vector:?}")),
            state_vector,
            density_matrix,
            entanglement_entropy: 0.0,
            coherence_measure: 1.0,
            fidelity_history: Vec::new(),
        }
    }

    /// Measure quantum properties of a context (Julia
    /// `measure_quantum_context`); returns the quantum score.
    pub fn measure_quantum_context(&mut self, context_state: &[f64]) -> f64 {
        let dim = self.state_vector.len();
        let quantum_state = encode_to_quantum(context_state, dim);

        let fidelity = calculate_fidelity(&self.state_vector, &quantum_state);
        self.fidelity_history.push(fidelity);

        self.state_vector = quantum_state;
        self.density_matrix = density_from_state(&self.state_vector);
        self.entanglement_entropy = calculate_entanglement_entropy(&self.density_matrix);
        self.coherence_measure = calculate_coherence(&self.density_matrix);

        self.compute_quantum_score()
    }

    /// Combine the quantum metrics into a single score
    /// (Julia `compute_quantum_score`).
    pub fn compute_quantum_score(&self) -> f64 {
        let mut scores = vec![sigmoid(self.entanglement_entropy), self.coherence_measure];
        if self.fidelity_history.len() > 1 {
            let stability = (-std_dev(&self.fidelity_history)).exp();
            scores.push(stability);
        }
        crate::num::mean(&scores)
    }

    /// Apply a quantum gate to the context state (Julia `apply_quantum_gate`).
    pub fn apply_quantum_gate(&mut self, gate: QuantumGate) {
        let matrix: Vec<Vec<C64>> = match gate {
            QuantumGate::Hadamard => {
                let s = 1.0 / std::f64::consts::SQRT_2;
                vec![
                    vec![C64::from_real(s), C64::from_real(s)],
                    vec![C64::from_real(s), C64::from_real(-s)],
                ]
            }
            QuantumGate::Phase => vec![
                vec![C64::from_real(1.0), C64::ZERO],
                vec![C64::ZERO, C64::I],
            ],
            QuantumGate::Cnot => vec![
                vec![C64::from_real(1.0), C64::ZERO, C64::ZERO, C64::ZERO],
                vec![C64::ZERO, C64::from_real(1.0), C64::ZERO, C64::ZERO],
                vec![C64::ZERO, C64::ZERO, C64::ZERO, C64::from_real(1.0)],
                vec![C64::ZERO, C64::ZERO, C64::from_real(1.0), C64::ZERO],
            ],
        };
        self.apply_gate(&matrix);
    }

    /// The source's `apply_gate!`: apply the gate to the first `gate_dim`
    /// components as a block, then renormalise and rebuild the density
    /// matrix.
    fn apply_gate(&mut self, gate: &[Vec<C64>]) {
        let dim = self.state_vector.len();
        let gate_dim = gate.len();
        if gate_dim <= dim {
            let affected: Vec<C64> = self.state_vector[..gate_dim].to_vec();
            for (out, row) in self.state_vector.iter_mut().zip(gate) {
                let mut sum = C64::ZERO;
                for (&g, &a) in row[..gate_dim].iter().zip(&affected) {
                    sum = sum + g * a;
                }
                *out = sum;
            }
            self.state_vector = normalize_complex(&self.state_vector);
            self.density_matrix = density_from_state(&self.state_vector);
        }
    }
}

fn density_from_state(state: &[C64]) -> Vec<Vec<C64>> {
    state
        .iter()
        .map(|a| state.iter().map(|b| *a * b.conj()).collect())
        .collect()
}

/// Encode a classical state into quantum amplitudes
/// (Julia `encode_to_quantum`): amplitude x/(1+|x|), phase 2πi/dim.
pub fn encode_to_quantum(classical_state: &[f64], dim: usize) -> Vec<C64> {
    let mut encoded = vec![C64::ZERO; dim];
    for i in 0..classical_state.len().min(dim) {
        let x = classical_state[i];
        let amplitude = x / (1.0 + x.abs());
        let phase = 2.0 * std::f64::consts::PI * i as f64 / dim as f64;
        encoded[i] = C64::exp_i(phase) * amplitude;
    }
    normalize_complex(&encoded)
}

/// Quantum fidelity between two states: |⟨s1|s2⟩|² (Julia `calculate_fidelity`).
pub fn calculate_fidelity(state1: &[C64], state2: &[C64]) -> f64 {
    let mut dot = C64::ZERO;
    for (a, b) in state1.iter().zip(state2) {
        dot = dot + a.conj() * *b;
    }
    dot.abs2()
}

/// Von Neumann entropy of a density matrix (Julia
/// `calculate_entanglement_entropy`): −Σ λ ln λ over eigenvalues > 1e-10.
pub fn calculate_entanglement_entropy(density_matrix: &[Vec<C64>]) -> f64 {
    let eigenvals = hermitian_eigenvalues(density_matrix);
    let mut entropy = 0.0;
    for lambda in eigenvals {
        if lambda > 1e-10 {
            entropy -= lambda * lambda.ln();
        }
    }
    entropy
}

/// l1-norm coherence measure (Julia `calculate_coherence`).
pub fn calculate_coherence(density_matrix: &[Vec<C64>]) -> f64 {
    let n = density_matrix.len();
    if n < 2 {
        return 0.0;
    }
    let mut off_diagonal_sum = 0.0;
    for (i, row) in density_matrix.iter().enumerate() {
        for (j, v) in row.iter().enumerate() {
            if i != j {
                off_diagonal_sum += v.abs();
            }
        }
    }
    off_diagonal_sum / (n * (n - 1)) as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pure_state_has_zero_entropy() {
        let m = QuantumMetrics::with_seed(4, 3);
        let entropy = calculate_entanglement_entropy(&m.density_matrix);
        assert!(entropy.abs() < 1e-8, "entropy {entropy}");
    }

    #[test]
    fn fidelity_of_identical_states_is_one() {
        let m = QuantumMetrics::with_seed(4, 3);
        assert!((calculate_fidelity(&m.state_vector, &m.state_vector) - 1.0).abs() < 1e-12);
    }

    #[test]
    fn measure_updates_state_and_scores() {
        let mut m = QuantumMetrics::with_seed(8, 5);
        let score = m.measure_quantum_context(&[0.5, 0.25, 0.75]);
        assert_eq!(m.fidelity_history.len(), 1);
        assert!((0.0..=1.0).contains(&score));
    }

    #[test]
    fn hadamard_gate_preserves_norm() {
        let mut m = QuantumMetrics::with_seed(4, 5);
        m.apply_quantum_gate(QuantumGate::Hadamard);
        let norm: f64 = m.state_vector.iter().map(|c| c.abs2()).sum();
        assert!((norm - 1.0).abs() < 1e-12);
    }

    #[test]
    fn encode_is_normalised() {
        let v = encode_to_quantum(&[1.0, 2.0, 3.0], 8);
        let norm: f64 = v.iter().map(|c| c.abs2()).sum();
        assert!((norm - 1.0).abs() < 1e-12);
    }
}
