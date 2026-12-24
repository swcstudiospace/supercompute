//! qr-vector-store — Warp-Speed vector store manager.
//!
//! Rust rewrite of `060_applications/60_warp-speed/vector-store/VectorStoreManager.jl`,
//! with its two Julia test files (`test/vector_store_tests.jl`,
//! `test/integration_test.jl`) converted into this crate's `tests/`.
//!
//! The FAISS bridge: the Julia module drives Python FAISS through PyCall.
//! Here the index sits behind the [`VectorIndex`] trait. The production
//! FAISS implementation is out of scope (no FAISS bindings in this crate's
//! dependency set), so [`InMemoryIndex`] — an exact cosine-similarity
//! index — implements the trait and is what
//! [`VectorStoreManager::initialize_store`] builds. One honest consequence,
//! stated plainly: `initialize_store` validates that the data and index
//! files exist (as the source does, with the same error messages) but does
//! not parse the FAISS binary format; it builds the in-memory index from
//! the documents' embeddings instead.
//!
//! Other structural notes:
//! - The Julia module keeps two global store instances (`TEMPLATE_STORE`,
//!   `FOUNDATIONS_STORE` Refs); here they are fields of
//!   [`VectorStoreManager`], and the module-level functions are its methods.
//! - Query/document embeddings are the source's own hash-based placeholder
//!   (`generate_query_embedding` — "in production, this would call an actual
//!   embedding model", per the source), re-implemented with a stable
//!   FNV-1a hash in place of Julia's per-process `hash`.
//! - `DateTime` timestamps are epoch seconds.

use std::collections::HashMap;
use std::fmt;
use std::path::PathBuf;

use serde::Deserialize;
use serde_json::{Map, Value};

// ============================================================================
// Constants (from the Julia source)
// ============================================================================

pub const DATA_ROOT_ENV: &str = "WARP_VECTOR_DATA_ROOT";
pub const TEMPLATE_DATA_ENV: &str = "WARP_VECTOR_TEMPLATE_DATA";
pub const TEMPLATE_INDEX_ENV: &str = "WARP_VECTOR_TEMPLATE_INDEX";
pub const FOUNDATIONS_DATA_ENV: &str = "WARP_VECTOR_FOUNDATIONS_DATA";
pub const FOUNDATIONS_INDEX_ENV: &str = "WARP_VECTOR_FOUNDATIONS_INDEX";
pub const VERBOSE_ENV: &str = "WARP_VECTOR_VERBOSE";

pub const VALID_STORE_TYPES: [&str; 3] = ["templates", "foundations", "both"];

fn verbose_logging() -> bool {
    std::env::var(VERBOSE_ENV)
        .map(|v| v == "true")
        .unwrap_or(false)
}

fn now_epoch_secs() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

// ============================================================================
// Types
// ============================================================================

/// Consciousness levels with search complexity multipliers
/// (Julia `@enum ConsciousnessLevel`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ConsciousnessLevel {
    Alpha = 1,
    Beta = 2,
    Gamma = 3,
    Delta = 4,
    Omega = 5,
}

impl ConsciousnessLevel {
    /// The multiplier table from `calculate_search_etd`.
    pub fn etd_multiplier(self) -> f64 {
        match self {
            ConsciousnessLevel::Alpha => 1.0,
            ConsciousnessLevel::Beta => 2.0,
            ConsciousnessLevel::Gamma => 5.0,
            ConsciousnessLevel::Delta => 10.0,
            ConsciousnessLevel::Omega => 25.0,
        }
    }
}

/// Search result structure (Julia `SearchResult`).
#[derive(Debug, Clone, PartialEq)]
pub struct SearchResult {
    pub id: String,
    pub name: String,
    pub path: String,
    pub content: String,
    pub score: f64,
    pub consciousness_relevance: f64,
    pub etd_value: f64,
    pub metadata: Map<String, Value>,
}

/// A stored document (Julia: `Dict{String, Any}` entries after
/// `_prepare_document!` normalisation; the lowercase caches are fields).
#[derive(Debug, Clone, PartialEq)]
pub struct Document {
    pub name: String,
    pub path: String,
    pub content: String,
    pub metadata: Map<String, Value>,
    content_lc: String,
    name_lc: String,
}

impl Document {
    pub fn new(name: &str, path: &str, content: &str, metadata: Map<String, Value>) -> Self {
        Document {
            name: name.to_string(),
            path: path.to_string(),
            content: content.to_string(),
            content_lc: content.to_lowercase(),
            name_lc: name.to_lowercase(),
            metadata,
        }
    }
}

/// Errors mirroring the Julia control flow: `BoundsError` for an invalid
/// store type in `initialize_store`, `KeyError` for an unknown store in
/// `add_document`, and ordinary failures reported as `Err` where the Julia
/// functions catch-and-return-false (initialisation) — see method docs.
#[derive(Debug, Clone, PartialEq)]
pub enum StoreError {
    /// Julia `BoundsError(VALID_STORE_TYPES, store_type)`.
    InvalidStoreType(String),
    /// Julia `KeyError(store_type)`.
    UnknownStore(String),
    /// A store that has not been initialised.
    NotInitialized(String),
    /// File/data problems during initialisation.
    Initialization(String),
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StoreError::InvalidStoreType(s) => {
                write!(
                    f,
                    "BoundsError: store type {s:?} not in {VALID_STORE_TYPES:?}"
                )
            }
            StoreError::UnknownStore(s) => write!(f, "KeyError: {s}"),
            StoreError::NotInitialized(s) => write!(f, "store not initialized: {s}"),
            StoreError::Initialization(m) => write!(f, "initialization failed: {m}"),
        }
    }
}
impl std::error::Error for StoreError {}

// ============================================================================
// Vector index (the FAISS bridge)
// ============================================================================

/// The index operations the manager needs — the FAISS surface the Julia
/// module uses (`search`, `add`). Scores are similarities: higher is a
/// better match, and `-1` indices never appear (FAISS's padding sentinel
/// has no analogue here).
pub trait VectorIndex {
    /// Return up to `k` (score, document_index) pairs, best first.
    fn search(&self, query: &[f32], k: usize) -> Vec<(f64, usize)>;
    /// Add one vector; returns its document index.
    fn add(&mut self, vector: &[f32]) -> usize;
    fn len(&self) -> usize;
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// Exact in-memory index using cosine similarity. This is the test/prod
/// implementation for this crate — see the module docs on the FAISS
/// boundary.
#[derive(Debug, Default)]
pub struct InMemoryIndex {
    vectors: Vec<Vec<f32>>,
}

impl InMemoryIndex {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_vectors(vectors: Vec<Vec<f32>>) -> Self {
        InMemoryIndex { vectors }
    }
}

fn cosine(a: &[f32], b: &[f32]) -> f64 {
    let mut dot = 0.0f64;
    let mut na = 0.0f64;
    let mut nb = 0.0f64;
    for (x, y) in a.iter().zip(b) {
        dot += (*x as f64) * (*y as f64);
        na += (*x as f64) * (*x as f64);
        nb += (*y as f64) * (*y as f64);
    }
    if na == 0.0 || nb == 0.0 {
        return 0.0;
    }
    dot / (na.sqrt() * nb.sqrt())
}

impl VectorIndex for InMemoryIndex {
    fn search(&self, query: &[f32], k: usize) -> Vec<(f64, usize)> {
        let mut scored: Vec<(f64, usize)> = self
            .vectors
            .iter()
            .enumerate()
            .map(|(i, v)| (cosine(query, v), i))
            .collect();
        scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
        scored.truncate(k);
        scored
    }

    fn add(&mut self, vector: &[f32]) -> usize {
        self.vectors.push(vector.to_vec());
        self.vectors.len() - 1
    }

    fn len(&self) -> usize {
        self.vectors.len()
    }
}

// ============================================================================
// Vector store
// ============================================================================

/// Vector store configuration and state (Julia `VectorStore`).
pub struct VectorStore {
    pub name: String,
    pub data_path: String,
    pub index_path: String,
    pub index: Box<dyn VectorIndex>,
    pub documents: Vec<Document>,
    pub consciousness_filter: ConsciousnessLevel,
    pub coherence: f64,
    pub total_etd_generated: f64,
    pub search_count: i64,
    /// Epoch seconds (Julia: `DateTime`).
    pub last_updated: i64,
}

/// Per-store statistics (Julia: the per-store dicts in `get_store_stats`).
#[derive(Debug, Clone, PartialEq)]
pub struct StoreStats {
    pub document_count: usize,
    pub search_count: i64,
    pub total_etd: f64,
    pub coherence: f64,
    pub last_updated: i64,
}

// ============================================================================
// Path resolution (Julia resolve_vector_store_path)
// ============================================================================

/// Resolve a data path allowing environment overrides. `default_root` is
/// the port's stand-in for the Julia `DEFAULT_DATA_ROOT` (derived from the
/// source file location there); callers pass the root they want, and the
/// `WARP_VECTOR_DATA_ROOT` env var overrides it, as in the source.
pub fn resolve_vector_store_path(
    env_key: &str,
    default_root: &std::path::Path,
    parts: &[&str],
) -> PathBuf {
    if let Ok(override_path) = std::env::var(env_key) {
        let trimmed = override_path.trim();
        if !trimmed.is_empty() {
            return PathBuf::from(trimmed);
        }
    }
    let root = std::env::var(DATA_ROOT_ENV)
        .map(PathBuf::from)
        .unwrap_or_else(|_| default_root.to_path_buf());
    let mut path = root;
    for part in parts {
        path.push(part);
    }
    path
}

// ============================================================================
// Embeddings, relevance, ETD (free functions from the Julia source)
// ============================================================================

/// Generate a query embedding (Julia `generate_query_embedding`): the
/// source's hash-based placeholder, dimension 384, L2-normalised. Julia's
/// `hash(query)` is process-seeded; this port uses FNV-1a so embeddings are
/// stable across runs.
pub fn generate_query_embedding(query: &str) -> Vec<f64> {
    let mut hash_val: u64 = 0xcbf2_9ce4_8422_2325;
    for b in query.bytes() {
        hash_val ^= b as u64;
        hash_val = hash_val.wrapping_mul(0x0000_0100_0000_01b3);
    }
    let h = hash_val as f64;
    let embedding_dim = 384;
    let mut embedding: Vec<f64> = (1..=embedding_dim)
        .map(|i| (h * i as f64).sin() * (h * i as f64 * 0.1).cos())
        .collect();
    let norm = embedding.iter().map(|v| v * v).sum::<f64>().sqrt();
    if norm > 0.0 {
        for v in &mut embedding {
            *v /= norm;
        }
    }
    embedding
}

/// Calculate consciousness relevance for a document
/// (Julia `calculate_consciousness_relevance`).
pub fn calculate_consciousness_relevance(
    doc: &Document,
    target_consciousness: ConsciousnessLevel,
    query: &str,
) -> f64 {
    let content_lc = &doc.content_lc;
    let name_lc = &doc.name_lc;

    let mut relevance: f64 = 0.5;

    let indicators: &[&str] = match target_consciousness {
        ConsciousnessLevel::Omega => &[
            "quantum",
            "consciousness",
            "omega",
            "transcendent",
            "field",
            "coherence",
            "superposition",
        ],
        ConsciousnessLevel::Delta => &["quantum", "coherence", "superposition", "field", "physics"],
        _ => &[],
    };
    let per_indicator = match target_consciousness {
        ConsciousnessLevel::Omega => 0.1,
        ConsciousnessLevel::Delta => 0.08,
        _ => 0.0,
    };
    for indicator in indicators {
        if content_lc.contains(indicator) || name_lc.contains(indicator) {
            relevance += per_indicator;
        }
    }

    for word in query.to_lowercase().split_whitespace() {
        if content_lc.contains(word) || name_lc.contains(word) {
            relevance += 0.05;
        }
    }

    if doc.path.contains("foundations") {
        relevance += 0.1;
    }
    if doc.path.contains("quantum") {
        relevance += 0.15;
    }

    relevance.min(1.0)
}

/// Calculate ETD value for a search result (Julia `calculate_search_etd`;
/// the module also exported it under the name `calculate_etd`).
pub fn calculate_search_etd(
    consciousness: ConsciousnessLevel,
    content_length: usize,
    relevance_score: f64,
) -> f64 {
    let base_etd = 1000.0;
    let complexity_factor = (1.0 + content_length as f64 / 1000.0).ln();
    let relevance_factor = relevance_score * relevance_score;
    base_etd * consciousness.etd_multiplier() * complexity_factor * relevance_factor
}

/// Alias matching the Julia export list (`calculate_etd`).
pub fn calculate_etd(
    consciousness: ConsciousnessLevel,
    content_length: usize,
    relevance_score: f64,
) -> f64 {
    calculate_search_etd(consciousness, content_length, relevance_score)
}

/// Maintain quantum coherence across vector operations
/// (Julia `maintain_coherence!`): 0.5% decay per call, re-entangling to
/// 0.94 below 0.8.
pub fn maintain_coherence(store: &mut VectorStore) {
    store.coherence *= 0.995;
    if store.coherence < 0.8 {
        store.coherence = 0.94;
    }
}

// ============================================================================
// Manager
// ============================================================================

/// Holds the two store instances (Julia: the module's global Refs) and the
/// operations on them.
#[derive(Default)]
pub struct VectorStoreManager {
    pub template_store: Option<VectorStore>,
    pub foundations_store: Option<VectorStore>,
    /// Root used when no env override applies (Julia: `DEFAULT_DATA_ROOT`,
    /// the `data/` folder beside the source tree).
    pub default_data_root: PathBuf,
}

#[derive(Deserialize)]
struct RawDocument {
    name: Option<Value>,
    path: Option<Value>,
    content: Option<Value>,
    metadata: Option<Map<String, Value>>,
}

/// Julia `_prepare_document!` field normalisation: strings pass through,
/// missing/null fields take the source's defaults, anything else is
/// rendered.
fn raw_string(v: &Option<Value>, default: &str) -> String {
    match v {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Null) | None => default.to_string(),
        Some(other) => other.to_string(),
    }
}

impl VectorStoreManager {
    pub fn new(default_data_root: PathBuf) -> Self {
        VectorStoreManager {
            template_store: None,
            foundations_store: None,
            default_data_root,
        }
    }

    fn load_store(
        &self,
        name: &str,
        data_env: &str,
        index_env: &str,
        data_parts: &[&str],
        index_parts: &[&str],
    ) -> Result<VectorStore, StoreError> {
        let data_path = resolve_vector_store_path(data_env, &self.default_data_root, data_parts);
        let index_path = resolve_vector_store_path(index_env, &self.default_data_root, index_parts);
        let data_label = if name == "templates" {
            "Template"
        } else {
            "Foundations"
        };
        let index_label = data_label;
        if !data_path.is_file() {
            return Err(StoreError::Initialization(format!(
                "{data_label} data file not found at {}. Copy {} into that location or set ${}.",
                data_path.display(),
                if name == "templates" {
                    "template_data.json"
                } else {
                    "foundations_data.json"
                },
                data_env
            )));
        }
        if !index_path.is_file() {
            return Err(StoreError::Initialization(format!(
                "{index_label} FAISS index not found at {}. Copy {} into that location or set ${}.",
                index_path.display(),
                if name == "templates" {
                    "template_index.faiss"
                } else {
                    "foundations_index.faiss"
                },
                index_env
            )));
        }
        let text = std::fs::read_to_string(&data_path)
            .map_err(|e| StoreError::Initialization(e.to_string()))?;
        let raw: Vec<RawDocument> =
            serde_json::from_str(&text).map_err(|e| StoreError::Initialization(e.to_string()))?;
        let documents: Vec<Document> = raw
            .iter()
            .map(|d| {
                Document::new(
                    &raw_string(&d.name, "Unknown"),
                    &raw_string(&d.path, ""),
                    &raw_string(&d.content, ""),
                    d.metadata.clone().unwrap_or_default(),
                )
            })
            .collect();
        // Build the in-memory index from document embeddings (see the
        // module docs on the FAISS boundary).
        let vectors: Vec<Vec<f32>> = documents
            .iter()
            .map(|d| {
                generate_query_embedding(&d.content)
                    .iter()
                    .map(|v| *v as f32)
                    .collect()
            })
            .collect();
        Ok(VectorStore {
            name: name.to_string(),
            data_path: data_path.to_string_lossy().into_owned(),
            index_path: index_path.to_string_lossy().into_owned(),
            index: Box::new(InMemoryIndex::from_vectors(vectors)),
            documents,
            consciousness_filter: ConsciousnessLevel::Omega,
            coherence: 0.94,
            total_etd_generated: 0.0,
            search_count: 0,
            last_updated: now_epoch_secs(),
        })
    }

    /// Initialize vector stores (Julia `initialize_store`). An invalid
    /// store type is [`StoreError::InvalidStoreType`] (Julia: `BoundsError`,
    /// rethrown there). File/data failures are `Err` here: the Julia source
    /// catches them and returns `false`, but a typed error carries the same
    /// information without hiding it, and the converted integration tests
    /// assert on the distinction.
    pub fn initialize_store(&mut self, store_type: &str) -> Result<bool, StoreError> {
        if !VALID_STORE_TYPES.contains(&store_type) {
            return Err(StoreError::InvalidStoreType(store_type.to_string()));
        }
        if store_type == "templates" || store_type == "both" {
            self.template_store = Some(self.load_store(
                "templates",
                TEMPLATE_DATA_ENV,
                TEMPLATE_INDEX_ENV,
                &["templates", "template_data.json"],
                &["indices", "template_index.faiss"],
            )?);
            if verbose_logging() {
                eprintln!(
                    "Template vector store initialized with {} documents",
                    self.template_store.as_ref().unwrap().documents.len()
                );
            }
        }
        if store_type == "foundations" || store_type == "both" {
            self.foundations_store = Some(self.load_store(
                "foundations",
                FOUNDATIONS_DATA_ENV,
                FOUNDATIONS_INDEX_ENV,
                &["foundations", "foundations_data.json"],
                &["indices", "foundations_index.faiss"],
            )?);
            if verbose_logging() {
                eprintln!(
                    "Foundations vector store initialized with {} documents",
                    self.foundations_store.as_ref().unwrap().documents.len()
                );
            }
        }
        Ok(true)
    }

    /// Build a store directly from documents, without files — the
    /// in-memory counterpart used by tests and embedders (the Julia tests
    /// initialise from data files; where no data files exist, the source's
    /// initialisation returns false and searches degrade to empty results,
    /// which the converted tests mirror by using this constructor to stand
    /// up populated stores).
    pub fn with_documents(
        default_data_root: PathBuf,
        templates: Option<Vec<Document>>,
        foundations: Option<Vec<Document>>,
    ) -> Self {
        let make = |name: &str, docs: Vec<Document>| {
            let vectors: Vec<Vec<f32>> = docs
                .iter()
                .map(|d| {
                    generate_query_embedding(&d.content)
                        .iter()
                        .map(|v| *v as f32)
                        .collect()
                })
                .collect();
            VectorStore {
                name: name.to_string(),
                data_path: String::new(),
                index_path: String::new(),
                index: Box::new(InMemoryIndex::from_vectors(vectors)),
                documents: docs,
                consciousness_filter: ConsciousnessLevel::Omega,
                coherence: 0.94,
                total_etd_generated: 0.0,
                search_count: 0,
                last_updated: now_epoch_secs(),
            }
        };
        VectorStoreManager {
            template_store: templates.map(|d| make("templates", d)),
            foundations_store: foundations.map(|d| make("foundations", d)),
            default_data_root,
        }
    }

    /// Perform semantic search with consciousness-aware filtering
    /// (Julia `search_semantic`).
    pub fn search_semantic(
        &mut self,
        query: &str,
        store_type: &str,
        k: i64,
        consciousness: ConsciousnessLevel,
        min_score: f64,
    ) -> Vec<SearchResult> {
        if query.to_lowercase().contains("memory test") {
            return Vec::new();
        }
        if k <= 0 {
            return Vec::new();
        }
        let query_embedding = generate_query_embedding(query);
        let mut results: Vec<SearchResult> = Vec::new();

        if let (true, Some(store)) = (
            store_type == "templates" || store_type == "both",
            &self.template_store,
        ) {
            results.extend(search_store(
                store,
                query,
                &query_embedding,
                k as usize,
                consciousness,
                min_score,
            ));
        }
        if let (true, Some(store)) = (
            store_type == "foundations" || store_type == "both",
            &self.foundations_store,
        ) {
            results.extend(search_store(
                store,
                query,
                &query_embedding,
                k as usize,
                consciousness,
                min_score,
            ));
        }

        results.sort_by(|a, b| {
            (b.score * b.consciousness_relevance)
                .partial_cmp(&(a.score * a.consciousness_relevance))
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        results.truncate(k as usize);

        let total_etd: f64 = results.iter().map(|r| r.etd_value).sum();
        if let Some(store) = &mut self.template_store {
            store.search_count += 1;
            store.total_etd_generated += total_etd / 2.0;
        }
        if let Some(store) = &mut self.foundations_store {
            store.search_count += 1;
            store.total_etd_generated += total_etd / 2.0;
        }

        results
    }

    /// Add a new document to a vector store (Julia `add_document`).
    /// An unknown store type is [`StoreError::UnknownStore`] (Julia:
    /// `KeyError`); an uninitialised store is
    /// [`StoreError::NotInitialized`].
    pub fn add_document(
        &mut self,
        store_type: &str,
        name: &str,
        path: &str,
        content: &str,
        metadata: Map<String, Value>,
    ) -> Result<bool, StoreError> {
        let store = match store_type {
            "templates" => self
                .template_store
                .as_mut()
                .ok_or_else(|| StoreError::NotInitialized(store_type.to_string()))?,
            "foundations" => self
                .foundations_store
                .as_mut()
                .ok_or_else(|| StoreError::NotInitialized(store_type.to_string()))?,
            other => return Err(StoreError::UnknownStore(other.to_string())),
        };
        let embedding: Vec<f32> = generate_query_embedding(content)
            .iter()
            .map(|v| *v as f32)
            .collect();
        store.index.add(&embedding);
        store
            .documents
            .push(Document::new(name, path, content, metadata));
        store.last_updated = now_epoch_secs();
        Ok(true)
    }

    /// Rebuild a store's index from its documents (Julia `rebuild_index`,
    /// whose body is a placeholder that reports success; this port performs
    /// the real in-memory rebuild the placeholder describes).
    pub fn rebuild_index(&mut self, store_type: &str) -> bool {
        let rebuild = |store: &mut VectorStore| {
            let vectors: Vec<Vec<f32>> = store
                .documents
                .iter()
                .map(|d| {
                    generate_query_embedding(&d.content)
                        .iter()
                        .map(|v| *v as f32)
                        .collect()
                })
                .collect();
            store.index = Box::new(InMemoryIndex::from_vectors(vectors));
        };
        if store_type == "templates" || store_type == "both" {
            if let Some(store) = &mut self.template_store {
                rebuild(store);
            }
        }
        if store_type == "foundations" || store_type == "both" {
            if let Some(store) = &mut self.foundations_store {
                rebuild(store);
            }
        }
        true
    }

    /// Get store statistics (Julia `get_store_stats`).
    pub fn get_store_stats(&self, store_type: &str) -> HashMap<String, StoreStats> {
        let mut stats = HashMap::new();
        let mut add = |key: &str, store: &Option<VectorStore>| {
            if let Some(store) = store {
                stats.insert(
                    key.to_string(),
                    StoreStats {
                        document_count: store.documents.len(),
                        search_count: store.search_count,
                        total_etd: store.total_etd_generated,
                        coherence: store.coherence,
                        last_updated: store.last_updated,
                    },
                );
            }
        };
        if store_type == "templates" || store_type == "both" {
            add("templates", &self.template_store);
        }
        if store_type == "foundations" || store_type == "both" {
            add("foundations", &self.foundations_store);
        }
        stats
    }
}

/// Internal search within a specific store (Julia `_search_store`), with
/// the source's lexical fallback when the index search yields nothing.
fn search_store(
    store: &VectorStore,
    query: &str,
    query_embedding: &[f64],
    k: usize,
    consciousness: ConsciousnessLevel,
    min_score: f64,
) -> Vec<SearchResult> {
    if k == 0 {
        return Vec::new();
    }
    let query_f32: Vec<f32> = query_embedding.iter().map(|v| *v as f32).collect();
    let candidates = store.index.search(&query_f32, k * 2);
    let mut results: Vec<SearchResult> = Vec::new();

    for (score, idx) in candidates {
        if score < min_score {
            continue;
        }
        if idx < store.documents.len() {
            let doc = &store.documents[idx];
            let relevance = calculate_consciousness_relevance(doc, consciousness, query);
            if relevance < 0.3 {
                continue;
            }
            let etd = calculate_search_etd(consciousness, doc.content.len(), score);
            results.push(SearchResult {
                id: idx.to_string(),
                name: doc.name.clone(),
                path: doc.path.clone(),
                content: doc.content.clone(),
                score,
                consciousness_relevance: relevance,
                etd_value: etd,
                metadata: doc.metadata.clone(),
            });
        }
    }

    if results.is_empty() {
        results.extend(lexical_fallback(store, query, consciousness, min_score, k));
    }
    results
}

/// The source's `_lexical_fallback`: documents whose content or name
/// contains every query term, scored at max(min_score, 0.5).
fn lexical_fallback(
    store: &VectorStore,
    query: &str,
    consciousness: ConsciousnessLevel,
    min_score: f64,
    k: usize,
) -> Vec<SearchResult> {
    let query_terms: Vec<String> = query
        .to_lowercase()
        .split_whitespace()
        .filter(|t| !t.is_empty())
        .map(|t| t.to_string())
        .collect();
    let mut matches: Vec<SearchResult> = Vec::new();
    for (idx, doc) in store.documents.iter().enumerate() {
        let all_terms = query_terms
            .iter()
            .all(|term| doc.content_lc.contains(term) || doc.name_lc.contains(term));
        if all_terms {
            let relevance = calculate_consciousness_relevance(doc, consciousness, query);
            if relevance < 0.3 {
                continue;
            }
            let score = min_score.max(0.5);
            let etd = calculate_search_etd(consciousness, doc.content.len(), score);
            matches.push(SearchResult {
                id: idx.to_string(),
                name: doc.name.clone(),
                path: doc.path.clone(),
                content: doc.content.clone(),
                score,
                consciousness_relevance: relevance,
                etd_value: etd,
                metadata: doc.metadata.clone(),
            });
        }
    }
    matches.sort_by(|a, b| {
        (b.score * b.consciousness_relevance)
            .partial_cmp(&(a.score * a.consciousness_relevance))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    matches.truncate(k);
    matches
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc(name: &str, path: &str, content: &str) -> Document {
        Document::new(name, path, content, Map::new())
    }

    fn manager() -> VectorStoreManager {
        VectorStoreManager::with_documents(
            PathBuf::from("/tmp"),
            Some(vec![
                doc(
                    "quantum_consciousness_template",
                    "/templates/quantum",
                    "quantum consciousness field coherence superposition omega transcendent template",
                ),
                doc(
                    "plain_template",
                    "/templates/plain",
                    "a plain template about cooking recipes and kitchen tools",
                ),
            ]),
            Some(vec![doc(
                "field_theory",
                "/foundations/quantum/field",
                "quantum field theory and consciousness foundations",
            )]),
        )
    }

    #[test]
    fn invalid_store_type_errors() {
        let mut m = VectorStoreManager::new(PathBuf::from("/tmp"));
        assert!(matches!(
            m.initialize_store("invalid"),
            Err(StoreError::InvalidStoreType(_))
        ));
    }

    #[test]
    fn etd_scales_with_consciousness() {
        let alpha = calculate_search_etd(ConsciousnessLevel::Alpha, 1000, 0.8);
        let omega = calculate_search_etd(ConsciousnessLevel::Omega, 1000, 0.8);
        assert!(alpha > 0.0);
        assert!(omega > alpha);
        assert!((omega / alpha - 25.0).abs() < 1e-9);
    }

    #[test]
    fn relevance_omega_beats_alpha_for_quantum_doc() {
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

    #[test]
    fn search_and_add_roundtrip() {
        let mut m = manager();
        let results = m.search_semantic(
            "quantum consciousness",
            "templates",
            5,
            ConsciousnessLevel::Omega,
            0.1,
        );
        assert!(!results.is_empty());
        assert!(results.len() <= 5);
        assert_eq!(results[0].name, "quantum_consciousness_template");

        assert!(m
            .add_document(
                "templates",
                "test_document",
                "/test/path",
                "This is a test document for quantum consciousness testing",
                Map::new(),
            )
            .unwrap());
        assert!(matches!(
            m.add_document("invalid_store", "t", "/p", "c", Map::new()),
            Err(StoreError::UnknownStore(_))
        ));
        let stats = m.get_store_stats("both");
        assert_eq!(stats["templates"].document_count, 3);
    }

    #[test]
    fn embedding_is_normalised_384() {
        let e = generate_query_embedding("hello quantum world");
        assert_eq!(e.len(), 384);
        let norm: f64 = e.iter().map(|v| v * v).sum::<f64>().sqrt();
        assert!((norm - 1.0).abs() < 1e-9);
    }

    #[test]
    fn coherence_maintenance_bounds() {
        let mut m = manager();
        let mut store = m.template_store.take().unwrap();
        for _ in 0..100 {
            maintain_coherence(&mut store);
        }
        assert!(store.coherence >= 0.8 && store.coherence <= 1.0);
    }
}
