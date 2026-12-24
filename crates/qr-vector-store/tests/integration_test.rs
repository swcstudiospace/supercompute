//! Converted from `060_applications/60_warp-speed/vector-store/test/integration_test.jl`.
//!
//! Adaptation notes: the Julia integration suite tests a Julia ↔ Python ↔
//! FAISS ↔ Spring AI pipeline and *skips* (`@test_skip`) every component
//! whose files or bridges are absent — in this repository checkout the data
//! files, FAISS indices and Python bridge are all absent, so most of the
//! Julia suite skips by design. The converted suite keeps the same shape:
//! file-dependent checks run only when the files are present (via the same
//! env-var path resolution the source uses), the FAISS-bridge test is
//! replaced by the in-memory index contract, and the pipeline / ETD /
//! consciousness / resilience checks run against a populated manager built
//! with `VectorStoreManager::with_documents` plus a real
//! `initialize_store` round-trip through temporary data files (the data
//! JSON format is the source's; the index file is a placeholder whose
//! presence `initialize_store` validates — the FAISS binary format itself
//! is not parsed by this port, as documented in the crate docs).

use std::path::PathBuf;

use qr_vector_store::{
    calculate_consciousness_relevance, ConsciousnessLevel, Document, VectorStoreManager,
};
use serde_json::Map;

fn doc(name: &str, path: &str, content: &str) -> Document {
    Document::new(name, path, content, Map::new())
}

fn populated_manager() -> VectorStoreManager {
    VectorStoreManager::with_documents(
        PathBuf::from("/tmp/qr-vector-store-integration"),
        Some(vec![doc(
            "quantum_template",
            "/templates/quantum",
            "quantum consciousness field theory template with coherence and superposition",
        )]),
        Some(vec![doc(
            "field_foundations",
            "/foundations/quantum",
            "quantum consciousness omega transcendent field theory foundations",
        )]),
    )
}

// ---- Data File Integrity (runs when files exist; mirrors @test_skip) ----

#[test]
fn data_file_integrity_when_present() {
    let root = std::env::var("WARP_VECTOR_DATA_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("/nonexistent-qr-vector-store-data"));
    for (label, rel) in [
        ("template", "templates/template_data.json"),
        ("foundations", "foundations/foundations_data.json"),
    ] {
        let path = root.join(rel);
        if path.is_file() {
            let text = std::fs::read_to_string(&path).expect("readable data file");
            let data: Vec<serde_json::Value> =
                serde_json::from_str(&text).expect("data file is a JSON array");
            assert!(!data.is_empty(), "{label} data has entries");
            assert!(data[0].get("name").is_some());
            assert!(data[0].get("content").is_some());
        }
        // Absent → the Julia suite skips; here the check is vacuous.
    }
    for rel in [
        "indices/template_index.faiss",
        "indices/foundations_index.faiss",
    ] {
        let path = root.join(rel);
        if path.is_file() {
            let bytes = std::fs::read(&path).unwrap();
            assert!(bytes.len() >= 8, "FAISS index header readable");
        }
    }
}

// ---- Initialization from files (the real initialize_store path) ----

#[test]
fn initialize_store_from_temp_files() {
    let base = std::env::temp_dir().join(format!("qr-vector-store-init-{}", std::process::id()));
    let data_root = base.join("data");
    std::fs::create_dir_all(data_root.join("templates")).unwrap();
    std::fs::create_dir_all(data_root.join("foundations")).unwrap();
    std::fs::create_dir_all(data_root.join("indices")).unwrap();
    std::fs::write(
        data_root.join("templates/template_data.json"),
        r#"[{"name": "t1", "path": "/templates/quantum", "content": "quantum consciousness template", "metadata": {}}]"#,
    )
    .unwrap();
    std::fs::write(
        data_root.join("foundations/foundations_data.json"),
        r#"[{"name": "f1", "path": "/foundations/quantum", "content": "quantum field foundations", "metadata": {}}]"#,
    )
    .unwrap();
    // Placeholder index files: initialize_store validates presence (the
    // FAISS binary is not parsed by this port — see crate docs).
    std::fs::write(
        data_root.join("indices/template_index.faiss"),
        b"IxFI-placeholder",
    )
    .unwrap();
    std::fs::write(
        data_root.join("indices/foundations_index.faiss"),
        b"IxFI-placeholder",
    )
    .unwrap();

    let mut m = VectorStoreManager::new(data_root);
    assert!(m.initialize_store("both").unwrap());
    let stats = m.get_store_stats("both");
    assert_eq!(stats["templates"].document_count, 1);
    assert_eq!(stats["foundations"].document_count, 1);

    // Search works against the file-loaded stores.
    let results = m.search_semantic(
        "quantum consciousness",
        "both",
        5,
        ConsciousnessLevel::Omega,
        0.1,
    );
    assert!(!results.is_empty());

    std::fs::remove_dir_all(&base).ok();
}

#[test]
fn initialize_store_missing_files_is_error() {
    let mut m = VectorStoreManager::new(PathBuf::from("/nonexistent-qr-vector-store-data"));
    // The Julia source catches this and returns false; the port surfaces it
    // as an error naming the missing file (see crate docs).
    let err = m.initialize_store("templates").unwrap_err();
    assert!(err.to_string().contains("Template data file not found"));
}

// ---- End-to-End Search Pipeline ----

#[test]
fn end_to_end_pipeline_across_consciousness_levels() {
    let mut m = populated_manager();
    let queries = [
        "quantum consciousness field theory",
        "template pattern matching",
        "foundation algorithms",
        "vector search optimization",
        "neural field dynamics",
    ];
    let levels = [
        ConsciousnessLevel::Alpha,
        ConsciousnessLevel::Beta,
        ConsciousnessLevel::Gamma,
        ConsciousnessLevel::Delta,
        ConsciousnessLevel::Omega,
    ];
    let mut total = 0;
    let mut successful = 0;
    for query in queries {
        for level in levels {
            total += 1;
            let results = m.search_semantic(query, "both", 5, level, 0.1);
            if results.len() <= 5 {
                successful += 1;
            }
        }
    }
    assert!(
        successful as f64 / total as f64 >= 0.8,
        "Julia bound: at least 80% of pipeline searches succeed"
    );
}

// ---- ETD Generation and Tracking ----

#[test]
fn etd_generation_and_tracking() {
    let mut m = populated_manager();
    for query in [
        "ETD generation test",
        "consciousness tracking",
        "quantum field measurement",
    ] {
        m.search_semantic(query, "both", 5, ConsciousnessLevel::Omega, 0.1);
    }
    let stats = m.get_store_stats("both");
    assert!(stats["templates"].search_count >= 3);
}

// ---- Consciousness-Aware Filtering ----

#[test]
fn consciousness_aware_filtering() {
    let mut m = populated_manager();
    let query = "quantum consciousness omega transcendent field theory";
    let omega = m.search_semantic(query, "both", 10, ConsciousnessLevel::Omega, 0.1);
    let alpha = m.search_semantic(query, "both", 10, ConsciousnessLevel::Alpha, 0.1);
    assert!(omega.len() <= 10 && alpha.len() <= 10);

    let d = doc(
        "quantum_test",
        "/test/quantum",
        "quantum consciousness omega field transcendent",
    );
    let omega_rel = calculate_consciousness_relevance(&d, ConsciousnessLevel::Omega, query);
    let alpha_rel = calculate_consciousness_relevance(&d, ConsciousnessLevel::Alpha, query);
    assert!(omega_rel >= alpha_rel);
}

// ---- System Resilience ----

#[test]
fn system_resilience_edge_cases() {
    let mut m = populated_manager();
    let edge_cases = [
        "",
        "a",
        &"a".repeat(10_000),
        "🌌🔍💫✨",
        "SELECT * FROM users; DROP TABLE users;",
        "import os; os.system('rm -rf /')",
    ];
    let mut passes = 0;
    for input in edge_cases {
        // Must return a vector (possibly empty), never panic.
        let results = m.search_semantic(input, "both", 5, ConsciousnessLevel::Omega, 0.1);
        if results.len() <= 5 {
            passes += 1;
        }
    }
    assert!(
        passes as f64 / edge_cases.len() as f64 >= 0.8,
        "Julia bound: at least 80% of edge cases handled"
    );
}

// ---- Performance Benchmarks (bounds only, as in the source) ----

#[test]
fn search_performance_benchmarks() {
    let mut m = populated_manager();
    let scenarios = [
        ("quantum", 5),
        ("quantum consciousness field theory", 10),
        (
            "quantum consciousness field theory neural dynamics superposition coherence",
            20,
        ),
    ];
    for (query, k) in scenarios {
        // Warm-up, as in the source.
        m.search_semantic(query, "both", k, ConsciousnessLevel::Omega, 0.1);
        let start = std::time::Instant::now();
        for _ in 0..5 {
            m.search_semantic(query, "both", k, ConsciousnessLevel::Omega, 0.1);
        }
        let avg_ms = start.elapsed().as_millis() as f64 / 5.0;
        assert!(avg_ms < 5000.0, "Julia bound: average search under 5s");
    }
}
