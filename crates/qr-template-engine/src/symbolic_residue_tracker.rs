//! Port of `010_template-patterns/symbolic_residue_tracker.jl`.
//!
//! Documented stub: the source simplifies expressions with Symbolics.jl
//! (backed by sympy via PythonCall). No symbolic-algebra engine is in scope
//! for this crate, so [`SymbolicResidueTracker::track_residue`] carries the
//! expression through unsimplified — `simplified` in the result is the input
//! expression verbatim, and pattern extraction runs on it. Pattern
//! classification, frequency tracking, the capacity-bounded residue buffer
//! (Julia `CircularBuffer`) and anomaly detection are the source's logic,
//! fully implemented.

use std::collections::{HashMap, VecDeque};

/// One stored residue (Julia: the `(expression, pattern, context)` tuple).
#[derive(Debug, Clone, PartialEq)]
pub struct ResidueRecord {
    pub expression: String,
    pub pattern: String,
    pub context: HashMap<String, String>,
}

/// The dict returned by Julia's `track_residue`, typed.
#[derive(Debug, Clone, PartialEq)]
pub struct ResidueAnalysis {
    /// The (un)simplified expression — see the module docs.
    pub simplified: String,
    pub pattern: String,
    pub frequency: usize,
    pub anomaly: bool,
}

/// Julia `SymbolicResidueTracker`.
#[derive(Debug, Clone)]
pub struct SymbolicResidueTracker {
    pub residues: VecDeque<ResidueRecord>,
    pub patterns: HashMap<String, usize>,
    pub trace_depth: usize,
    pub blockchain_hash: String,
    capacity: usize,
}

impl SymbolicResidueTracker {
    /// Julia `SymbolicResidueTracker(capacity=100)`.
    pub fn new(capacity: usize) -> Self {
        SymbolicResidueTracker {
            residues: VecDeque::with_capacity(capacity),
            patterns: HashMap::new(),
            trace_depth: 10,
            blockchain_hash: crate::sha256::sha256_hex("symbolic-residue-tracker"),
            capacity: capacity.max(1),
        }
    }

    /// Track a symbolic residue (Julia `track_residue`). The `expression`
    /// is the source text of the expression; simplification is the
    /// documented stub described in the module docs.
    pub fn track_residue(
        &mut self,
        expression: &str,
        context: HashMap<String, String>,
    ) -> ResidueAnalysis {
        let simplified = expression.to_string(); // stub: no symbolic simplification
        let pattern = extract_pattern(&simplified).to_string();

        let frequency = {
            let entry = self.patterns.entry(pattern.clone()).or_insert(0);
            *entry += 1;
            *entry
        };

        if self.residues.len() == self.capacity {
            self.residues.pop_front(); // CircularBuffer overwrite-oldest
        }
        self.residues.push_back(ResidueRecord {
            expression: simplified.clone(),
            pattern: pattern.clone(),
            context,
        });

        ResidueAnalysis {
            anomaly: self.is_anomalous_pattern(&pattern),
            simplified,
            pattern,
            frequency,
        }
    }

    /// Julia `is_anomalous_pattern`: a pattern is anomalous when its count
    /// exceeds twice the mean count across patterns.
    pub fn is_anomalous_pattern(&self, pattern: &str) -> bool {
        let total: usize = self.patterns.values().sum();
        let pattern_freq = *self.patterns.get(pattern).unwrap_or(&0);
        let expected = total as f64 / self.patterns.len().max(1) as f64;
        pattern_freq as f64 > 2.0 * expected
    }
}

/// Extract the structural pattern from an expression
/// (Julia `extract_pattern`), checked in the source's order.
pub fn extract_pattern(expr: &str) -> &'static str {
    if expr.contains('^') {
        "polynomial"
    } else if expr.contains("sin") || expr.contains("cos") {
        "trigonometric"
    } else if expr.contains("exp") {
        "exponential"
    } else if expr.contains("log") {
        "logarithmic"
    } else {
        "algebraic"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pattern_classification_order() {
        assert_eq!(extract_pattern("x^2 + 3x"), "polynomial");
        assert_eq!(extract_pattern("sin(x) + 1"), "trigonometric");
        assert_eq!(extract_pattern("exp(x)"), "exponential");
        assert_eq!(extract_pattern("log(x)"), "logarithmic");
        assert_eq!(extract_pattern("x + y"), "algebraic");
    }

    #[test]
    fn tracking_counts_and_buffer_capacity() {
        let mut tracker = SymbolicResidueTracker::new(2);
        let a = tracker.track_residue("x^2", HashMap::new());
        assert_eq!(a.frequency, 1);
        assert!(!a.anomaly);
        tracker.track_residue("x + 1", HashMap::new());
        tracker.track_residue("y + 2", HashMap::new());
        assert_eq!(tracker.residues.len(), 2); // capacity bound
        assert_eq!(tracker.patterns["algebraic"], 2);
    }
}
