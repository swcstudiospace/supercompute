//! Port of `010_template-patterns/attractor_detection.jl`.
//!
//! The Julia source clusters trajectories with scikit-learn's KMeans via
//! PythonCall. KMeans is implemented here directly (deterministic seeding
//! from evenly spaced rows, Lloyd iterations) — the algorithm is the same;
//! the simplified Lyapunov and basin calculations are the source's own
//! formulas, reproduced exactly.

use crate::num::{diff, mean, std_dev};
use crate::rng::Rng;
use crate::sha256::sha256_hex;

/// Detects and analyzes attractors in dynamical systems
/// (Julia `AttractorDetector`).
#[derive(Debug, Clone)]
pub struct AttractorDetector {
    pub dimension: usize,
    pub attractors: Vec<Vec<f64>>,
    pub basins: Vec<Vec<f64>>,
    pub lyapunov_spectrum: Vec<f64>,
    pub blockchain_hash: String,
    rng: Rng,
}

impl AttractorDetector {
    /// Julia `AttractorDetector(dim=3)`.
    pub fn new(dim: usize) -> Self {
        Self::with_seed(dim, 0xA77ACC)
    }

    pub fn with_seed(dim: usize, seed: u64) -> Self {
        AttractorDetector {
            dimension: dim,
            attractors: Vec::new(),
            basins: vec![vec![0.0; dim]; dim],
            lyapunov_spectrum: vec![0.0; dim],
            blockchain_hash: sha256_hex(&format!("{dim}")),
            rng: Rng::new(seed),
        }
    }

    /// Detect attractors from system trajectories (rows = samples,
    /// columns = phase-space dimensions). Julia `detect_attractors`.
    pub fn detect_attractors(&mut self, trajectories: &[Vec<f64>]) -> Vec<Vec<f64>> {
        if trajectories.is_empty() {
            return Vec::new();
        }
        let (centers, labels) = kmeans(trajectories, 3);
        for center in &centers {
            self.attractors.push(center.clone());
        }
        self.calculate_lyapunov(trajectories);
        self.calculate_basins(trajectories, &labels, centers.len());
        self.attractors.clone()
    }

    /// The source's simplified Lyapunov calculation:
    /// `log(abs(std(diff(column))) + 1e-10)` per dimension.
    fn calculate_lyapunov(&mut self, trajectories: &[Vec<f64>]) {
        let ncols = trajectories.first().map(|r| r.len()).unwrap_or(0);
        for i in 0..self.dimension {
            if i < ncols {
                let col: Vec<f64> = trajectories.iter().map(|r| r[i]).collect();
                self.lyapunov_spectrum[i] = (std_dev(&diff(&col)).abs() + 1e-10).ln();
            }
        }
    }

    /// The source's simplified basin calculation: the matrix starts as
    /// random normals; entries within the cluster-count square are replaced
    /// by cluster population fractions.
    fn calculate_basins(&mut self, trajectories: &[Vec<f64>], labels: &[usize], n_clusters: usize) {
        let n = self.dimension;
        let mut basins: Vec<Vec<f64>> = (0..n)
            .map(|_| (0..n).map(|_| self.rng.next_gaussian()).collect())
            .collect();
        for (i, row) in basins.iter_mut().enumerate() {
            for (j, basin) in row.iter_mut().enumerate() {
                if i < n_clusters && j < n_clusters {
                    let count = labels.iter().filter(|&&l| l == i).count();
                    *basin = count as f64 / trajectories.len().max(1) as f64;
                }
            }
        }
        self.basins = basins;
    }

    /// Classify the type of attractor (Julia `classify_attractor`), from the
    /// maximum Lyapunov exponent.
    pub fn classify_attractor(&self) -> &'static str {
        let max_lyapunov = self
            .lyapunov_spectrum
            .iter()
            .copied()
            .fold(f64::NEG_INFINITY, f64::max);
        if max_lyapunov < -0.1 {
            "Fixed Point"
        } else if max_lyapunov < 0.01 {
            "Limit Cycle"
        } else if max_lyapunov < 0.5 {
            "Torus"
        } else {
            "Strange/Chaotic"
        }
    }
}

/// Deterministic KMeans (Lloyd's algorithm), standing in for
/// `sklearn.cluster.KMeans(n_clusters=3)`: centres initialise from evenly
/// spaced rows and iterate to convergence (max 100 rounds).
fn kmeans(data: &[Vec<f64>], k: usize) -> (Vec<Vec<f64>>, Vec<usize>) {
    let n = data.len();
    let k = k.min(n);
    let mut centers: Vec<Vec<f64>> = (0..k).map(|i| data[i * n / k].clone()).collect();
    let mut labels = vec![0usize; n];
    for _ in 0..100 {
        let mut changed = false;
        for (idx, point) in data.iter().enumerate() {
            let mut best = 0;
            let mut best_dist = f64::INFINITY;
            for (c, center) in centers.iter().enumerate() {
                let d: f64 = point
                    .iter()
                    .zip(center)
                    .map(|(a, b)| (a - b) * (a - b))
                    .sum();
                if d < best_dist {
                    best_dist = d;
                    best = c;
                }
            }
            if labels[idx] != best {
                labels[idx] = best;
                changed = true;
            }
        }
        for (c, center) in centers.iter_mut().enumerate().take(k) {
            let members: Vec<&Vec<f64>> = data
                .iter()
                .zip(&labels)
                .filter(|(_, &l)| l == c)
                .map(|(p, _)| p)
                .collect();
            if !members.is_empty() {
                *center = (0..center.len())
                    .map(|d| mean(&members.iter().map(|m| m[d]).collect::<Vec<_>>()))
                    .collect();
            }
        }
        if !changed {
            break;
        }
    }
    (centers, labels)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_cluster_centres() {
        // Two tight clusters in 2-D, detector dimension 2.
        let mut data: Vec<Vec<f64>> = Vec::new();
        for i in 0..10 {
            data.push(vec![0.0 + i as f64 * 0.01, 0.0]);
            data.push(vec![10.0 + i as f64 * 0.01, 10.0]);
        }
        let mut det = AttractorDetector::with_seed(2, 1);
        let attractors = det.detect_attractors(&data);
        assert_eq!(attractors.len(), 3); // k = 3 as in the source
        assert_eq!(det.basins.len(), 2);
        assert_eq!(det.lyapunov_spectrum.len(), 2);
    }

    #[test]
    fn constant_trajectory_is_fixed_point() {
        let data = vec![vec![1.0, 2.0]; 20];
        let mut det = AttractorDetector::with_seed(2, 2);
        det.detect_attractors(&data);
        // std of diff of a constant column is 0 → log(1e-10) ≈ -23 < -0.1.
        assert_eq!(det.classify_attractor(), "Fixed Point");
    }
}
