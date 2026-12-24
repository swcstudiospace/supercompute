//! Port of `010_template-patterns/scoring_functions.jl`.
//!
//! Documented substitution: the source embeds text with a Python
//! sentence-transformer (`all-MiniLM-L6-v2` via PythonCall), initialised at
//! module load. No embedding model is in scope for this crate, so text
//! embedding sits behind the [`Embedder`] trait and the default
//! [`HashEmbedder`] is a deterministic token-hashing embedder. Everything
//! downstream of the embeddings — cosine similarity, the field-resonance
//! blend (0.7·cosine + 0.3·0.5), the weighted comprehensive score, and the
//! source's placeholder sub-scores (coherence 0.8, accuracy 0.85,
//! efficiency 0.75, emergence 0.7, which are constants in the source
//! itself) — is the source's logic unchanged. Supplying a real model
//! embedder through the trait upgrades relevance scoring without touching
//! the scoring maths.
//!
//! The scoring context's `gpu_enabled` flag is `false`: the source sets it
//! from `CUDA.functional()`, and this port has no CUDA path.

use std::collections::HashMap;

use crate::num::norm;
use crate::rng::Rng;

/// Text embedder (Julia: the module-level sentence-transformer `EMBEDDER`).
pub trait Embedder {
    /// Embed one text into a fixed-dimension vector.
    fn embed(&self, text: &str) -> Vec<f64>;
}

/// Deterministic token-hashing embedder: each lowercase token adds ±1 to a
/// bucket chosen by a stable hash of the token; the result is L2-normalised.
/// NOT a semantic model — see the module docs.
#[derive(Debug, Clone, Copy)]
pub struct HashEmbedder {
    pub dim: usize,
}

impl Default for HashEmbedder {
    fn default() -> Self {
        HashEmbedder { dim: 384 }
    }
}

impl Embedder for HashEmbedder {
    fn embed(&self, text: &str) -> Vec<f64> {
        let mut v = vec![0.0; self.dim];
        for token in text.to_lowercase().split_whitespace() {
            // FNV-1a over the token bytes.
            let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
            for b in token.bytes() {
                hash ^= b as u64;
                hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
            }
            let bucket = (hash % self.dim as u64) as usize;
            let sign = if hash & (1 << 63) == 0 { 1.0 } else { -1.0 };
            v[bucket] += sign;
        }
        let n = norm(&v);
        if n > 0.0 {
            for x in &mut v {
                *x /= n;
            }
        }
        v
    }
}

/// Maintains scoring state with quantum field dynamics
/// (Julia `QuantumScoringContext`).
#[derive(Debug, Clone)]
pub struct QuantumScoringContext {
    pub field_tensor: Vec<Vec<Vec<f64>>>,
    pub coherence_matrix: Vec<Vec<f64>>,
    pub resonance_patterns: Vec<Vec<f64>>,
    pub blockchain_hashes: Vec<String>,
    pub gpu_enabled: bool,
}

impl QuantumScoringContext {
    /// Julia `QuantumScoringContext(dimensions=(10, 10, 10))`.
    pub fn new(dimensions: (usize, usize, usize)) -> Self {
        Self::with_seed(dimensions, 0x5C0E)
    }

    pub fn with_seed(dimensions: (usize, usize, usize), seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let (d1, d2, d3) = dimensions;
        let field_tensor: Vec<Vec<Vec<f64>>> = (0..d1)
            .map(|_| {
                (0..d2)
                    .map(|_| (0..d3).map(|_| rng.next_gaussian()).collect())
                    .collect()
            })
            .collect();
        let coherence_matrix: Vec<Vec<f64>> = (0..d1)
            .map(|i| (0..d2).map(|j| if i == j { 1.0 } else { 0.0 }).collect())
            .collect();
        let resonance_patterns: Vec<Vec<f64>> = (0..5)
            .map(|_| (0..d1).map(|_| rng.next_gaussian()).collect())
            .collect();
        QuantumScoringContext {
            field_tensor,
            coherence_matrix,
            resonance_patterns,
            blockchain_hashes: Vec::new(),
            gpu_enabled: false, // no CUDA path in this port (source: CUDA.functional())
        }
    }
}

impl Default for QuantumScoringContext {
    fn default() -> Self {
        Self::new((10, 10, 10))
    }
}

/// Cosine similarity (the source's relevance core).
pub fn cosine_similarity(a: &[f64], b: &[f64]) -> f64 {
    let dot: f64 = a.iter().zip(b).map(|(x, y)| x * y).sum();
    let denom = norm(a) * norm(b);
    if denom == 0.0 {
        0.0
    } else {
        dot / denom
    }
}

/// Quantum relevance score (Julia `score_relevance`):
/// 0.7 · cosine similarity + 0.3 · field resonance, with the source's
/// simplified field resonance of 0.5.
pub fn score_relevance<E: Embedder>(
    response: &str,
    query: &str,
    embedder: &E,
    _context: &QuantumScoringContext,
) -> f64 {
    let q_vec = embedder.embed(query);
    let r_vec = embedder.embed(response);
    let cosine_sim = cosine_similarity(&q_vec, &r_vec);
    let field_resonance = 0.5; // Simplified, as in the source.
    0.7 * cosine_sim + 0.3 * field_resonance
}

/// The dict returned by Julia's `comprehensive_score`, typed.
#[derive(Debug, Clone, PartialEq)]
pub struct ScoringReport {
    pub scores: HashMap<String, f64>,
    pub weights: HashMap<String, f64>,
    pub final_score: f64,
}

/// Complete quantum scoring with all metrics (Julia `comprehensive_score`).
/// Sub-scores other than relevance are the source's own placeholder
/// constants, preserved as-is.
pub fn comprehensive_score<E: Embedder>(
    response: &str,
    query: &str,
    embedder: &E,
) -> ScoringReport {
    let context = QuantumScoringContext::default();
    let mut scores = HashMap::new();
    scores.insert(
        "relevance".to_string(),
        score_relevance(response, query, embedder, &context),
    );
    scores.insert("coherence".to_string(), 0.8); // Placeholder in the source.
    scores.insert("accuracy".to_string(), 0.85); // Placeholder in the source.
    scores.insert("efficiency".to_string(), 0.75); // Placeholder in the source.
    scores.insert("emergence".to_string(), 0.7); // Placeholder in the source.

    let weights = HashMap::from([
        ("relevance".to_string(), 0.25),
        ("coherence".to_string(), 0.20),
        ("accuracy".to_string(), 0.25),
        ("efficiency".to_string(), 0.15),
        ("emergence".to_string(), 0.15),
    ]);
    let final_score: f64 = weights.iter().map(|(k, w)| scores[k] * w).sum();
    ScoringReport {
        scores,
        weights,
        final_score,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identical_texts_score_highest() {
        let embedder = HashEmbedder::default();
        let ctx = QuantumScoringContext::new((4, 4, 4));
        let same = score_relevance(
            "quantum field resonance",
            "quantum field resonance",
            &embedder,
            &ctx,
        );
        let different = score_relevance(
            "banana bread recipe",
            "quantum field resonance",
            &embedder,
            &ctx,
        );
        assert!(same > different);
        // cosine 1.0 for identical → 0.7 + 0.15 = 0.85
        assert!((same - 0.85).abs() < 1e-9);
    }

    #[test]
    fn comprehensive_weights_sum_and_blend() {
        let embedder = HashEmbedder::default();
        let report = comprehensive_score("quantum field", "quantum field", &embedder);
        let weight_sum: f64 = report.weights.values().sum();
        assert!((weight_sum - 1.0).abs() < 1e-12);
        // relevance 0.85*0.25 + 0.8*0.2 + 0.85*0.25 + 0.75*0.15 + 0.7*0.15
        let expected = 0.85 * 0.25 + 0.8 * 0.20 + 0.85 * 0.25 + 0.75 * 0.15 + 0.7 * 0.15;
        assert!((report.final_score - expected).abs() < 1e-9);
    }
}
