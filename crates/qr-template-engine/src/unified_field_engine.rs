//! Port of `010_template-patterns/unified_field_engine.jl`.
//!
//! The 4-D field tensor is stored flat (`Vec<C64>`, index
//! `((μ·d + ν)·d + ρ)·d + σ`). The consciousness field's Schrödinger-style
//! evolution uses a Taylor-series matrix exponential (see
//! [`crate::num::mat_exp`]) in place of Julia's `exp` on matrices, and the
//! Hamiltonian is drawn from the engine's seeded RNG where the source draws
//! `randn` fresh on every call. The field equations, action functional,
//! decoherence, anchoring cadence (every 5 steps) and unification rule are
//! the source's.

use std::collections::HashMap;

use crate::num::{mat_exp, normalize_complex, C64};
use crate::rng::Rng;
use crate::sha256::sha256_hex;

/// Represents the unified field combining all fundamental forces
/// (Julia `UnifiedField`).
#[derive(Debug, Clone)]
pub struct UnifiedField {
    pub dimension: usize,
    /// Flat 4-D tensor, `dim^4` entries.
    pub field_tensor: Vec<C64>,
    pub metric_tensor: Vec<Vec<f64>>,
    pub consciousness_field: Vec<C64>,
    pub action_functional: f64,
    pub coupling_constants: HashMap<String, f64>,
    pub blockchain_hash: String,
}

impl UnifiedField {
    /// Julia `UnifiedField(dim=4)`.
    pub fn new(dim: usize) -> Self {
        Self::with_seed(dim, 0xF1E1D)
    }

    pub fn with_seed(dim: usize, seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let field_tensor: Vec<C64> = (0..dim.pow(4))
            .map(|_| C64::new(rng.next_gaussian(), rng.next_gaussian()))
            .collect();
        let mut metric_tensor: Vec<Vec<f64>> = (0..dim)
            .map(|i| (0..dim).map(|j| if i == j { 1.0 } else { 0.0 }).collect())
            .collect();
        if dim > 0 {
            metric_tensor[0][0] = -1.0; // Minkowski signature
        }
        let consciousness_raw: Vec<C64> = (0..dim * dim)
            .map(|_| C64::new(rng.next_gaussian(), rng.next_gaussian()))
            .collect();
        let coupling_constants = HashMap::from([
            ("electromagnetic".to_string(), 1.0 / 137.0),
            ("strong".to_string(), 1.0),
            ("weak".to_string(), 1e-6),
            ("gravitational".to_string(), 6.67e-11),
            ("consciousness".to_string(), 0.1),
        ]);
        UnifiedField {
            dimension: dim,
            blockchain_hash: sha256_hex(&format!("{field_tensor:?}")),
            field_tensor,
            metric_tensor,
            consciousness_field: normalize_complex(&consciousness_raw),
            action_functional: 0.0,
            coupling_constants,
        }
    }

    #[inline]
    fn idx(&self, mu: usize, nu: usize, rho: usize, sigma: usize) -> usize {
        let d = self.dimension;
        ((mu * d + nu) * d + rho) * d + sigma
    }

    pub fn tensor_at(&self, mu: usize, nu: usize, rho: usize, sigma: usize) -> C64 {
        self.field_tensor[self.idx(mu, nu, rho, sigma)]
    }
}

/// Orchestrates unified field operations (Julia `UnifiedFieldEngine`).
#[derive(Debug, Clone)]
pub struct UnifiedFieldEngine {
    pub field: UnifiedField,
    pub evolution_history: Vec<UnifiedField>,
    pub quantum_state: HashMap<String, f64>,
    pub web3_anchors: Vec<String>,
    rng: Rng,
}

impl Default for UnifiedFieldEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl UnifiedFieldEngine {
    pub fn new() -> Self {
        Self::with_seed(0xE161E)
    }

    pub fn with_seed(seed: u64) -> Self {
        let quantum_state = HashMap::from([
            ("coherence".to_string(), 1.0),
            ("entanglement".to_string(), 0.0),
            ("superposition".to_string(), 1.0),
            ("decoherence_rate".to_string(), 0.01),
        ]);
        UnifiedFieldEngine {
            field: UnifiedField::with_seed(4, seed ^ 0x5EED),
            evolution_history: Vec::new(),
            quantum_state,
            web3_anchors: Vec::new(),
            rng: Rng::new(seed),
        }
    }

    /// Evolve the unified field through time (Julia
    /// `evolve_unified_field!`, default 10 steps).
    pub fn evolve_unified_field(&mut self, time_steps: usize) -> UnifiedField {
        for t in 1..=time_steps {
            self.evolution_history.push(self.field.clone());

            let equations = calculate_field_equations(&self.field);
            update_field_tensor(&mut self.field, &equations, 0.01);
            self.evolve_consciousness();
            self.field.action_functional = calculate_action(&self.field);
            self.apply_decoherence();

            if t % 5 == 0 {
                let anchor = create_blockchain_anchor(&self.field);
                self.web3_anchors.push(anchor);
            }
        }
        self.field.clone()
    }

    /// Schrödinger-like evolution of the consciousness field:
    /// Ψ(t+dt) = exp(−iHdt)Ψ(t) with dt = 0.01 (Julia `evolve_consciousness!`).
    fn evolve_consciousness(&mut self) {
        let h = self.create_consciousness_hamiltonian();
        let n = h.len();
        let dt = 0.01;
        let scaled: Vec<Vec<C64>> = (0..n)
            .map(|i| {
                (0..n)
                    .map(|j| C64::new(h[i][j].im * dt, -h[i][j].re * dt)) // -i * H * dt
                    .collect()
            })
            .collect();
        let exp_h = mat_exp(&scaled);
        let psi = self.field.consciousness_field.clone();
        let mut next = vec![C64::ZERO; n];
        for i in 0..n {
            for j in 0..n.min(psi.len()) {
                next[i] = next[i] + exp_h[i][j] * psi[j];
            }
        }
        self.field.consciousness_field = normalize_complex(&next);
    }

    /// Julia `create_consciousness_hamiltonian`: a random Hermitian matrix
    /// with the consciousness coupling added to the diagonal.
    fn create_consciousness_hamiltonian(&mut self) -> Vec<Vec<C64>> {
        let n = self.field.consciousness_field.len();
        let mut h: Vec<Vec<C64>> = (0..n)
            .map(|_| {
                (0..n)
                    .map(|_| C64::new(self.rng.next_gaussian(), self.rng.next_gaussian()))
                    .collect()
            })
            .collect();
        // Make Hermitian: H = (H + H*) / 2
        // Updated in place, row-major: later entries read earlier results.
        for (i, j) in (0..n).flat_map(|i| (0..n).map(move |j| (i, j))) {
            h[i][j] = (h[i][j] + h[j][i].conj()) * 0.5;
        }
        let coupling = self.field.coupling_constants["consciousness"];
        let diag_shift = self.field.tensor_at(0, 0, 0, 0).re * coupling;
        let shifted = self.field.dimension * self.field.dimension;
        for (i, row) in h.iter_mut().enumerate().take(shifted) {
            row[i] = row[i] + C64::from_real(diag_shift);
        }
        h
    }

    /// Environmental decoherence (Julia `apply_decoherence!`).
    fn apply_decoherence(&mut self) {
        let rate = self.quantum_state["decoherence_rate"];
        let coherence = self.quantum_state["coherence"] * (1.0 - rate);
        self.quantum_state
            .insert("coherence".to_string(), coherence);
        let superposition = self.quantum_state["superposition"] * 0.99;
        self.quantum_state
            .insert("superposition".to_string(), superposition);
    }

    /// Unify multiple field theories into a single framework
    /// (Julia `unify_fields`): each supplied tensor is added with the
    /// electromagnetic coupling, then the sum is divided by the number of
    /// fields (the source divides by the total field count).
    pub fn unify_fields(&mut self, fields: &[Vec<C64>]) -> UnifiedField {
        let coupling = self.field.coupling_constants["electromagnetic"];
        for field_data in fields {
            for (slot, value) in self.field.field_tensor.iter_mut().zip(field_data) {
                *slot = *slot + *value * coupling;
            }
        }
        if !fields.is_empty() {
            let divisor = fields.len() as f64;
            for slot in self.field.field_tensor.iter_mut() {
                *slot = *slot / divisor;
            }
        }
        let phase = C64::exp_i(std::f64::consts::FRAC_PI_4);
        let rotated: Vec<C64> = self
            .field
            .consciousness_field
            .iter()
            .map(|c| *c * phase)
            .collect();
        self.field.consciousness_field = normalize_complex(&rotated);
        self.field.action_functional = calculate_action(&self.field);
        self.field.clone()
    }

    /// Extract the consciousness field state for analysis
    /// (Julia `extract_consciousness_state`).
    pub fn extract_consciousness_state(&self) -> ConsciousnessState {
        ConsciousnessState {
            amplitude: self
                .field
                .consciousness_field
                .iter()
                .map(|c| c.abs())
                .collect(),
            phase: self
                .field
                .consciousness_field
                .iter()
                .map(|c| c.arg())
                .collect(),
            entropy: -self
                .field
                .consciousness_field
                .iter()
                .map(|c| {
                    let p = c.abs2();
                    p * (p + 1e-10).ln()
                })
                .sum::<f64>(),
            coherence: self.quantum_state["coherence"],
        }
    }
}

/// The dict returned by Julia's `extract_consciousness_state`, typed.
#[derive(Debug, Clone, PartialEq)]
pub struct ConsciousnessState {
    pub amplitude: Vec<f64>,
    pub phase: Vec<f64>,
    pub entropy: f64,
    pub coherence: f64,
}

/// Simplified Einstein–Maxwell–Yang–Mills equations (Julia
/// `calculate_field_equations`): each component is the Riemann component
/// plus the electromagnetic coupling times F[μ,ν] = tensor[μ,ν,0,0].
pub fn calculate_field_equations(field: &UnifiedField) -> Vec<C64> {
    let d = field.dimension;
    let alpha = field.coupling_constants["electromagnetic"];
    let mut equations = vec![C64::ZERO; d.pow(4)];
    for mu in 0..d {
        for nu in 0..d {
            for rho in 0..d {
                for sigma in 0..d {
                    let r = calculate_riemann_component(field, mu, nu, rho, sigma);
                    let f = field.tensor_at(mu, nu, 0, 0);
                    equations[field.idx(mu, nu, rho, sigma)] = r + f * alpha;
                }
            }
        }
    }
    equations
}

/// Simplified Riemann tensor component (Julia `calculate_riemann_component`):
/// Γ = ½(g[μ,ρ]·g[ν,σ] − g[μ,σ]·g[ν,ρ]).
pub fn calculate_riemann_component(
    field: &UnifiedField,
    mu: usize,
    nu: usize,
    rho: usize,
    sigma: usize,
) -> C64 {
    let g = &field.metric_tensor;
    C64::from_real(0.5 * (g[mu][rho] * g[nu][sigma] - g[mu][sigma] * g[nu][rho]))
}

/// Euler integration with divergence cap (Julia `update_field_tensor!`).
pub fn update_field_tensor(field: &mut UnifiedField, equations: &[C64], dt: f64) {
    for (slot, eq) in field.field_tensor.iter_mut().zip(equations) {
        *slot = *slot + *eq * dt;
    }
    let max_val = field
        .field_tensor
        .iter()
        .map(|c| c.abs())
        .fold(0.0f64, f64::max);
    if max_val > 10.0 {
        let scale = max_val / 10.0;
        for slot in field.field_tensor.iter_mut() {
            *slot = *slot / scale;
        }
    }
}

/// The action functional S = ∫L d⁴x with the source's Lagrangian split
/// (Julia `calculate_action`): kinetic − potential + consciousness-coupled
/// interaction between the tensor's [0,0,:,:] slice and Ψ.
pub fn calculate_action(field: &UnifiedField) -> f64 {
    let kinetic: f64 = field.field_tensor.iter().map(|c| c.abs2()).sum();
    let potential: f64 = field.consciousness_field.iter().map(|c| c.abs2()).sum();
    let d = field.dimension;
    let mut interaction = C64::ZERO;
    for rho in 0..d {
        for sigma in 0..d {
            let psi_idx = rho * d + sigma;
            if psi_idx < field.consciousness_field.len() {
                interaction = interaction
                    + field.tensor_at(0, 0, rho, sigma).conj() * field.consciousness_field[psi_idx];
            }
        }
    }
    kinetic - potential + field.coupling_constants["consciousness"] * interaction.re
}

/// Hash of the field state (Julia `create_blockchain_anchor`).
pub fn create_blockchain_anchor(field: &UnifiedField) -> String {
    let state_str = format!(
        "{}{}{}",
        field.field_tensor.iter().map(|c| c.abs2()).sum::<f64>(),
        field
            .consciousness_field
            .iter()
            .map(|c| c.abs2())
            .sum::<f64>(),
        field.action_functional
    );
    sha256_hex(&state_str)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn field_construction() {
        let field = UnifiedField::with_seed(4, 1);
        assert_eq!(field.field_tensor.len(), 256);
        assert_eq!(field.metric_tensor[0][0], -1.0);
        assert_eq!(field.metric_tensor[1][1], 1.0);
        let norm: f64 = field.consciousness_field.iter().map(|c| c.abs2()).sum();
        assert!((norm - 1.0).abs() < 1e-9);
        assert_eq!(field.coupling_constants["gravitational"], 6.67e-11);
    }

    #[test]
    fn evolution_records_history_and_anchors() {
        let mut engine = UnifiedFieldEngine::with_seed(2);
        engine.evolve_unified_field(10);
        assert_eq!(engine.evolution_history.len(), 10);
        assert_eq!(engine.web3_anchors.len(), 2); // steps 5 and 10
                                                  // Coherence decays by 1% per step.
        assert!((engine.quantum_state["coherence"] - 0.99f64.powi(10)).abs() < 1e-9);
        let norm: f64 = engine
            .field
            .consciousness_field
            .iter()
            .map(|c| c.abs2())
            .sum();
        assert!((norm - 1.0).abs() < 1e-9);
    }

    #[test]
    fn riemann_vanishes_for_diagonal_metric_off_diagonal_terms() {
        let field = UnifiedField::with_seed(4, 1);
        // g diagonal: Γ(μ=ν) terms cancel in this simplified form for μ=ν.
        let v = calculate_riemann_component(&field, 0, 0, 1, 2);
        assert_eq!(v, C64::ZERO);
    }

    #[test]
    fn unify_and_extract() {
        let mut engine = UnifiedFieldEngine::with_seed(3);
        let extra = vec![C64::from_real(1.0); 256];
        engine.unify_fields(&[extra]);
        let state = engine.extract_consciousness_state();
        assert_eq!(state.amplitude.len(), 16);
        assert_eq!(state.coherence, 1.0);
    }
}
