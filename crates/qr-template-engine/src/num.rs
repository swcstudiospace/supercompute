//! Numeric helpers shared by the template modules: a small complex type,
//! statistics matching Julia's `Statistics` semantics (sample std), and a
//! Hermitian eigenvalue solver (Jacobi) standing in for
//! `LinearAlgebra.eigvals` on the small dense matrices these templates use.

use std::ops::{Add, Div, Mul, Neg, Sub};

/// Complex number (Julia `ComplexF64`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct C64 {
    pub re: f64,
    pub im: f64,
}

impl C64 {
    pub const ZERO: C64 = C64 { re: 0.0, im: 0.0 };
    pub const I: C64 = C64 { re: 0.0, im: 1.0 };

    pub fn new(re: f64, im: f64) -> Self {
        C64 { re, im }
    }
    pub fn from_real(re: f64) -> Self {
        C64 { re, im: 0.0 }
    }
    pub fn conj(self) -> Self {
        C64 {
            re: self.re,
            im: -self.im,
        }
    }
    pub fn abs(self) -> f64 {
        (self.re * self.re + self.im * self.im).sqrt()
    }
    pub fn abs2(self) -> f64 {
        self.re * self.re + self.im * self.im
    }
    pub fn arg(self) -> f64 {
        self.im.atan2(self.re)
    }
    /// `exp(self)` for complex self.
    pub fn exp(self) -> Self {
        let e = self.re.exp();
        C64 {
            re: e * self.im.cos(),
            im: e * self.im.sin(),
        }
    }
    /// `exp(i * theta)` (Julia `exp(im * x)` for real x).
    pub fn exp_i(theta: f64) -> Self {
        C64 {
            re: theta.cos(),
            im: theta.sin(),
        }
    }
}

impl Add for C64 {
    type Output = C64;
    fn add(self, o: C64) -> C64 {
        C64::new(self.re + o.re, self.im + o.im)
    }
}
impl Sub for C64 {
    type Output = C64;
    fn sub(self, o: C64) -> C64 {
        C64::new(self.re - o.re, self.im - o.im)
    }
}
impl Mul for C64 {
    type Output = C64;
    fn mul(self, o: C64) -> C64 {
        C64::new(
            self.re * o.re - self.im * o.im,
            self.re * o.im + self.im * o.re,
        )
    }
}
impl Mul<f64> for C64 {
    type Output = C64;
    fn mul(self, s: f64) -> C64 {
        C64::new(self.re * s, self.im * s)
    }
}
impl Div<f64> for C64 {
    type Output = C64;
    fn div(self, s: f64) -> C64 {
        C64::new(self.re / s, self.im / s)
    }
}
impl Neg for C64 {
    type Output = C64;
    fn neg(self) -> C64 {
        C64::new(-self.re, -self.im)
    }
}

pub fn mean(values: &[f64]) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    values.iter().sum::<f64>() / values.len() as f64
}

/// Sample standard deviation (Julia `Statistics.std`, corrected by default).
pub fn std_dev(values: &[f64]) -> f64 {
    if values.len() < 2 {
        return 0.0;
    }
    let m = mean(values);
    (values.iter().map(|v| (v - m) * (v - m)).sum::<f64>() / (values.len() - 1) as f64).sqrt()
}

/// Julia `diff`: successive differences.
pub fn diff(values: &[f64]) -> Vec<f64> {
    values.windows(2).map(|w| w[1] - w[0]).collect()
}

pub fn sigmoid(x: f64) -> f64 {
    1.0 / (1.0 + (-x).exp())
}

/// Euclidean norm (Julia `norm` for vectors).
pub fn norm(values: &[f64]) -> f64 {
    values.iter().map(|v| v * v).sum::<f64>().sqrt()
}

/// Normalise a complex vector to unit norm; a zero vector is returned
/// unchanged (Julia's `normalize` would produce NaNs — this port guards the
/// degenerate case instead, which only arises for all-zero inputs).
pub fn normalize_complex(v: &[C64]) -> Vec<C64> {
    let n = v.iter().map(|c| c.abs2()).sum::<f64>().sqrt();
    if n == 0.0 {
        return v.to_vec();
    }
    v.iter().map(|c| *c / n).collect()
}

/// Eigenvalues of a Hermitian matrix via cyclic Jacobi rotations
/// (phase rotation to real-ify each pivot, then a real Givens rotation).
/// Sufficient for the small (≤16×16) density/Hamiltonian matrices in this
/// crate; converges quadratically.
pub fn hermitian_eigenvalues(input: &[Vec<C64>]) -> Vec<f64> {
    let n = input.len();
    if n == 0 {
        return Vec::new();
    }
    let mut a = input.to_vec();
    for _sweep in 0..100 {
        let mut off = 0.0;
        for (p, row) in a.iter().enumerate() {
            for v in row.iter().skip(p + 1) {
                off += v.abs2();
            }
        }
        if off < 1e-24 {
            break;
        }
        for p in 0..n {
            for q in (p + 1)..n {
                let apq = a[p][q];
                if apq.abs() < 1e-15 {
                    continue;
                }
                // Phase rotation: scale column/row q so a[p][q] becomes real.
                let alpha = apq.arg();
                let d = C64::exp_i(-alpha); // multiply column q
                let d_conj = d.conj(); // multiply row q
                for row in a.iter_mut() {
                    row[q] = row[q] * d;
                }
                for v in a[q].iter_mut() {
                    *v = d_conj * *v;
                }
                let r = a[p][q].re;
                if r.abs() < 1e-15 {
                    continue;
                }
                // Real Jacobi rotation on (p, q).
                let tau = (a[q][q].re - a[p][p].re) / (2.0 * r);
                let t = tau.signum() / (tau.abs() + (1.0 + tau * tau).sqrt());
                let c = 1.0 / (1.0 + t * t).sqrt();
                let s = t * c;
                // A := A * J (columns p, q)
                for row in a.iter_mut() {
                    let aip = row[p];
                    let aiq = row[q];
                    row[p] = aip * c - aiq * s;
                    row[q] = aip * s + aiq * c;
                }
                // A := J^T * A (rows p, q)
                let (upper, lower) = a.split_at_mut(q);
                for (vp, vq) in upper[p].iter_mut().zip(lower[0].iter_mut()) {
                    let apj = *vp;
                    let aqj = *vq;
                    *vp = apj * c - aqj * s;
                    *vq = apj * s + aqj * c;
                }
            }
        }
    }
    (0..n).map(|i| a[i][i].re).collect()
}

/// Complex matrix product.
pub fn mat_mul(a: &[Vec<C64>], b: &[Vec<C64>]) -> Vec<Vec<C64>> {
    let n = a.len();
    let m = if n > 0 { b[0].len() } else { 0 };
    let k = if n > 0 { a[0].len() } else { 0 };
    let mut out = vec![vec![C64::ZERO; m]; n];
    for i in 0..n {
        for kk in 0..k {
            for j in 0..m {
                out[i][j] = out[i][j] + a[i][kk] * b[kk][j];
            }
        }
    }
    out
}

/// Matrix exponential via Taylor series. Used with the small argument
/// norms of the Schrödinger-style evolution in `unified_field_engine`
/// (dt = 0.01), where the series converges rapidly; 40 terms are far beyond
/// machine precision there.
pub fn mat_exp(a: &[Vec<C64>]) -> Vec<Vec<C64>> {
    let n = a.len();
    let mut result: Vec<Vec<C64>> = (0..n)
        .map(|i| {
            (0..n)
                .map(|j| {
                    if i == j {
                        C64::from_real(1.0)
                    } else {
                        C64::ZERO
                    }
                })
                .collect()
        })
        .collect();
    let mut term = result.clone();
    for k in 1..40 {
        term = mat_mul(&term, a);
        let inv_fact = 1.0 / (1..=k).map(|i| i as f64).product::<f64>();
        for i in 0..n {
            for j in 0..n {
                result[i][j] = result[i][j] + term[i][j] * inv_fact;
            }
        }
    }
    result
}

/// Naive DFT — stands in for FFTW at the template scale (signals here are
/// short); the transform itself is exact, only the algorithm differs
/// (O(n²) instead of O(n log n)).
pub fn dft(signal: &[f64]) -> Vec<C64> {
    let n = signal.len();
    (0..n)
        .map(|k| {
            let mut sum = C64::ZERO;
            for (t, &x) in signal.iter().enumerate() {
                let angle = -2.0 * std::f64::consts::PI * (k * t) as f64 / n as f64;
                sum = sum + C64::exp_i(angle) * x;
            }
            sum
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eigenvalues_of_pure_state_density() {
        // |+> state density matrix: eigenvalues {1, 0}.
        let half = C64::from_real(0.5);
        let rho = vec![vec![half, half], vec![half, half]];
        let mut ev = hermitian_eigenvalues(&rho);
        ev.sort_by(|a, b| b.partial_cmp(a).unwrap());
        assert!((ev[0] - 1.0).abs() < 1e-9);
        assert!(ev[1].abs() < 1e-9);
    }

    #[test]
    fn eigenvalues_of_diagonal() {
        let m = vec![
            vec![C64::from_real(3.0), C64::ZERO],
            vec![C64::ZERO, C64::from_real(-1.0)],
        ];
        let mut ev = hermitian_eigenvalues(&m);
        ev.sort_by(|a, b| a.partial_cmp(b).unwrap());
        assert_eq!(ev, vec![-1.0, 3.0]);
    }

    #[test]
    fn dft_of_constant_is_dc_only() {
        let x = dft(&[1.0, 1.0, 1.0, 1.0]);
        assert!((x[0].re - 4.0).abs() < 1e-9);
        assert!(x[1].abs() < 1e-9);
    }

    #[test]
    fn mat_exp_of_zero_is_identity() {
        let z = vec![vec![C64::ZERO; 2]; 2];
        let e = mat_exp(&z);
        assert_eq!(e[0][0], C64::from_real(1.0));
        assert_eq!(e[0][1], C64::ZERO);
    }
}
