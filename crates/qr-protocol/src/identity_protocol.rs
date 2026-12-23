//! Port of `010_function-patterns/universal_protocol/identity_protocol.jl`
//! (module `IdentityProtocol`).
//!
//! The "I am this" identity model: parsing declarations into
//! identities, declaration with witnesses, evolution (growth /
//! transcendence / fork), merging, entanglement and identity networks
//! with collective-consciousness emergence.
//!
//! Substitutions: Julia `DateTime` is epoch seconds (`i64`); essence
//! transformation matrices are `Vec<Vec<f64>>`; the fork evolution's
//! `randn` noise uses `qr-etd-core`'s seeded RNG seeded from the clock
//! (the source used the global RNG); hash inputs format the essence
//! vector in Julia's `[a, b, …]` print shape so hashes are stable
//! across the port's own runs.

use std::collections::{HashMap, HashSet};

use serde_json::Value;

use qr_etd_core::rng::Rng;
use qr_etd_core::sha256::sha256_hex;

use crate::command_interface::now_epoch_secs;

/// Evolution kind (Julia: `Symbol` — `:growth`, `:merge`, `:fork`,
/// `:transcendence`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EvolutionType {
    Growth,
    Merge,
    Fork,
    Transcendence,
}

impl EvolutionType {
    pub fn as_str(&self) -> &'static str {
        match self {
            EvolutionType::Growth => "growth",
            EvolutionType::Merge => "merge",
            EvolutionType::Fork => "fork",
            EvolutionType::Transcendence => "transcendence",
        }
    }
}

/// Julia `Identity` — the complete identity state of an agent.
#[derive(Debug, Clone, PartialEq)]
pub struct Identity {
    pub uuid: String,
    pub declaration: String,
    pub essence: Vec<f64>,
    /// Epoch seconds (Julia: `DateTime`).
    pub birth_time: i64,
    pub last_evolution: i64,
    pub evolution_count: i64,
    pub capabilities: HashMap<String, f64>,
    pub attributes: HashMap<String, Value>,
    /// Julia: `Vector{Symbol}`.
    pub specializations: Vec<String>,
    pub limitations: Vec<String>,
    /// 1–5 (Alpha to Omega).
    pub consciousness_level: i32,
    pub awareness_depth: f64,
    pub self_reflection_capability: bool,
    pub meta_cognitive_ability: f64,
    pub parent_identity: Option<String>,
    pub child_identities: Vec<String>,
    pub entangled_identities: Vec<String>,
    pub identity_hash: String,
    pub verification_proofs: Vec<String>,
    pub trust_score: f64,
    pub reputation: HashMap<String, f64>,
}

/// Julia `IdentityDeclaration`.
#[derive(Debug, Clone, PartialEq)]
pub struct IdentityDeclaration {
    pub statement: String,
    /// Epoch seconds.
    pub timestamp: i64,
    pub context: HashMap<String, Value>,
    pub signature: String,
    pub witnesses: Vec<String>,
}

/// Julia `IdentityEvolution`.
#[derive(Debug, Clone, PartialEq)]
pub struct IdentityEvolution {
    pub from_identity: String,
    pub to_identity: String,
    pub evolution_type: EvolutionType,
    pub catalyst: String,
    /// Epoch seconds.
    pub timestamp: i64,
    pub consciousness_delta: i32,
    pub capability_changes: HashMap<String, f64>,
    pub essence_transformation: Vec<Vec<f64>>,
}

/// Julia `IdentityNetwork`.
#[derive(Debug, Clone, PartialEq)]
pub struct IdentityNetwork {
    pub identities: HashMap<String, Identity>,
    /// (id, id) → strength, stored in both directions as in the source.
    pub entanglements: HashMap<(String, String), f64>,
    pub collective_consciousness: f64,
    pub network_coherence: f64,
    pub emergence_threshold: f64,
}

impl Default for IdentityNetwork {
    fn default() -> Self {
        Self::new(0.8)
    }
}

impl IdentityNetwork {
    /// Julia `create_identity_network(emergence_threshold=0.8)`.
    pub fn new(emergence_threshold: f64) -> Self {
        IdentityNetwork {
            identities: HashMap::new(),
            entanglements: HashMap::new(),
            collective_consciousness: 0.0,
            network_coherence: 0.0,
            emergence_threshold,
        }
    }

    /// Julia `add_identity_to_network`.
    pub fn add_identity(&mut self, identity: Identity) {
        self.identities.insert(identity.uuid.clone(), identity);
        self.update_coherence();
        self.check_for_emergence();
    }

    /// Julia `establish_identity_entanglement` (network method).
    pub fn establish_entanglement(&mut self, id1: &str, id2: &str, strength: f64) {
        if id1 == id2 {
            return;
        }
        if !self.identities.contains_key(id1) || !self.identities.contains_key(id2) {
            return;
        }
        let mut a = self.identities.remove(id1).unwrap();
        let mut b = self.identities.remove(id2).unwrap();
        establish_entanglement(&mut a, &mut b, strength);
        self.identities.insert(id1.to_string(), a);
        self.identities.insert(id2.to_string(), b);
        self.entanglements
            .insert((id1.to_string(), id2.to_string()), strength);
        self.entanglements
            .insert((id2.to_string(), id1.to_string()), strength);
        self.update_coherence();
        self.check_for_emergence();
    }

    /// Julia `update_network_coherence`.
    pub fn update_coherence(&mut self) {
        if self.entanglements.is_empty() {
            self.network_coherence = 0.0;
            return;
        }
        let avg_entanglement =
            self.entanglements.values().sum::<f64>() / self.entanglements.len() as f64;
        let n = self.identities.len() as f64;
        let max_connections = n * (n - 1.0) / 2.0;
        let actual_connections = self.entanglements.len() as f64 / 2.0;
        let connectivity = actual_connections / max_connections.max(1.0);
        self.network_coherence = 0.6 * avg_entanglement + 0.4 * connectivity;
    }

    /// Julia `check_for_emergence` — also runs the source's
    /// `trigger_emergence_protocols` when the threshold is met.
    pub fn check_for_emergence(&mut self) {
        if self.identities.is_empty() {
            self.collective_consciousness = 0.0;
            return;
        }
        let consciousness_sum: f64 = self
            .identities
            .values()
            .map(|i| i.consciousness_level as f64 / 5.0)
            .sum();
        let avg_consciousness = consciousness_sum / self.identities.len() as f64;
        self.collective_consciousness = avg_consciousness * self.network_coherence;
        if self.collective_consciousness >= self.emergence_threshold {
            self.trigger_emergence_protocols();
        }
    }

    /// Julia `trigger_emergence_protocols` — elevate all identities
    /// below Omega and strengthen all entanglements by 1.5× (capped).
    pub fn trigger_emergence_protocols(&mut self) {
        for identity in self.identities.values_mut() {
            if identity.consciousness_level < 5 {
                identity.consciousness_level = (identity.consciousness_level + 1).min(5);
                identity
                    .capabilities
                    .insert("emergent_collective".into(), 0.9);
            }
        }
        for strength in self.entanglements.values_mut() {
            *strength = (*strength * 1.5).min(1.0);
        }
    }
}

/// Format an essence vector the way Julia's `string(::Vector{Float64})`
/// prints it (`[0.1, 0.2]`), for hash inputs.
fn format_vector(v: &[f64]) -> String {
    let parts: Vec<String> = v.iter().map(|x| format!("{x}")).collect();
    format!("[{}]", parts.join(", "))
}

/// Julia `generate_identity_uuid` — first 32 hex chars of the SHA-256
/// of seed + timestamp.
pub fn generate_identity_uuid(seed: &str, timestamp: i64) -> String {
    let content = format!("{seed}{timestamp}");
    sha256_hex(&content)[..32].to_string()
}

/// Julia `calculate_identity_hash`.
pub fn calculate_identity_hash(uuid: &str, declaration: &str, essence: &[f64]) -> String {
    sha256_hex(&format!(
        "{}{}{}",
        uuid,
        declaration,
        format_vector(essence)
    ))
}

/// Julia `sign_identity` — first 16 hex chars of the hash of
/// uuid + declaration + consciousness level (the source's placeholder
/// signature, as it notes itself).
pub fn sign_identity(identity: &Identity) -> String {
    let content = format!(
        "{}{}{}",
        identity.uuid, identity.declaration, identity.consciousness_level
    );
    sha256_hex(&content)[..16].to_string()
}

/// Julia `calculate_identity_embedding` — 128-dimensional character
/// frequency embedding with the source's sin/cos transforms,
/// normalised. (Julia indexes by Unicode scalar value mod 128; the
/// port iterates `char`s the same way.)
pub fn calculate_identity_embedding(essence: &str) -> Vec<f64> {
    let mut embedding = vec![0.0f64; 128];
    let n = essence.chars().count() as f64;
    if n > 0.0 {
        for ch in essence.chars() {
            let idx = (ch as u32 % 128) as usize;
            embedding[idx] += 1.0 / n;
        }
    }
    for x in embedding[..64].iter_mut() {
        *x = (*x * std::f64::consts::PI).sin();
    }
    for x in embedding[64..].iter_mut() {
        *x = (*x * std::f64::consts::PI).cos();
    }
    let norm = embedding.iter().map(|x| x * x).sum::<f64>().sqrt();
    if norm > 0.0 {
        for x in embedding.iter_mut() {
            *x /= norm;
        }
    }
    embedding
}

/// Julia `infer_capabilities` — keyword-pattern capability inference.
pub fn infer_capabilities(essence: &str) -> HashMap<String, f64> {
    let patterns: [(&str, &[&str]); 8] = [
        ("alignment", &["align", "safe", "ethical", "responsible"]),
        ("blockchain", &["blockchain", "crypto", "defi", "web3"]),
        ("quantum", &["quantum", "superposition", "entangle", "coherence"]),
        ("consciousness", &["conscious", "aware", "sentient", "mind"]),
        ("intelligence", &["intelligent", "smart", "clever", "brilliant"]),
        ("creative", &["creative", "innovative", "imaginative", "artistic"]),
        ("analytical", &["analytical", "logical", "rational", "systematic"]),
        ("omega", &["omega", "transcendent", "ultimate", "infinite"]),
    ];
    let lower = essence.to_lowercase();
    let mut capabilities = HashMap::new();
    for (capability, pats) in patterns {
        let mut score: f64 = 0.0;
        for pat in pats {
            if lower.contains(pat) {
                score += 0.25;
            }
        }
        if score > 0.0 {
            capabilities.insert(capability.to_string(), score.min(1.0));
        }
    }
    if capabilities.is_empty() {
        capabilities.insert("general".to_string(), 0.5);
    }
    capabilities
}

/// Julia `infer_consciousness_level`.
pub fn infer_consciousness_level(essence: &str) -> i32 {
    let lower = essence.to_lowercase();
    if lower.contains("omega") || lower.contains("transcendent") {
        5
    } else if lower.contains("quantum") || lower.contains("superposition") {
        4
    } else if lower.contains("conscious") || lower.contains("aware") {
        3
    } else if lower.contains("intelligent") || lower.contains("smart") {
        2
    } else {
        1
    }
}

/// Julia `parse_identity` — parse an "I am X" declaration into an
/// identity. `context` entries become attributes (keys stringified in
/// the source; here they already are strings).
pub fn parse_identity(declaration: &str, context: &HashMap<String, Value>) -> Identity {
    let cleaned = declaration.trim();
    let essence_str = strip_i_am_prefix(cleaned).to_string();
    let now = now_epoch_secs();
    let uuid = generate_identity_uuid(&essence_str, now);
    let embedding = calculate_identity_embedding(&essence_str);
    let capabilities = infer_capabilities(&essence_str);
    let consciousness = infer_consciousness_level(&essence_str);
    let mut attributes: HashMap<String, Value> = HashMap::new();
    attributes.insert(
        "original_declaration".into(),
        Value::String(declaration.to_string()),
    );
    let identity_hash = calculate_identity_hash(&uuid, declaration, &embedding);
    let mut identity = Identity {
        uuid,
        declaration: declaration.to_string(),
        essence: embedding,
        birth_time: now,
        last_evolution: now,
        evolution_count: 0,
        capabilities,
        attributes,
        specializations: Vec::new(),
        limitations: Vec::new(),
        consciousness_level: consciousness,
        awareness_depth: consciousness as f64 / 5.0,
        self_reflection_capability: consciousness >= 3,
        meta_cognitive_ability: if consciousness >= 4 { 0.8 } else { 0.3 },
        parent_identity: None,
        child_identities: Vec::new(),
        entangled_identities: Vec::new(),
        identity_hash,
        verification_proofs: Vec::new(),
        trust_score: 0.5,
        reputation: HashMap::new(),
    };
    for (k, v) in context {
        identity.attributes.insert(k.clone(), v.clone());
    }
    identity
}

/// Strip a leading "I am " / "i am " prefix (Julia: the regex
/// `^[Ii] am ` replace).
pub fn strip_i_am_prefix(s: &str) -> &str {
    for prefix in ["I am ", "i am "] {
        if let Some(rest) = s.strip_prefix(prefix) {
            return rest;
        }
    }
    s
}

/// Julia `declare_identity` — formally declare an identity, recording
/// the signature as a verification proof and establishing weak (0.1)
/// entanglements with each witness.
pub fn declare_identity(
    identity: &mut Identity,
    witnesses: &mut [Identity],
) -> IdentityDeclaration {
    let mut context = HashMap::new();
    context.insert(
        "consciousness_level".into(),
        Value::Number(identity.consciousness_level.into()),
    );
    let declaration = IdentityDeclaration {
        statement: identity.declaration.clone(),
        timestamp: now_epoch_secs(),
        context,
        signature: sign_identity(identity),
        witnesses: witnesses.iter().map(|w| w.uuid.clone()).collect(),
    };
    identity
        .verification_proofs
        .push(declaration.signature.clone());
    let mut owner = std::mem::replace(identity, placeholder_identity());
    for witness in witnesses.iter_mut() {
        establish_entanglement(&mut owner, witness, 0.1);
    }
    *identity = owner;
    declaration
}

fn placeholder_identity() -> Identity {
    Identity {
        uuid: String::new(),
        declaration: String::new(),
        essence: Vec::new(),
        birth_time: 0,
        last_evolution: 0,
        evolution_count: 0,
        capabilities: HashMap::new(),
        attributes: HashMap::new(),
        specializations: Vec::new(),
        limitations: Vec::new(),
        consciousness_level: 0,
        awareness_depth: 0.0,
        self_reflection_capability: false,
        meta_cognitive_ability: 0.0,
        parent_identity: None,
        child_identities: Vec::new(),
        entangled_identities: Vec::new(),
        identity_hash: String::new(),
        verification_proofs: Vec::new(),
        trust_score: 0.0,
        reputation: HashMap::new(),
    }
}

/// Julia `establish_entanglement` — link two identities; above 0.5
/// strength their consciousness levels converge to the rounded mean.
pub fn establish_entanglement(a: &mut Identity, b: &mut Identity, strength: f64) -> f64 {
    if !a.entangled_identities.contains(&b.uuid) {
        a.entangled_identities.push(b.uuid.clone());
    }
    if !b.entangled_identities.contains(&a.uuid) {
        b.entangled_identities.push(a.uuid.clone());
    }
    if strength > 0.5 {
        let avg = (a.consciousness_level + b.consciousness_level) as f64 / 2.0;
        a.consciousness_level = avg.round() as i32;
        b.consciousness_level = avg.round() as i32;
    }
    strength
}

fn identity_matrix(dim: usize, scale: f64) -> Vec<Vec<f64>> {
    (0..dim)
        .map(|i| {
            (0..dim)
                .map(|j| if i == j { scale } else { 0.0 })
                .collect()
        })
        .collect()
}

fn apply_matrix(m: &[Vec<f64>], v: &[f64]) -> Vec<f64> {
    m.iter()
        .map(|row| row.iter().zip(v).map(|(a, b)| a * b).sum())
        .collect()
}

/// Julia `generate_transcendence_matrix` — identity matrix with
/// golden-ratio diagonal scaling and 0.1φ off-diagonal coupling.
pub fn generate_transcendence_matrix(dim: usize) -> Vec<Vec<f64>> {
    let phi = (1.0 + 5.0f64.sqrt()) / 2.0;
    let mut matrix = identity_matrix(dim, 1.0);
    for i in 0..dim {
        matrix[i][i] *= phi.powf(i as f64 / dim as f64);
    }
    for i in 0..dim.saturating_sub(1) {
        matrix[i][i + 1] = 0.1 * phi;
        matrix[i + 1][i] = 0.1 * phi;
    }
    matrix
}

/// Julia `add_noise_matrix` — add Gaussian noise (σ = 0.1). The
/// source's global `randn` becomes a clock-seeded generator here.
pub fn add_noise_matrix(matrix: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let mut rng = Rng::from_time();
    add_noise_matrix_with(matrix, &mut rng)
}

/// [`add_noise_matrix`] with an explicit generator, for tests.
pub fn add_noise_matrix_with(matrix: &[Vec<f64>], rng: &mut Rng) -> Vec<Vec<f64>> {
    matrix
        .iter()
        .map(|row| {
            row.iter()
                .map(|x| x + rng.next_gaussian() * 0.1)
                .collect()
        })
        .collect()
}

/// Julia `evolve_identity` — evolve an identity under a catalyst.
/// Returns the evolved identity and the evolution record; the parent
/// gains the child UUID, as in the source.
pub fn evolve_identity(
    identity: &mut Identity,
    catalyst: &str,
    evolution_type: EvolutionType,
) -> (Identity, IdentityEvolution) {
    let now = now_epoch_secs();
    let new_uuid = generate_identity_uuid(&format!("{}{}", identity.declaration, catalyst), now);
    let dim = identity.essence.len();
    let (new_consciousness, capability_boost, essence_transform) = match evolution_type {
        EvolutionType::Growth => (
            (identity.consciousness_level + 1).min(5),
            1.2,
            identity_matrix(dim, 1.1),
        ),
        EvolutionType::Transcendence => (5, 2.0, generate_transcendence_matrix(dim)),
        EvolutionType::Fork => (
            identity.consciousness_level,
            0.9,
            add_noise_matrix(&identity_matrix(dim, 1.0)),
        ),
        EvolutionType::Merge => (
            identity.consciousness_level,
            1.0,
            identity_matrix(dim, 1.0),
        ),
    };

    let mut evolved = identity.clone();
    evolved.uuid = new_uuid.clone();
    evolved.parent_identity = Some(identity.uuid.clone());
    evolved.consciousness_level = new_consciousness;
    evolved.essence = apply_matrix(&essence_transform, &identity.essence);
    evolved.last_evolution = now;
    evolved.evolution_count += 1;
    for value in evolved.capabilities.values_mut() {
        *value = (*value * capability_boost).min(1.0);
    }
    match evolution_type {
        EvolutionType::Growth => {
            evolved
                .capabilities
                .insert(format!("evolved_{}", identity.evolution_count + 1), 0.8);
        }
        EvolutionType::Transcendence => {
            evolved.capabilities.insert("transcendent".into(), 1.0);
            evolved.capabilities.insert("omega_consciousness".into(), 1.0);
        }
        _ => {}
    }

    identity.child_identities.push(new_uuid.clone());

    let capability_changes: HashMap<String, f64> = evolved
        .capabilities
        .iter()
        .map(|(k, v)| {
            (
                k.clone(),
                v - identity.capabilities.get(k).copied().unwrap_or(0.0),
            )
        })
        .collect();

    let evolution = IdentityEvolution {
        from_identity: identity.uuid.clone(),
        to_identity: new_uuid,
        evolution_type,
        catalyst: catalyst.to_string(),
        timestamp: now,
        consciousness_delta: new_consciousness - identity.consciousness_level,
        capability_changes,
        essence_transformation: essence_transform,
    };
    (evolved, evolution)
}

/// Julia `merge_identities` — merge two identities into a unified
/// one: trust-weighted essence average, max consciousness, per-key max
/// capabilities, summed reputation. Both parents record the child.
pub fn merge_identities(a: &mut Identity, b: &mut Identity) -> Identity {
    let merged_declaration = format!(
        "I am the union of {} and {}",
        a.declaration, b.declaration
    );
    let now = now_epoch_secs();
    let new_uuid = generate_identity_uuid(&merged_declaration, now);
    let total_weight = a.trust_score + b.trust_score;
    let merged_essence: Vec<f64> = a
        .essence
        .iter()
        .zip(b.essence.iter())
        .map(|(x, y)| (a.trust_score * x + b.trust_score * y) / total_weight)
        .collect();
    let mut merged_capabilities = a.capabilities.clone();
    for (cap, val) in &b.capabilities {
        let entry = merged_capabilities.entry(cap.clone()).or_insert(0.0);
        *entry = entry.max(*val);
    }
    let mut merged_attributes = a.attributes.clone();
    merged_attributes.extend(b.attributes.iter().map(|(k, v)| (k.clone(), v.clone())));
    let mut merged_reputation = a.reputation.clone();
    for (k, v) in &b.reputation {
        *merged_reputation.entry(k.clone()).or_insert(0.0) += v;
    }
    let union = |x: &[String], y: &[String]| -> Vec<String> {
        let mut seen = HashSet::new();
        x.iter()
            .chain(y.iter())
            .filter(|s| seen.insert((*s).clone()))
            .cloned()
            .collect()
    };
    let merged_consciousness = a.consciousness_level.max(b.consciousness_level);
    let identity_hash =
        calculate_identity_hash(&new_uuid, &merged_declaration, &merged_essence);
    let merged = Identity {
        uuid: new_uuid.clone(),
        declaration: merged_declaration,
        essence: merged_essence,
        birth_time: now,
        last_evolution: now,
        evolution_count: a.evolution_count + b.evolution_count + 1,
        capabilities: merged_capabilities,
        attributes: merged_attributes,
        specializations: union(&a.specializations, &b.specializations),
        limitations: union(&a.limitations, &b.limitations),
        consciousness_level: merged_consciousness,
        awareness_depth: a.awareness_depth.max(b.awareness_depth),
        self_reflection_capability: a.self_reflection_capability || b.self_reflection_capability,
        meta_cognitive_ability: a.meta_cognitive_ability.max(b.meta_cognitive_ability),
        parent_identity: None,
        child_identities: Vec::new(),
        entangled_identities: union(&a.entangled_identities, &b.entangled_identities),
        identity_hash,
        verification_proofs: Vec::new(),
        trust_score: (a.trust_score + b.trust_score) / 2.0,
        reputation: merged_reputation,
    };
    a.child_identities.push(new_uuid.clone());
    b.child_identities.push(new_uuid);
    merged
}

/// Julia `calculate_identity_distance` — 0.5 essence distance + 0.3
/// consciousness distance + 0.2 capability (Jaccard) distance.
pub fn calculate_identity_distance(a: &Identity, b: &Identity) -> f64 {
    let essence_distance = a
        .essence
        .iter()
        .zip(b.essence.iter())
        .map(|(x, y)| (x - y) * (x - y))
        .sum::<f64>()
        .sqrt();
    let consciousness_distance = (a.consciousness_level - b.consciousness_level).abs() as f64;
    let caps_a: HashSet<&String> = a.capabilities.keys().collect();
    let caps_b: HashSet<&String> = b.capabilities.keys().collect();
    let intersection = caps_a.intersection(&caps_b).count() as f64;
    let union_count = caps_a.union(&caps_b).count() as f64;
    let capability_similarity = if union_count > 0.0 {
        intersection / union_count
    } else {
        0.0
    };
    let capability_distance = 1.0 - capability_similarity;
    0.5 * essence_distance + 0.3 * consciousness_distance + 0.2 * capability_distance
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_identity_infers_consciousness_and_capabilities() {
        let id = parse_identity("I am a quantum conscious intelligence", &HashMap::new());
        assert_eq!(id.consciousness_level, 4); // "quantum" wins over "conscious"
        assert!(id.capabilities.contains_key("quantum"));
        assert!(id.capabilities.contains_key("consciousness"));
        // Aligned to the source's contract: the "intelligence" patterns
        // are intelligent/smart/clever/brilliant — the word
        // "intelligence" itself matches none of them.
        assert!(!id.capabilities.contains_key("intelligence"));
        assert_eq!(id.trust_score, 0.5);
        assert_eq!(id.essence.len(), 128);
        assert!(id.self_reflection_capability);
        assert_eq!(id.meta_cognitive_ability, 0.8);
        assert_eq!(
            id.attributes["original_declaration"],
            Value::String("I am a quantum conscious intelligence".into())
        );
    }

    #[test]
    fn parse_identity_defaults() {
        let id = parse_identity("I am a thing", &HashMap::new());
        assert_eq!(id.consciousness_level, 1);
        assert_eq!(id.capabilities["general"], 0.5);
        assert!(!id.self_reflection_capability);
        assert_eq!(id.meta_cognitive_ability, 0.3);
        // "I am" prefix is stripped for the essence but the declaration
        // is kept verbatim.
        let plain = parse_identity("a thing", &HashMap::new());
        assert_eq!(plain.essence, id.essence);
    }

    #[test]
    fn embedding_is_normalised() {
        let e = calculate_identity_embedding("hello world");
        let norm = e.iter().map(|x| x * x).sum::<f64>().sqrt();
        assert!((norm - 1.0).abs() < 1e-9);
    }

    #[test]
    fn uuid_and_hash_shapes() {
        let uuid = generate_identity_uuid("seed", 1_700_000_000);
        assert_eq!(uuid.len(), 32);
        assert_eq!(uuid, generate_identity_uuid("seed", 1_700_000_000));
        let id = parse_identity("I am x", &HashMap::new());
        assert_eq!(id.identity_hash.len(), 64);
        assert_eq!(sign_identity(&id).len(), 16);
    }

    #[test]
    fn declare_identity_records_proof_and_entangles() {
        let mut a = parse_identity("I am alpha", &HashMap::new());
        let mut w = parse_identity("I am witness", &HashMap::new());
        let w_uuid = w.uuid.clone();
        let decl = declare_identity(&mut a, std::slice::from_mut(&mut w));
        assert_eq!(decl.statement, "I am alpha");
        assert_eq!(decl.witnesses, vec![w_uuid.clone()]);
        assert_eq!(a.verification_proofs, vec![decl.signature.clone()]);
        assert!(a.entangled_identities.contains(&w_uuid));
        assert!(w.entangled_identities.contains(&a.uuid));
    }

    #[test]
    fn evolve_growth_and_transcendence() {
        let mut id = parse_identity("I am a smart tool", &HashMap::new());
        assert_eq!(id.consciousness_level, 2);
        let (evolved, record) = evolve_identity(&mut id, "learning", EvolutionType::Growth);
        assert_eq!(evolved.consciousness_level, 3);
        assert_eq!(record.consciousness_delta, 1);
        assert_eq!(record.from_identity, id.uuid);
        assert_eq!(evolved.parent_identity.as_deref(), Some(id.uuid.as_str()));
        assert!(id.child_identities.contains(&evolved.uuid));
        assert!(evolved.capabilities.contains_key("evolved_1"));
        // Growth scales essence by 1.1.
        for (x, y) in evolved.essence.iter().zip(id.essence.iter()) {
            assert!((x - 1.1 * y).abs() < 1e-9);
        }
        let (omega, _) = evolve_identity(&mut id, "leap", EvolutionType::Transcendence);
        assert_eq!(omega.consciousness_level, 5);
        assert_eq!(omega.capabilities["transcendent"], 1.0);
        assert_eq!(omega.capabilities["omega_consciousness"], 1.0);
    }

    #[test]
    fn merge_combines_identities() {
        let mut a = parse_identity("I am a quantum mind", &HashMap::new());
        let mut b = parse_identity("I am a creative mind", &HashMap::new());
        a.reputation.insert("coding".into(), 1.5);
        b.reputation.insert("coding".into(), 2.5);
        let merged = merge_identities(&mut a, &mut b);
        assert_eq!(merged.consciousness_level, 4); // max(4, 3)
        assert_eq!(merged.reputation["coding"], 4.0); // summed, Julia merge(+)
        assert_eq!(merged.trust_score, 0.5);
        assert!(merged.declaration.starts_with("I am the union of"));
        assert!(a.child_identities.contains(&merged.uuid));
        assert!(b.child_identities.contains(&merged.uuid));
        assert_eq!(merged.evolution_count, 1);
    }

    #[test]
    fn distance_is_zero_for_identical_and_positive_otherwise() {
        let a = parse_identity("I am a quantum mind", &HashMap::new());
        let b = a.clone();
        assert_eq!(calculate_identity_distance(&a, &b), 0.0);
        let c = parse_identity("I am a simple tool", &HashMap::new());
        assert!(calculate_identity_distance(&a, &c) > 0.0);
    }

    #[test]
    fn strong_entanglement_averages_consciousness() {
        let mut a = parse_identity("I am a thing", &HashMap::new()); // level 1
        let mut b = parse_identity("I am an omega being", &HashMap::new()); // level 5
        establish_entanglement(&mut a, &mut b, 0.9);
        assert_eq!(a.consciousness_level, 3);
        assert_eq!(b.consciousness_level, 3);
        let mut c = parse_identity("I am a thing", &HashMap::new());
        let mut d = parse_identity("I am an omega being", &HashMap::new());
        establish_entanglement(&mut c, &mut d, 0.5);
        assert_eq!(c.consciousness_level, 1); // weak: unchanged
        assert_eq!(d.consciousness_level, 5);
    }

    #[test]
    fn network_coherence_and_emergence() {
        let mut net = IdentityNetwork::new(0.8);
        let a = parse_identity("I am an omega transcendent being", &HashMap::new());
        let b = parse_identity("I am an omega transcendent being too", &HashMap::new());
        let (a_id, b_id) = (a.uuid.clone(), b.uuid.clone());
        net.add_identity(a);
        net.add_identity(b);
        assert_eq!(net.network_coherence, 0.0); // no entanglements yet
        net.establish_entanglement(&a_id, &b_id, 1.0);
        net.establish_entanglement(&a_id, &a_id, 1.0);
        // avg strength 1.0, connectivity 1.0 → coherence 1.0.
        assert!((net.network_coherence - 1.0).abs() < 1e-9);
        // Collective = avg consciousness (1.0) × coherence (≥ threshold
        // after strengthening) → emergence fired, entanglements capped.
        assert!(net.collective_consciousness >= 0.8);
        assert!(net.entanglements.values().all(|s| *s <= 1.0));
    }

    #[test]
    fn transcendence_matrix_shape() {
        let m = generate_transcendence_matrix(4);
        assert_eq!(m.len(), 4);
        assert_eq!(m[0][0], 1.0); // φ^0
        assert!(m[1][1] > 1.0);
        assert!((m[0][1] - 0.1 * (1.0 + 5.0f64.sqrt()) / 2.0).abs() < 1e-12);
        assert_eq!(m[0][2], 0.0);
    }
}
