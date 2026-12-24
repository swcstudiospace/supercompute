//! qr-wasm-kernels — WebAssembly-oriented numeric kernels.
//!
//! Rust rewrite of `110_REASSEMBLY/julia-wasm-integration/minimal_julia_wasm_test.jl`
//! (module `MinimalWASMTest`). The Julia original used raw pointers
//! (`Ptr{Float64}` + `unsafe_load`/`unsafe_store!`) because it was probing
//! Julia→WASM compilation; the Rust form takes slices, which is the safe
//! equivalent surface, and keeps every function's arithmetic identical.
//! No workspace dependencies, per the design of record.
//!
//! This file was unassigned in the §6.1 crate map (57 of 58 files mapped);
//! the coordinator ruling for W3 part C makes it this 13th crate.

use std::collections::BTreeMap;

/// Julia `simple_math(x, y) = sqrt(x*x + y*y)`.
pub fn simple_math(x: f64, y: f64) -> f64 {
    (x * x + y * y).sqrt()
}

/// Julia `pattern_recognition_kernel(data, length)`: root-mean-square of
/// the data; an empty slice yields 0.0 (the source's `length <= 0` guard).
pub fn pattern_recognition_kernel(data: &[f64]) -> f64 {
    if data.is_empty() {
        return 0.0;
    }
    let sum_squares: f64 = data.iter().map(|v| v * v).sum();
    (sum_squares / data.len() as f64).sqrt()
}

/// Julia `consciousness_multiplier(level)`: `2.5^(level-1)` for levels
/// 1..=5 (Alpha 1.0, Beta 2.5, Gamma 6.25, Delta 15.625, Omega 39.0625);
/// any other level yields 1.0.
pub fn consciousness_multiplier(level: i32) -> f64 {
    if !(1..=5).contains(&level) {
        return 1.0;
    }
    2.5_f64.powi(level - 1)
}

/// Julia `fibonacci_iterative(n)`: iterative Fibonacci; `n <= 1` returns
/// `n` itself (so negative inputs pass through, as in the source).
pub fn fibonacci_iterative(n: i32) -> i64 {
    if n <= 1 {
        return n as i64;
    }
    let (mut a, mut b): (i64, i64) = (0, 1);
    for _ in 2..=n {
        let next = a + b;
        a = b;
        b = next;
    }
    b
}

/// Julia `vector_operations(a, b, result, length)`: `result[i] = a[i] + b[i]*2`.
/// Panics if the slices differ in length — the Julia pointer form would
/// have read/written out of bounds; a loud panic is the honest Rust
/// equivalent rather than silent truncation.
pub fn vector_operations(a: &[f64], b: &[f64], result: &mut [f64]) {
    assert_eq!(a.len(), b.len(), "vector_operations: length mismatch");
    assert_eq!(a.len(), result.len(), "vector_operations: length mismatch");
    for i in 0..a.len() {
        result[i] = a[i] + b[i] * 2.0;
    }
}

/// Aggregate of the source's `test_all_functions` checks.
#[derive(Debug, Clone, PartialEq)]
pub struct WasmTestResults {
    pub simple_math: f64,
    pub consciousness_levels: Vec<f64>,
    pub fibonacci_10: i64,
    pub pattern_recognition: f64,
    pub vector_operations: Vec<f64>,
}

/// Julia `test_all_functions()` — the same sample inputs and computations.
pub fn test_all_functions() -> WasmTestResults {
    let mut out = vec![0.0; 3];
    vector_operations(&[1.0, 2.0, 3.0], &[4.0, 5.0, 6.0], &mut out);
    WasmTestResults {
        simple_math: simple_math(3.0, 4.0),
        consciousness_levels: (1..=5).map(consciousness_multiplier).collect(),
        fibonacci_10: fibonacci_iterative(10),
        pattern_recognition: pattern_recognition_kernel(&[1.0, 2.0, 3.0, 4.0, 5.0]),
        vector_operations: out,
    }
}

/// Julia `benchmark_wasm_functions(iterations)`: runs each kernel
/// `iterations` times and returns elapsed milliseconds per kernel, keyed
/// as in the source. Timing values are inherently non-deterministic; the
/// keys and the work performed are the contract.
pub fn benchmark_wasm_functions(iterations: usize) -> BTreeMap<String, f64> {
    use std::time::Instant;
    let mut map = BTreeMap::new();
    let t = Instant::now();
    for i in 0..iterations {
        std::hint::black_box(simple_math(i as f64, (i + 1) as f64));
    }
    map.insert("simple_math_ms".into(), t.elapsed().as_secs_f64() * 1000.0);
    let t = Instant::now();
    for i in 0..iterations {
        std::hint::black_box(consciousness_multiplier(((i % 5) + 1) as i32));
    }
    map.insert(
        "consciousness_multiplier_ms".into(),
        t.elapsed().as_secs_f64() * 1000.0,
    );
    let t = Instant::now();
    for _ in 0..iterations {
        std::hint::black_box(fibonacci_iterative(20));
    }
    map.insert("fibonacci_ms".into(), t.elapsed().as_secs_f64() * 1000.0);
    map
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simple_math_is_hypotenuse() {
        assert_eq!(simple_math(3.0, 4.0), 5.0);
        assert_eq!(simple_math(0.0, 0.0), 0.0);
    }

    #[test]
    fn pattern_kernel_is_rms_and_empty_is_zero() {
        // Source test data [1..5]: sqrt(55/5) = sqrt(11).
        assert!(
            (pattern_recognition_kernel(&[1.0, 2.0, 3.0, 4.0, 5.0]) - 11.0_f64.sqrt()).abs()
                < 1e-12
        );
        assert_eq!(pattern_recognition_kernel(&[]), 0.0);
    }

    #[test]
    fn consciousness_levels_match_source_table() {
        let expected = [1.0, 2.5, 6.25, 15.625, 39.0625];
        for (i, e) in expected.iter().enumerate() {
            assert_eq!(consciousness_multiplier((i + 1) as i32), *e);
        }
        assert_eq!(consciousness_multiplier(0), 1.0);
        assert_eq!(consciousness_multiplier(6), 1.0);
    }

    #[test]
    fn fibonacci_values() {
        assert_eq!(fibonacci_iterative(0), 0);
        assert_eq!(fibonacci_iterative(1), 1);
        assert_eq!(fibonacci_iterative(10), 55);
        assert_eq!(fibonacci_iterative(20), 6765);
    }

    #[test]
    fn vector_ops_formula() {
        let mut out = [0.0; 3];
        vector_operations(&[1.0, 2.0, 3.0], &[4.0, 5.0, 6.0], &mut out);
        assert_eq!(out, [9.0, 12.0, 15.0]);
    }

    #[test]
    fn test_all_matches_source_expectations() {
        let r = test_all_functions();
        assert_eq!(r.simple_math, 5.0);
        assert_eq!(r.fibonacci_10, 55);
        assert_eq!(r.vector_operations, vec![9.0, 12.0, 15.0]);
    }

    #[test]
    fn benchmark_returns_source_keys() {
        let b = benchmark_wasm_functions(10);
        assert!(b.contains_key("simple_math_ms"));
        assert!(b.contains_key("consciousness_multiplier_ms"));
        assert!(b.contains_key("fibonacci_ms"));
    }
}
