//! Port of `010_template-patterns/field_protocol_shells.jl`.
//!
//! Three shells behind one trait (Julia: abstract `FieldProtocolShell` with
//! `execute_shell` dispatched per subtype). The AttractorShell's ODE is
//! integrated with classic Runge–Kutta (RK4) at the source's output step
//! (saveat 0.1 over t ∈ [0, 10]) in place of DifferentialEquations' Tsit5 —
//! both are explicit Runge–Kutta integrators of the same dynamics; only the
//! stepper differs. Constructor randomness (Julia `randn`) uses a seeded RNG.

use crate::num::{diff, C64};
use crate::rng::Rng;
use crate::sha256::sha256_hex;

/// Result of executing a shell — the three Julia return dicts, typed.
#[derive(Debug, Clone, PartialEq)]
pub enum ShellResult {
    Attractor {
        final_state: Vec<f64>,
        trajectory: Vec<Vec<f64>>,
        lyapunov: Vec<f64>,
    },
    Resonance {
        response: Vec<C64>,
        resonance_spectrum: Vec<f64>,
        quality_factor: f64,
    },
    Emergence {
        order_parameters: Vec<f64>,
        transitions: Vec<usize>,
        criticality: f64,
    },
}

/// Julia `FieldProtocolShell` (abstract) + `execute_shell`.
pub trait FieldProtocolShell {
    fn execute_shell(&mut self, input_field: &[f64]) -> ShellResult;
    fn blockchain_hash(&self) -> &str;
}

/// Julia `AttractorShell`.
#[derive(Debug, Clone)]
pub struct AttractorShell {
    pub dimension: usize,
    pub attractors: Vec<Vec<f64>>,
    pub lyapunov_exponents: Vec<f64>,
    pub blockchain_hash: String,
}

impl AttractorShell {
    /// Julia `AttractorShell(dim=3)`: three random attractors.
    pub fn new(dim: usize) -> Self {
        Self::with_seed(dim, 0xA77A)
    }

    pub fn with_seed(dim: usize, seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let attractors: Vec<Vec<f64>> = (0..3)
            .map(|_| (0..dim).map(|_| rng.next_gaussian()).collect())
            .collect();
        let lyapunov: Vec<f64> = (0..3).map(|_| rng.next_gaussian()).collect();
        AttractorShell {
            dimension: dim,
            blockchain_hash: sha256_hex(&format!("{attractors:?}")),
            attractors,
            lyapunov_exponents: lyapunov,
        }
    }
}

impl FieldProtocolShell for AttractorShell {
    fn blockchain_hash(&self) -> &str {
        &self.blockchain_hash
    }

    fn execute_shell(&mut self, input_field: &[f64]) -> ShellResult {
        let attractors = self.attractors.clone();
        let dynamics = |u: &[f64]| -> Vec<f64> {
            let mut du = vec![0.0; u.len()];
            for attractor in &attractors {
                let dist = u
                    .iter()
                    .zip(attractor)
                    .map(|(a, b)| (a - b) * (a - b))
                    .sum::<f64>()
                    .sqrt();
                if dist > 0.1 {
                    let denom = dist * dist + 1.0;
                    for i in 0..u.len() {
                        du[i] += (attractor[i] - u[i]) / denom;
                    }
                }
            }
            du
        };
        // RK4 over t ∈ [0, 10], storing every 0.1 (the source's saveat).
        let h = 0.1;
        let steps = 100;
        let mut u = input_field.to_vec();
        let mut trajectory = vec![u.clone()];
        for _ in 0..steps {
            let k1 = dynamics(&u);
            let u2: Vec<f64> = u.iter().zip(&k1).map(|(x, k)| x + 0.5 * h * k).collect();
            let k2 = dynamics(&u2);
            let u3: Vec<f64> = u.iter().zip(&k2).map(|(x, k)| x + 0.5 * h * k).collect();
            let k3 = dynamics(&u3);
            let u4: Vec<f64> = u.iter().zip(&k3).map(|(x, k)| x + h * k).collect();
            let k4 = dynamics(&u4);
            for i in 0..u.len() {
                u[i] += h / 6.0 * (k1[i] + 2.0 * k2[i] + 2.0 * k3[i] + k4[i]);
            }
            trajectory.push(u.clone());
        }
        ShellResult::Attractor {
            final_state: u,
            trajectory,
            lyapunov: self.lyapunov_exponents.clone(),
        }
    }
}

/// Julia `ResonanceShell`.
#[derive(Debug, Clone)]
pub struct ResonanceShell {
    pub frequencies: Vec<f64>,
    pub amplitudes: Vec<f64>,
    pub quality_factor: f64,
    pub blockchain_hash: String,
}

impl ResonanceShell {
    /// Julia `ResonanceShell(n_modes=5)`: frequencies 2πi, amplitudes 1.
    pub fn new(n_modes: usize) -> Self {
        let frequencies: Vec<f64> = (1..=n_modes)
            .map(|i| 2.0 * std::f64::consts::PI * i as f64)
            .collect();
        ResonanceShell {
            amplitudes: vec![1.0; n_modes],
            blockchain_hash: sha256_hex(&format!("{frequencies:?}")),
            frequencies,
            quality_factor: 10.0,
        }
    }
}

impl FieldProtocolShell for ResonanceShell {
    fn blockchain_hash(&self) -> &str {
        &self.blockchain_hash
    }

    fn execute_shell(&mut self, input_field: &[f64]) -> ShellResult {
        let mut response = Vec::with_capacity(self.frequencies.len());
        for (i, &freq) in self.frequencies.iter().enumerate() {
            let field_component = if i < input_field.len() {
                input_field[i]
            } else {
                0.0
            };
            let resonance_factor =
                self.amplitudes[i] / (1.0 + (freq - field_component.abs()).powi(2));
            response.push(C64::exp_i(freq) * (field_component * resonance_factor));
        }
        let spectrum: Vec<f64> = response.iter().map(|c| c.abs()).collect();
        ShellResult::Resonance {
            response,
            resonance_spectrum: spectrum,
            quality_factor: self.quality_factor,
        }
    }
}

/// Julia `EmergenceShell`.
#[derive(Debug, Clone)]
pub struct EmergenceShell {
    pub order_parameters: Vec<f64>,
    pub phase_transitions: Vec<usize>,
    pub criticality: f64,
    pub blockchain_hash: String,
}

impl EmergenceShell {
    /// Julia `EmergenceShell(size=10)`.
    pub fn new(size: usize) -> Self {
        let order_parameters = vec![0.0; size];
        EmergenceShell {
            blockchain_hash: sha256_hex(&format!("{order_parameters:?}")),
            order_parameters,
            phase_transitions: Vec::new(),
            criticality: 0.0,
        }
    }
}

impl FieldProtocolShell for EmergenceShell {
    fn blockchain_hash(&self) -> &str {
        &self.blockchain_hash
    }

    fn execute_shell(&mut self, input_field: &[f64]) -> ShellResult {
        let n = self.order_parameters.len();
        for i in 0..input_field.len().min(n) {
            let x = input_field[i];
            self.order_parameters[i] = x * x / (1.0 + x * x);
        }
        let gradient = diff(&self.order_parameters);
        // Julia's findall returns 1-based positions in the gradient; this
        // port stores 0-based gradient indices.
        let transitions: Vec<usize> = gradient
            .iter()
            .enumerate()
            .filter(|(_, g)| g.abs() > 0.5)
            .map(|(i, _)| i)
            .collect();
        if !transitions.is_empty() {
            self.phase_transitions.extend(&transitions);
            self.criticality = (self.criticality + 0.2).min(1.0);
        }
        ShellResult::Emergence {
            order_parameters: self.order_parameters.clone(),
            transitions,
            criticality: self.criticality,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attractor_shell_integrates_toward_attractor() {
        let mut shell = AttractorShell::with_seed(2, 7);
        shell.attractors = vec![vec![1.0, 1.0]];
        match shell.execute_shell(&[5.0, 5.0]) {
            ShellResult::Attractor {
                final_state,
                trajectory,
                ..
            } => {
                assert_eq!(trajectory.len(), 101);
                let d0 = ((5.0f64 - 1.0).powi(2) * 2.0).sqrt();
                let d1 = final_state
                    .iter()
                    .map(|x| (x - 1.0) * (x - 1.0))
                    .sum::<f64>()
                    .sqrt();
                assert!(d1 < d0, "state should move toward the attractor");
            }
            _ => panic!("wrong result variant"),
        }
    }

    #[test]
    fn resonance_shell_spectrum() {
        let mut shell = ResonanceShell::new(3);
        match shell.execute_shell(&[1.0, 0.5, 0.25]) {
            ShellResult::Resonance {
                resonance_spectrum,
                quality_factor,
                ..
            } => {
                assert_eq!(resonance_spectrum.len(), 3);
                assert_eq!(quality_factor, 10.0);
            }
            _ => panic!("wrong result variant"),
        }
    }

    #[test]
    fn emergence_shell_detects_transition() {
        let mut shell = EmergenceShell::new(3);
        match shell.execute_shell(&[0.0, 5.0, 0.0]) {
            ShellResult::Emergence {
                order_parameters,
                transitions,
                criticality,
            } => {
                // order params: [0, 25/26 ≈ 0.96, 0] → gradient ≈ [0.96, -0.96]
                assert!((order_parameters[1] - 25.0 / 26.0).abs() < 1e-12);
                assert_eq!(transitions.len(), 2);
                assert_eq!(criticality, 0.2);
            }
            _ => panic!("wrong result variant"),
        }
    }
}
