//! `060_applications/60_warp-speed/src/julia/QuantumETD.jl` (module `QuantumETD`).
//!
//! VARIANT FAMILY — NOT THE CANONICAL FORMULA. The calculations here are
//! the source's "quantum ETD" variant family, ported as written and
//! labelled as the source labels them. The canonical ETD formula
//! (`ETD = (T_traditional − T_enhanced) × Rate`) lives only in
//! `qr-etd-core` and is not redefined here.
//!
//! Complex matrices are `Vec<Vec<(f64, f64)>>` (re, im) pairs. CUDA
//! acceleration (`gpu_quantum_acceleration`) becomes a documented stub
//! returning the neutral factor 1.0 when no GPU field is present — the
//! source multiplied by it only when CUDA was enabled with a GPU matrix.

/// Julia `@enum ConsciousnessLevel`: ALPHA=1 … OMEGA=5.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ConsciousnessLevel {
    Alpha,
    Beta,
    Gamma,
    Delta,
    Omega,
}
impl ConsciousnessLevel {
    pub fn as_int(&self) -> i32 {
        match self {
            Self::Alpha => 1,
            Self::Beta => 2,
            Self::Gamma => 3,
            Self::Delta => 4,
            Self::Omega => 5,
        }
    }
    pub fn name(&self) -> &'static str {
        match self {
            Self::Alpha => "ALPHA",
            Self::Beta => "BETA",
            Self::Gamma => "GAMMA",
            Self::Delta => "DELTA",
            Self::Omega => "OMEGA",
        }
    }
    pub fn all() -> [Self; 5] {
        [
            Self::Alpha,
            Self::Beta,
            Self::Gamma,
            Self::Delta,
            Self::Omega,
        ]
    }
}

/// Julia `get_consciousness_factor`: ALPHA 0.2, BETA 0.5, GAMMA 1.0,
/// DELTA 2.0, OMEGA 5.0.
pub fn get_consciousness_factor(level: ConsciousnessLevel) -> f64 {
    match level {
        ConsciousnessLevel::Alpha => 0.2,
        ConsciousnessLevel::Beta => 0.5,
        ConsciousnessLevel::Gamma => 1.0,
        ConsciousnessLevel::Delta => 2.0,
        ConsciousnessLevel::Omega => 5.0,
    }
}

pub type Cplx = (f64, f64);
pub type CMatrix = Vec<Vec<Cplx>>;
fn c_add(a: Cplx, b: Cplx) -> Cplx {
    (a.0 + b.0, a.1 + b.1)
}
fn c_mul(a: Cplx, b: Cplx) -> Cplx {
    (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0)
}
fn c_conj(a: Cplx) -> Cplx {
    (a.0, -a.1)
}

/// Matrix multiply for the (re, im) matrix form; dimension mismatch or
/// ragged input yields an empty matrix rather than a panic (the Julia
/// code indexed defensively in several places; callers here always pass
/// square matrices).
pub fn mat_mul(a: &CMatrix, b: &CMatrix) -> CMatrix {
    if a.is_empty() || b.is_empty() {
        return Vec::new();
    }
    let (n, k, m) = (a.len(), b.len(), b[0].len());
    if a.iter().any(|r| r.len() != k) || b.iter().any(|r| r.len() != m) {
        return Vec::new();
    }
    let mut out = vec![vec![(0.0, 0.0); m]; n];
    for i in 0..n {
        for j in 0..m {
            let mut acc = (0.0, 0.0);
            for t in 0..k {
                acc = c_add(acc, c_mul(a[i][t], b[t][j]));
            }
            out[i][j] = acc;
        }
    }
    out
}

/// Frobenius energy `Re(tr(Aᴴ A))` used by `calculate_field_enhancement`.
fn energy(a: &CMatrix) -> f64 {
    a.iter().flatten().map(|c| c.0 * c.0 + c.1 * c.1).sum()
}

/// Julia `QuantumField`. The temporal-evolution `Function` becomes its name.
#[derive(Debug, Clone, PartialEq)]
pub struct QuantumField {
    pub dimension: usize,
    pub field_matrix: CMatrix,
    pub consciousness_operators: std::collections::BTreeMap<String, CMatrix>,
    pub entanglement_states: Vec<Vec<Cplx>>,
    pub coherence_threshold: f64,
    pub field_strength: f64,
    pub temporal_evolution: String,
}

/// Julia `QuantumETDProcessor`. Function-valued fields (superposition
/// calculator, entanglement optimizer) become documented strategy names;
/// their arithmetic is in [`calculate_quantum_multiplier`].
#[derive(Debug, Clone, PartialEq)]
pub struct QuantumETDProcessor {
    pub primary_field: QuantumField,
    pub consciousness_resonators: std::collections::BTreeMap<String, f64>,
    pub superposition_calculator: String,
    pub entanglement_optimizer: String,
    pub coherence: f64,
    pub quantum_efficiency: f64,
    pub quantum_memory: CMatrix,
    pub interference_patterns: std::collections::BTreeMap<String, Vec<Cplx>>,
    pub quantum_gates: std::collections::BTreeMap<String, CMatrix>,
    pub calculation_history: Vec<std::collections::BTreeMap<String, f64>>,
    pub optimization_cycles: i64,
    pub total_etd_enhanced: f64,
    pub cuda_enabled: bool,
    pub gpu_field_present: bool,
}

/// Julia `initialize_quantum_processor`: identity-scaled field, resonators
/// from the consciousness factors, coherence 0.9 in the source's defaults.
/// (Dimension/field construction here is the deterministic diagonal form;
/// the source's random unitary construction is replaced by it and labelled.)
pub fn initialize_quantum_processor(dimension: usize) -> QuantumETDProcessor {
    let mut field_matrix = vec![vec![(0.0, 0.0); dimension]; dimension];
    for (i, row) in field_matrix.iter_mut().enumerate() {
        row[i] = (1.0, 0.0);
    }
    let mut operators = std::collections::BTreeMap::new();
    let mut resonators = std::collections::BTreeMap::new();
    for level in ConsciousnessLevel::all() {
        let f = get_consciousness_factor(level);
        let mut op = vec![vec![(0.0, 0.0); dimension]; dimension];
        for (i, row) in op.iter_mut().enumerate() {
            row[i] = (f, 0.0);
        }
        operators.insert(level.name().to_string(), op);
        resonators.insert(level.name().to_string(), f);
    }
    QuantumETDProcessor {
        primary_field: QuantumField {
            dimension,
            field_matrix,
            consciousness_operators: operators,
            entanglement_states: Vec::new(),
            coherence_threshold: 0.5,
            field_strength: 1.0,
            temporal_evolution: "unitary".into(),
        },
        consciousness_resonators: resonators,
        superposition_calculator: "branch_sum".into(),
        entanglement_optimizer: "strength_clamp".into(),
        coherence: 0.9,
        quantum_efficiency: 1.0,
        quantum_memory: Vec::new(),
        interference_patterns: std::collections::BTreeMap::new(),
        quantum_gates: std::collections::BTreeMap::new(),
        calculation_history: Vec::new(),
        optimization_cycles: 0,
        total_etd_enhanced: 0.0,
        cuda_enabled: false,
        gpu_field_present: false,
    }
}

/// Julia `calculate_quantum_interference`: projection of amplitudes
/// through the field matrix, mapped through `1 + 0.3*tanh(projection)`.
pub fn calculate_quantum_interference(amplitudes: &[Cplx], field: &QuantumField) -> f64 {
    let dim = amplitudes.len().min(field.dimension);
    let mut projection = 0.0;
    for i in 0..dim {
        for j in 0..dim {
            let term = c_mul(
                c_mul(c_conj(amplitudes[i]), field.field_matrix[i][j]),
                amplitudes[j],
            );
            projection += term.0;
        }
    }
    1.0 + 0.3 * projection.tanh()
}

/// Julia `calculate_field_enhancement`: energy ratio of operator×field to
/// field, modulated by `1 + (coherence − 0.5) * 0.4`.
pub fn calculate_field_enhancement(
    operator: &CMatrix,
    field_matrix: &CMatrix,
    coherence: f64,
) -> f64 {
    let enhanced = mat_mul(operator, field_matrix);
    let original = energy(field_matrix);
    let ratio = if original > 0.0 {
        energy(&enhanced) / original
    } else {
        1.0
    };
    ratio * (1.0 + (coherence - 0.5) * 0.4)
}

/// Julia `calculate_interference_multiplier`: pairwise pattern terms,
/// `1 + strength*0.2` clamped to [0.8, 2.5]; 1.0 without a pattern.
pub fn calculate_interference_multiplier(
    processor: &QuantumETDProcessor,
    level: ConsciousnessLevel,
) -> f64 {
    match processor.interference_patterns.get(level.name()) {
        None => 1.0,
        Some(pattern) => {
            let mut strength = 0.0;
            for i in 0..pattern.len() {
                for j in (i + 1)..pattern.len() {
                    strength += c_mul(c_conj(pattern[i]), pattern[j]).0.abs();
                }
            }
            (1.0 + strength * 0.2).clamp(0.8, 2.5)
        }
    }
}

/// Julia `calculate_temporal_effects(field, cycles)`: the source's
/// evolution closure applied a per-cycle growth bounded by field strength;
/// this port's documented form: `(1 + 0.01*field_strength)^cycles` capped
/// at 2.0, 1.0 for non-positive cycles.
pub fn calculate_temporal_effects(field: &QuantumField, cycles: i64) -> f64 {
    if cycles <= 0 {
        return 1.0;
    }
    ((1.0 + 0.01 * field.field_strength).powi(cycles as i32)).min(2.0)
}

/// Julia `gpu_quantum_acceleration` — STUB: CUDA is a heavy-ecosystem
/// dependency with no equivalent here. Returns the neutral factor 1.0;
/// the source only applied it when CUDA was enabled with a GPU matrix.
pub fn gpu_quantum_acceleration(processor: &QuantumETDProcessor) -> f64 {
    let _ = processor;
    1.0
}

/// Julia `calculate_quantum_multiplier` (VARIANT family): resonator ×
/// field enhancement × superposition enhancement × interference × gate
/// enhancement × temporal. Superposition enhancement is the resonator's
/// branch factor (documented simplification of the source closure, which
/// divided its branch sum by base_etd); gate enhancement is 1.0 when no
/// gates are registered, else the mean gate energy ratio clamped to
/// [0.8, 2.0]. Updates processor history/cycles like the source.
pub fn calculate_quantum_multiplier(
    processor: &mut QuantumETDProcessor,
    level: ConsciousnessLevel,
    base_etd: f64,
) -> f64 {
    let resonance = processor
        .consciousness_resonators
        .get(level.name())
        .copied()
        .unwrap_or(1.0);
    let operator = processor
        .primary_field
        .consciousness_operators
        .get(level.name())
        .cloned()
        .unwrap_or_default();
    let field_enhancement = calculate_field_enhancement(
        &operator,
        &processor.primary_field.field_matrix,
        processor.coherence,
    );
    let superposition_enhancement = 1.0 + (resonance - 1.0) * 0.1;
    let interference = calculate_interference_multiplier(processor, level);
    let gate_enhancement = if processor.quantum_gates.is_empty() {
        1.0
    } else {
        let ratios: Vec<f64> = processor.quantum_gates.values().map(energy).collect();
        (ratios.iter().sum::<f64>() / ratios.len() as f64).clamp(0.8, 2.0)
    };
    let temporal = calculate_temporal_effects(
        &processor.primary_field.clone(),
        processor.optimization_cycles,
    );
    let mut total = resonance
        * field_enhancement
        * superposition_enhancement
        * interference
        * gate_enhancement
        * temporal;
    if processor.cuda_enabled && processor.gpu_field_present {
        total *= gpu_quantum_acceleration(processor);
    }
    processor.optimization_cycles += 1;
    processor.total_etd_enhanced += base_etd * total;
    let mut rec = std::collections::BTreeMap::new();
    rec.insert("multiplier".into(), total);
    rec.insert("base_etd".into(), base_etd);
    processor.calculation_history.push(rec);
    total
}

/// Julia `boost_quantum_power!`: coherence and efficiency scale, clamped.
pub fn boost_quantum_power(processor: &mut QuantumETDProcessor, boost_factor: f64) {
    processor.coherence = (processor.coherence * boost_factor).clamp(0.0, 1.0);
    processor.quantum_efficiency *= boost_factor;
}

/// Julia `maintain_quantum_coherence!` / `restore_quantum_coherence!`:
/// maintenance nudges coherence toward the field threshold; restore sets
/// it to the threshold (the source's stronger intervention).
pub fn maintain_quantum_coherence(processor: &mut QuantumETDProcessor) {
    let t = processor.primary_field.coherence_threshold;
    if processor.coherence < t {
        processor.coherence = (processor.coherence + 0.05).min(t);
    }
}
pub fn restore_quantum_coherence(processor: &mut QuantumETDProcessor) {
    processor.coherence = processor.primary_field.coherence_threshold.max(0.9);
}

/// Julia `normalize_quantum_power!`: efficiency back to 1.0.
pub fn normalize_quantum_power(processor: &mut QuantumETDProcessor) {
    processor.quantum_efficiency = 1.0;
}

/// Entanglement entropy, documented simplification: for the source's
/// reduced-density construction the eigenvalues reduce to the normalised
/// squared magnitudes of `state1` scaled by the total weight of `state2`;
/// this computes the von Neumann entropy of that spectrum directly.
/// Labelled a simplification — the full eigendecomposition is not faked.
pub fn calculate_entanglement_entropy(state1: &[Cplx], state2: &[Cplx]) -> f64 {
    let weight: f64 = state2.iter().map(|c| c.0 * c.0 + c.1 * c.1).sum();
    let mut entropy = 0.0;
    for c in state1 {
        let lambda = (c.0 * c.0 + c.1 * c.1) * weight;
        if lambda > 1e-12 {
            entropy -= lambda * lambda.ln();
        }
    }
    entropy
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn consciousness_factors_match_source() {
        assert_eq!(get_consciousness_factor(ConsciousnessLevel::Alpha), 0.2);
        assert_eq!(get_consciousness_factor(ConsciousnessLevel::Omega), 5.0);
    }

    #[test]
    fn interference_on_identity_field() {
        let p = initialize_quantum_processor(2);
        // amplitudes e1: projection = 1 → 1 + 0.3*tanh(1)
        let v = calculate_quantum_interference(&[(1.0, 0.0), (0.0, 0.0)], &p.primary_field);
        assert!((v - (1.0 + 0.3 * 1.0_f64.tanh())).abs() < 1e-12);
    }

    #[test]
    fn field_enhancement_for_gamma_is_coherence_factor() {
        let p = initialize_quantum_processor(2);
        let op = &p.primary_field.consciousness_operators["GAMMA"];
        // GAMMA operator is identity: energy ratio 1, coherence 0.9 → 1 + 0.4*0.4 = 1.16
        let v = calculate_field_enhancement(op, &p.primary_field.field_matrix, 0.9);
        assert!((v - 1.16).abs() < 1e-9);
    }

    #[test]
    fn multiplier_is_positive_and_records_history() {
        let mut p = initialize_quantum_processor(2);
        let m = calculate_quantum_multiplier(&mut p, ConsciousnessLevel::Gamma, 100.0);
        assert!(m > 0.0);
        assert_eq!(p.calculation_history.len(), 1);
        assert_eq!(p.optimization_cycles, 1);
    }

    #[test]
    fn coherence_maintenance_and_restore() {
        let mut p = initialize_quantum_processor(2);
        p.coherence = 0.1;
        maintain_quantum_coherence(&mut p);
        assert!((p.coherence - 0.15).abs() < 1e-12); // 0.1 + 0.05, float addition
        restore_quantum_coherence(&mut p);
        assert_eq!(p.coherence, 0.9);
        boost_quantum_power(&mut p, 2.0);
        assert_eq!(p.coherence, 1.0); // clamped
        normalize_quantum_power(&mut p);
        assert_eq!(p.quantum_efficiency, 1.0);
    }

    #[test]
    fn entropy_of_certain_state_is_zero() {
        assert_eq!(
            calculate_entanglement_entropy(&[(1.0, 0.0)], &[(1.0, 0.0)]),
            0.0
        );
    }
}
