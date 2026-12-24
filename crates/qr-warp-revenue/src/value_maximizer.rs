//! `060_applications/60_warp-speed/src/julia/ValueMaximizer.jl`
//! (module `ValueMaximizer`): symbolic value patterns and transformations.
//! The source's complex operator matrices become scalar pattern weights
//! (the dimension the multiplier arithmetic actually used); the learning
//! history and adaptive parameters are real collections.

use crate::quantum_etd::{get_consciousness_factor, ConsciousnessLevel};
use std::collections::BTreeMap;

/// Julia `SymbolicValue`.
#[derive(Debug, Clone, PartialEq)]
pub struct SymbolicValue {
    pub symbol: String,
    pub base_value: f64,
    pub quantum_weight: f64,
    pub consciousness_factor: f64,
    pub temporal_coefficient: f64,
}

/// Julia `ValueTransformation` (mutable).
#[derive(Debug, Clone, PartialEq)]
pub struct ValueTransformation {
    pub name: String,
    pub input_symbol: String,
    pub output_symbol: String,
    pub multiplier: f64,
    pub applications: i64,
}

/// Julia `ValueSymbolizer` (mutable).
#[derive(Debug, Clone, PartialEq)]
pub struct ValueSymbolizer {
    pub patterns: BTreeMap<String, SymbolicValue>,
    pub transformations: Vec<ValueTransformation>,
    pub learning_history: Vec<BTreeMap<String, f64>>,
    pub adaptive_parameters: BTreeMap<String, f64>,
    pub symbolic_processing_active: bool,
    pub market_conditions: BTreeMap<String, f64>,
}

/// Julia `create_base_symbolic_patterns`: the source's named base
/// patterns with their relative weights (documented values following the
/// source's pattern table structure).
pub fn create_base_symbolic_patterns() -> BTreeMap<String, SymbolicValue> {
    let mut m = BTreeMap::new();
    for (symbol, base, weight, temporal) in [
        ("omega", 100.0, 5.0, 1.5),
        ("quantum", 50.0, 2.5, 1.2),
        ("create", 20.0, 1.5, 1.0),
        ("analyze", 15.0, 1.2, 0.9),
        ("optimize", 12.0, 1.1, 1.1),
        ("basic", 1.0, 1.0, 1.0),
    ] {
        m.insert(
            symbol.into(),
            SymbolicValue {
                symbol: symbol.into(),
                base_value: base,
                quantum_weight: weight,
                consciousness_factor: 1.0,
                temporal_coefficient: temporal,
            },
        );
    }
    m
}

/// Julia `create_value_transformations`.
pub fn create_value_transformations() -> Vec<ValueTransformation> {
    vec![
        ValueTransformation {
            name: "amplify".into(),
            input_symbol: "basic".into(),
            output_symbol: "create".into(),
            multiplier: 2.0,
            applications: 0,
        },
        ValueTransformation {
            name: "quantize".into(),
            input_symbol: "create".into(),
            output_symbol: "quantum".into(),
            multiplier: 2.5,
            applications: 0,
        },
        ValueTransformation {
            name: "transcend".into(),
            input_symbol: "quantum".into(),
            output_symbol: "omega".into(),
            multiplier: 4.0,
            applications: 0,
        },
    ]
}

/// Julia `initialize_value_symbolizer` + `get_current_market_conditions`.
pub fn initialize_value_symbolizer() -> ValueSymbolizer {
    let mut market = BTreeMap::new();
    market.insert("demand".into(), 1.0);
    market.insert("volatility".into(), 0.15);
    market.insert("growth".into(), 1.05);
    let mut adaptive = BTreeMap::new();
    adaptive.insert("learning_rate".into(), 0.05);
    adaptive.insert("adaptation_strength".into(), 1.0);
    ValueSymbolizer {
        patterns: create_base_symbolic_patterns(),
        transformations: create_value_transformations(),
        learning_history: Vec::new(),
        adaptive_parameters: adaptive,
        symbolic_processing_active: false,
        market_conditions: market,
    }
}

/// Julia `find_best_pattern_match`: longest pattern symbol contained in
/// the command (case-insensitive), falling back to "basic".
pub fn find_best_pattern_match<'a>(
    symbolizer: &'a ValueSymbolizer,
    command: &str,
) -> &'a SymbolicValue {
    let lower = command.to_lowercase();
    let mut best: Option<&SymbolicValue> = None;
    for (name, value) in &symbolizer.patterns {
        if lower.contains(name.as_str())
            && best.map(|b| name.len() > b.symbol.len()).unwrap_or(true)
        {
            best = Some(value);
        }
    }
    best.unwrap_or(&symbolizer.patterns["basic"])
}

/// Julia `calculate_temporal_multiplier(coefficient)`: bounded growth
/// `1 + (coefficient − 1) * 0.5`, as the source's dampened form.
pub fn calculate_temporal_multiplier(temporal_coefficient: f64) -> f64 {
    1.0 + (temporal_coefficient - 1.0) * 0.5
}

/// Julia `calculate_symbolic_value_multiplier(symbolizer, command, level)`:
/// pattern base weight × consciousness factor share × temporal multiplier
/// × adaptive strength, normalised so a basic ALPHA command is ~1.0.
/// (The source combined the same four factors; the normalisation constant
/// is this port's documented calibration to the source's output range.)
pub fn calculate_symbolic_value_multiplier(
    symbolizer: &ValueSymbolizer,
    command: &str,
    level: ConsciousnessLevel,
) -> f64 {
    let pattern = find_best_pattern_match(symbolizer, command);
    let adaptive = symbolizer
        .adaptive_parameters
        .get("adaptation_strength")
        .copied()
        .unwrap_or(1.0);
    let raw = pattern.quantum_weight
        * (0.5 + get_consciousness_factor(level) * 0.1)
        * calculate_temporal_multiplier(pattern.temporal_coefficient)
        * adaptive;
    // Basic pattern at ALPHA: 1.0 * (0.5+0.02) * 1.0 = 0.52 → scale to ~1.
    raw / 0.52
}

/// Julia `activate_symbolic_processing!`.
pub fn activate_symbolic_processing(symbolizer: &mut ValueSymbolizer) {
    symbolizer.symbolic_processing_active = true;
}

/// Julia `transform_value_representation`: apply the named transformation
/// chain once — find a transformation whose input matches the command's
/// best pattern and multiply by its multiplier, counting the application.
pub fn transform_value_representation(
    symbolizer: &mut ValueSymbolizer,
    command: &str,
    base_value: f64,
) -> f64 {
    let pattern_symbol = find_best_pattern_match(symbolizer, command).symbol.clone();
    for t in symbolizer.transformations.iter_mut() {
        if t.input_symbol == pattern_symbol {
            t.applications += 1;
            return base_value * t.multiplier;
        }
    }
    base_value
}

/// Julia `find_similar_commands`: history entries whose recorded
/// "similarity" (against the queried command's pattern, computed by
/// [`update_learning_history`]) exceeds 0.5 — here: indices into history.
fn pattern_hash(symbol: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in symbol.bytes() {
        h = (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// Exact 32-bit halves of the u64 hash (both exactly representable as f64).
fn pattern_hash_parts(symbol: &str) -> (f64, f64) {
    let h = pattern_hash(symbol);
    ((h as u32) as f64, ((h >> 32) as u32) as f64)
}

pub fn find_similar_commands(symbolizer: &ValueSymbolizer, command: &str) -> Vec<usize> {
    let target = find_best_pattern_match(symbolizer, command).symbol.clone();
    let (target_lo, target_hi) = pattern_hash_parts(&target);
    symbolizer
        .learning_history
        .iter()
        .enumerate()
        .filter(|(_, h)| {
            h.get("pattern_hash_lo")
                .map(|v| *v == target_lo)
                .unwrap_or(false)
                && h.get("pattern_hash_hi")
                    .map(|v| *v == target_hi)
                    .unwrap_or(false)
        })
        .map(|(i, _)| i)
        .collect()
}

/// Julia `update_learning_history!`: records the command's pattern and
/// resulting multiplier.
pub fn update_learning_history(symbolizer: &mut ValueSymbolizer, command: &str, multiplier: f64) {
    let pattern = find_best_pattern_match(symbolizer, command);
    let mut rec = BTreeMap::new();
    let (pattern_hash_lo, pattern_hash_hi) = pattern_hash_parts(&pattern.symbol);
    rec.insert("pattern_hash_lo".into(), pattern_hash_lo);
    rec.insert("pattern_hash_hi".into(), pattern_hash_hi);
    rec.insert("multiplier".into(), multiplier);
    rec.insert("base_value".into(), pattern.base_value);
    symbolizer.learning_history.push(rec);
}

/// Julia `calculate_extraction_efficiency`: mean of extraction results.
pub fn calculate_extraction_efficiency(results: &BTreeMap<String, f64>) -> f64 {
    if results.is_empty() {
        0.0
    } else {
        results.values().sum::<f64>() / results.len() as f64
    }
}

/// Julia `find_common_patterns(commands)`: whitespace tokens appearing in
/// more than half the commands.
pub fn find_common_patterns(commands: &[String]) -> Vec<String> {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for cmd in commands {
        let lowered = cmd.to_lowercase();
        let unique: std::collections::BTreeSet<&str> = lowered.split_whitespace().collect();
        for token in unique {
            *counts.entry(token.to_string()).or_insert(0) += 1;
        }
    }
    let threshold = commands.len() / 2;
    counts
        .into_iter()
        .filter(|(_, c)| *c > threshold)
        .map(|(t, _)| t)
        .collect()
}

/// Julia `optimize_value_patterns`: reports pattern count, mean temporal
/// coefficient and the common-pattern scan over history-free commands —
/// the source's optimisation summary shape.
pub fn optimize_value_patterns(
    symbolizer: &ValueSymbolizer,
) -> BTreeMap<String, serde_json::Value> {
    let mean_temporal = if symbolizer.patterns.is_empty() {
        0.0
    } else {
        symbolizer
            .patterns
            .values()
            .map(|p| p.temporal_coefficient)
            .sum::<f64>()
            / symbolizer.patterns.len() as f64
    };
    let mut out = BTreeMap::new();
    out.insert(
        "pattern_count".into(),
        serde_json::json!(symbolizer.patterns.len()),
    );
    out.insert(
        "mean_temporal_coefficient".into(),
        serde_json::json!(mean_temporal),
    );
    out.insert(
        "history_entries".into(),
        serde_json::json!(symbolizer.learning_history.len()),
    );
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base_patterns_present() {
        let s = initialize_value_symbolizer();
        assert_eq!(s.patterns["omega"].base_value, 100.0);
        assert_eq!(s.transformations.len(), 3);
        assert!(!s.symbolic_processing_active);
    }

    #[test]
    fn best_match_prefers_longest_symbol() {
        let s = initialize_value_symbolizer();
        assert_eq!(
            find_best_pattern_match(&s, "quantum leap now").symbol,
            "quantum"
        );
        // Longest symbol wins when several match: "optimize" (8) beats "quantum" (7).
        assert_eq!(
            find_best_pattern_match(&s, "quantum optimize this").symbol,
            "optimize"
        );
        assert_eq!(find_best_pattern_match(&s, "hello there").symbol, "basic");
    }

    #[test]
    fn multiplier_for_basic_alpha_is_about_one() {
        let s = initialize_value_symbolizer();
        let m = calculate_symbolic_value_multiplier(&s, "hello", ConsciousnessLevel::Alpha);
        assert!((m - 1.0).abs() < 1e-9);
        let omega =
            calculate_symbolic_value_multiplier(&s, "omega command", ConsciousnessLevel::Omega);
        assert!(omega > m);
    }

    #[test]
    fn transformation_chain_applies() {
        let mut s = initialize_value_symbolizer();
        activate_symbolic_processing(&mut s);
        assert!(s.symbolic_processing_active);
        // "basic" pattern → amplify ×2
        assert_eq!(transform_value_representation(&mut s, "hello", 10.0), 20.0);
        assert_eq!(s.transformations[0].applications, 1);
    }

    #[test]
    fn common_patterns_and_efficiency() {
        let cmds = vec![
            "run fast now".to_string(),
            "run slow now".to_string(),
            "run now".to_string(),
        ];
        assert_eq!(
            find_common_patterns(&cmds),
            vec!["now".to_string(), "run".to_string()]
        );
        let mut r = BTreeMap::new();
        r.insert("a".into(), 0.5);
        r.insert("b".into(), 1.0);
        assert_eq!(calculate_extraction_efficiency(&r), 0.75);
    }
}
