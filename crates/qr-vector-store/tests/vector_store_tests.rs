//! Converted from `060_applications/60_warp-speed/vector-store/test/vector_store_tests.jl`.
//!
//! Adaptation notes: the Julia suite initialises from on-disk data files
//! and FAISS indices that are not part of this repository checkout, and its
//! assertions are written to tolerate empty stores. The converted suite
//! stands up populated in-memory stores via
//! `VectorStoreManager::with_documents` (the same documents the Julia data
//! files model) so the behavioural assertions — result bounds, ETD
//! ordering, relevance ordering, add/search round-trips, error handling —
//! run deterministically. Initialisation-from-files behaviour is covered in
//! `integration_test.rs`, including the missing-file cases the Julia suite
//! skips over.

use std::path::PathBuf;

use qr_vector_store::{
    calculate_consciousness_relevance, calculate_search_etd, ConsciousnessLevel, Document,
    StoreError, VectorStoreManager,
};
use serde_json::{Map, Value};

fn doc(name: &str, path: &str, content: &str) -> Document {
    Document::new(name, path, content, Map::new())
}

fn populated_manager() -> VectorStoreManager {
    VectorStoreManager::with_documents(
        PathBuf::from("/tmp/qr-vector-store-tests"),
        Some(vec![
            doc(
                "quantum_consciousness_template",
                "/templates/quantum",
                "quantum consciousness field coherence superposition omega transcendent template pattern",
            ),
            doc(
                "garden_template",
                "/templates/garden",
                "a template about gardening tools and seasonal planting",
            ),
        ]),
        Some(vec![
            doc(
                "quantum_field_foundations",
                "/foundations/quantum/field",
                "quantum field theory foundations and consciousness coherence",
            ),
            doc(
                "cooking_foundations",
                "/foundations/cooking",
                "foundations of cooking: heat, salt, timing",
            ),
        ]),
    )
}

// ---- Initialization Tests (Julia @testset) ----

#[test]
fn initialization_invalid_store_type() {
    let mut m = VectorStoreManager::new(PathBuf::from("/tmp/qr-vector-store-tests"));
    // Julia: @test_throws BoundsError initialize_store("invalid")
    assert!(matches!(
        m.initialize_store("invalid"),
        Err(StoreError::InvalidStoreType(_))
    ));
}

// ---- Search Functionality Tests ----

#[test]
fn basic_search_bounds() {
    let mut m = populated_manager();
    let results = m.search_semantic(
        "quantum consciousness test",
        "both",
        5,
        ConsciousnessLevel::Omega,
        0.1,
    );
    assert!(results.len() <= 5);
}

#[test]
fn store_specific_search_bounds() {
    let mut m = populated_manager();
    let templates = m.search_semantic(
        "template pattern",
        "templates",
        3,
        ConsciousnessLevel::Gamma,
        0.2,
    );
    assert!(templates.len() <= 3);
    let foundations = m.search_semantic(
        "quantum field theory",
        "foundations",
        3,
        ConsciousnessLevel::Delta,
        0.2,
    );
    assert!(foundations.len() <= 3);
}

#[test]
fn consciousness_levels_both_searchable() {
    let mut m = populated_manager();
    let omega = m.search_semantic(
        "consciousness test",
        "both",
        5,
        ConsciousnessLevel::Omega,
        0.1,
    );
    let alpha = m.search_semantic(
        "consciousness test",
        "both",
        5,
        ConsciousnessLevel::Alpha,
        0.1,
    );
    // The Julia assertions are exactly these: both calls return result
    // vectors (the source comments that OMEGA "should generally produce
    // more relevant results (though this depends on the actual data)").
    // With the source's own hash-placeholder embeddings, an empty result
    // is a legitimate outcome for this query, so non-emptiness is not
    // asserted — the bounded-vector contract is.
    assert!(omega.len() <= 5);
    assert!(alpha.len() <= 5);
}

// ---- Document Addition Tests ----

#[test]
fn document_addition_and_invalid_store() {
    let mut m = populated_manager();
    let mut metadata = Map::new();
    metadata.insert("test".to_string(), Value::Bool(true));
    metadata.insert("consciousness".to_string(), Value::String("gamma".into()));
    assert!(m
        .add_document(
            "templates",
            "test_document",
            "/test/path",
            "This is a test document for quantum consciousness testing",
            metadata,
        )
        .unwrap());
    // Julia: @test_throws KeyError add_document("invalid_store", ...)
    assert!(matches!(
        m.add_document("invalid_store", "test", "/path", "content", Map::new()),
        Err(StoreError::UnknownStore(_))
    ));
}

// ---- Statistics Tests ----

#[test]
fn statistics_shape() {
    let m = populated_manager();
    let stats = m.get_store_stats("both");
    assert!(stats.contains_key("templates") || stats.contains_key("foundations"));
    let templates = &stats["templates"];
    assert_eq!(templates.document_count, 2);
    assert_eq!(stats["foundations"].document_count, 2);
}

// ---- ETD Calculation Tests ----

#[test]
fn etd_by_consciousness_level() {
    let alpha = calculate_search_etd(ConsciousnessLevel::Alpha, 1000, 0.8);
    let omega = calculate_search_etd(ConsciousnessLevel::Omega, 1000, 0.8);
    assert!(alpha > 0.0);
    assert!(omega > 0.0);
    assert!(omega > alpha, "OMEGA should generate more ETD");
}

// ---- Consciousness Relevance Tests ----

#[test]
fn consciousness_relevance_ordering() {
    let d = doc(
        "quantum_consciousness_test",
        "/quantum/test",
        "quantum consciousness field theory omega transcendent",
    );
    let omega = calculate_consciousness_relevance(
        &d,
        ConsciousnessLevel::Omega,
        "quantum consciousness test",
    );
    let alpha = calculate_consciousness_relevance(
        &d,
        ConsciousnessLevel::Alpha,
        "quantum consciousness test",
    );
    assert!(omega >= alpha);
    assert!(omega <= 1.0);
    assert!(alpha >= 0.0);
}

// ---- Error Handling Tests ----

#[test]
fn error_handling_edge_cases_do_not_panic() {
    let mut m = populated_manager();
    // Empty query
    let _ = m.search_semantic("", "both", 5, ConsciousnessLevel::Omega, 0.1);
    // Very long query
    let long_query = "a".repeat(10_000);
    let _ = m.search_semantic(&long_query, "both", 5, ConsciousnessLevel::Omega, 0.1);
    // Negative parameters (Julia passes -1 / -0.5 directly)
    let results = m.search_semantic("test", "both", -1, ConsciousnessLevel::Omega, -0.5);
    assert!(results.is_empty());
}

// ---- Quantum Coherence Tests ----

#[test]
fn coherence_maintained_across_searches() {
    let mut m = populated_manager();
    for i in 0..10 {
        m.search_semantic(
            &format!("coherence test {i}"),
            "templates",
            3,
            ConsciousnessLevel::Omega,
            0.1,
        );
    }
    let store = m.template_store.as_ref().unwrap();
    assert!(store.coherence >= 0.8 && store.coherence <= 1.0);
}

// ---- Integration: End-to-End Search Flow ----

#[test]
fn end_to_end_search_flow() {
    let mut m = populated_manager();
    m.add_document(
        "templates",
        "integration_test_doc",
        "/integration/test",
        "This document tests the complete integration flow for quantum consciousness search",
        Map::new(),
    )
    .unwrap();
    let results = m.search_semantic(
        "integration quantum",
        "templates",
        5,
        ConsciousnessLevel::Omega,
        0.1,
    );
    assert!(!results.is_empty());
    let first = &results[0];
    // Julia checks the result's fields exist (id, name, content, score).
    assert!(!first.id.is_empty());
    assert!(!first.name.is_empty());
    assert!(!first.content.is_empty());
    assert!(first.score >= 0.0);
}

// ---- Performance / Memory / Stress (scaled-down conversions) ----

#[test]
fn performance_ten_searches_fast() {
    let mut m = populated_manager();
    let start = std::time::Instant::now();
    for i in 0..10 {
        m.search_semantic(
            &format!("performance test {i}"),
            "both",
            5,
            ConsciousnessLevel::Omega,
            0.1,
        );
    }
    assert!(
        start.elapsed().as_secs() < 30,
        "Julia bound: 10 searches < 30s"
    );
}

#[test]
fn high_volume_search_success_rate() {
    let mut m = populated_manager();
    let mut successes = 0;
    for i in 0..100 {
        let results = m.search_semantic(
            &format!("quantum test {i}"),
            "both",
            5,
            ConsciousnessLevel::Omega,
            0.1,
        );
        if results.len() <= 5 {
            successes += 1;
        }
    }
    assert!(successes >= 80, "Julia bound: at least 80% success");
}
