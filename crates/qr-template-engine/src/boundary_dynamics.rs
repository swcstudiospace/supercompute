//! Port of `010_template-patterns/boundary_dynamics.jl` — complete in the
//! source at 55 lines: a boundary matrix with permeability/flow-rate, and
//! one gradient-flow evolution step. The Julia constructor fills the
//! boundary matrix with `randn`; here a seeded generator is used.

use crate::rng::Rng;

/// Julia `BoundaryDynamics`.
#[derive(Debug, Clone)]
pub struct BoundaryDynamics {
    pub dimension: usize,
    pub boundary_matrix: Vec<Vec<f64>>,
    pub permeability: f64,
    pub flow_rate: f64,
}

impl BoundaryDynamics {
    /// Julia `BoundaryDynamics(dim=10)` (permeability 0.5, flow rate 1.0).
    pub fn new(dim: usize) -> Self {
        Self::with_seed(dim, 0xB00DA)
    }

    pub fn with_seed(dim: usize, seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let boundary_matrix = (0..dim)
            .map(|_| (0..dim).map(|_| rng.next_gaussian()).collect())
            .collect();
        BoundaryDynamics {
            dimension: dim,
            boundary_matrix,
            permeability: 0.5,
            flow_rate: 1.0,
        }
    }

    /// One boundary evolution step (Julia `evolve_boundary!`):
    /// flow = permeability × flow_rate × (external − internal), applied
    /// symmetrically with step `dt` (source default 0.01).
    pub fn evolve_boundary(
        &self,
        internal_state: &[f64],
        external_state: &[f64],
        dt: f64,
    ) -> (Vec<f64>, Vec<f64>) {
        let new_internal: Vec<f64> = internal_state
            .iter()
            .zip(external_state)
            .map(|(i, e)| {
                let flow = self.permeability * self.flow_rate * (e - i);
                i + dt * flow
            })
            .collect();
        let new_external: Vec<f64> = internal_state
            .iter()
            .zip(external_state)
            .map(|(i, e)| {
                let flow = self.permeability * self.flow_rate * (e - i);
                e - dt * flow
            })
            .collect();
        (new_internal, new_external)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evolve_moves_states_toward_each_other() {
        let bd = BoundaryDynamics::with_seed(2, 3);
        let (ni, ne) = bd.evolve_boundary(&[0.0, 0.0], &[10.0, 10.0], 0.01);
        // flow = 0.5 * 1.0 * 10 = 5; step = 0.05
        assert_eq!(ni, vec![0.05, 0.05]);
        assert_eq!(ne, vec![9.95, 9.95]);
    }

    #[test]
    fn defaults_match_source() {
        let bd = BoundaryDynamics::new(4);
        assert_eq!(bd.permeability, 0.5);
        assert_eq!(bd.flow_rate, 1.0);
        assert_eq!(bd.boundary_matrix.len(), 4);
    }
}
