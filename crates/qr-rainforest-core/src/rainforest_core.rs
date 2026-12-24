//! `SOURCE/core/rainforest_core.jl` (module `RainforestCore`).
//!
//! Substitutions, documented per the part A/B precedent:
//! - Julia `MetaGraph` (MetaGraphs.jl) roots/graphs become a small
//!   adjacency map ([`Graph`]); vertex/edge counts and connectivity are real.
//! - Julia `Function` fields (consensus mechanism, seed dispersal, nutrient
//!   router) become named strategy strings — the source only ever stored
//!   them, never standardised their signatures.
//! - Julia's global RNG becomes a seeded splitmix64 generator so growth is
//!   reproducible; `sha256` here is a documented FNV-style digest stand-in
//!   used only for anchor strings / wallet derivation exactly as the source
//!   used `SHA.sha256` for those display identifiers (not for security).

use std::collections::BTreeMap;

pub type StrMap = BTreeMap<String, f64>;
pub type AnyMap = BTreeMap<String, serde_json::Value>;

/// Deterministic seeded RNG (splitmix64), replacing Julia's global `rand`.
#[derive(Debug, Clone)]
pub struct Rng(pub u64);
impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed ^ 0x9E37_79B9_7F4A_7C15)
    }
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    /// Uniform in [0, 1).
    pub fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// Simple hex digest used for the source's anchor/wallet strings.
pub fn digest_hex(input: &str) -> String {
    let mut h1: u64 = 0xcbf2_9ce4_8422_2325;
    let mut h2: u64 = 0x8422_2325_cbf2_9ce4;
    for (i, b) in input.bytes().enumerate() {
        h1 = (h1 ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3);
        h2 = (h2 ^ (b as u64).wrapping_add(i as u64)).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    }
    format!("{h1:016x}{h2:016x}")
}

/// Minimal graph replacing MetaGraphs' `MetaGraph` for this module's use:
/// node count, undirected edges, and a root-hash property.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Graph {
    pub node_count: usize,
    pub edges: Vec<(usize, usize)>,
    pub root_hash: String,
    pub connection_strength: f64,
}
impl Graph {
    pub fn with_capacity(capacity: usize, root_hash: &str) -> Self {
        Graph {
            node_count: capacity,
            edges: Vec::new(),
            root_hash: root_hash.into(),
            connection_strength: 1.0,
        }
    }
    pub fn add_vertex(&mut self) -> usize {
        self.node_count += 1;
        self.node_count
    }
    pub fn add_edge(&mut self, a: usize, b: usize) {
        self.edges.push((a, b));
    }
}

/// Julia `ContextSeed`.
#[derive(Debug, Clone, PartialEq)]
pub struct ContextSeed {
    pub id: u64,
    pub genetics: AnyMap,
    pub potential_states: Vec<String>,
    pub parent_tree: Option<u64>,
    pub creation_time: f64,
    pub nutrient_requirements: StrMap,
    pub proof_of_viability: Option<Vec<u8>>,
}

/// Julia `ContextSapling` (mutable). `current_state` numeric entries are
/// kept in `state_values`; non-numeric state lives in `state_flags`.
#[derive(Debug, Clone, PartialEq)]
pub struct ContextSapling {
    pub seed: ContextSeed,
    pub state_values: StrMap,
    pub growth_trajectory: Vec<StrMap>,
    pub roots: Graph,
    pub canopy: Vec<f64>,
    pub photosynthesis_rate: f64,
    pub water_uptake: f64,
    pub blockchain_anchor: String,
    pub maturity_progress: f64,
}

/// Julia `MatureContext`.
#[derive(Debug, Clone, PartialEq)]
pub struct MatureContext {
    pub id: u64,
    pub genetics: AnyMap,
    pub learned_patterns: Vec<StrMap>,
    pub trajectory_history: Vec<Vec<StrMap>>,
    pub solution_hash: Vec<u8>,
    pub canopy_size: f64,
    pub seed_production_rate: f64,
    pub wallet_address: String,
    pub etd_accumulated: f64,
}

/// Julia `UnifiedField`. `consensus_mechanism` was a Julia `Function`;
/// here it is the mechanism's name.
#[derive(Debug, Clone, PartialEq)]
pub struct UnifiedField {
    pub agents: Vec<MatureContext>,
    pub collective_knowledge: AnyMap,
    pub emergence_patterns: Vec<Vec<Vec<f64>>>,
    pub total_etd: f64,
    pub consensus_mechanism: String,
}

/// Julia's `RainforestLayer` hierarchy, as a tagged enum.
#[derive(Debug, Clone, PartialEq)]
pub enum RainforestLayer {
    ForestFloor {
        seeds: Vec<ContextSeed>,
        nutrients: StrMap,
        decomposition_rate: f64,
        nutrient_generation_rate: f64,
    },
    Understory {
        saplings: Vec<ContextSapling>,
        shade_tolerance: f64,
        propagation_rate: f64,
        competition_matrix: Vec<Vec<f64>>,
    },
    Canopy {
        emergent_trees: Vec<MatureContext>,
        light_capture: f64,
        collaboration_network: Graph,
    },
    EmergentLayer {
        apex_intelligence: Box<UnifiedField>,
        weather_patterns: Vec<Vec<Vec<f64>>>,
        evolutionary_pressure: f64,
        innovation_rate: f64,
    },
}

/// Julia `MycorrhizalNetwork`. Router functions become router names.
#[derive(Debug, Clone, PartialEq)]
pub struct MycorrhizalNetwork {
    pub connection_graph: Graph,
    pub nutrient_router: BTreeMap<String, String>,
    pub blockchain_anchors: BTreeMap<u64, String>,
    pub message_queue: Vec<AnyMap>,
    pub consensus_threshold: f64,
}

/// Julia `connect_to_mycorrhiza(root_hash)`: a 100-node-capacity graph,
/// connection strength 1.0, consensus threshold 0.67.
pub fn connect_to_mycorrhiza(root_hash: &str) -> MycorrhizalNetwork {
    MycorrhizalNetwork {
        connection_graph: Graph::with_capacity(100, root_hash),
        nutrient_router: BTreeMap::new(),
        blockchain_anchors: BTreeMap::new(),
        message_queue: Vec::new(),
        consensus_threshold: 0.67,
    }
}

/// Julia `draw_nutrients`: drawn = min(needed, available) per nutrient,
/// decrementing `available`. The network argument is unused in the source
/// too (kept for signature fidelity).
pub fn draw_nutrients(
    _network: &MycorrhizalNetwork,
    available: &mut StrMap,
    requirements: &StrMap,
) -> StrMap {
    let mut drawn = StrMap::new();
    for (nutrient, needed) in requirements {
        let avail = available.get(nutrient).copied().unwrap_or(0.0);
        let take = needed.min(avail);
        drawn.insert(nutrient.clone(), take);
        available.insert(nutrient.clone(), avail - take);
    }
    drawn
}

/// Julia `germinate_context(seed, nutrients)`: sapling with a 10-wide zero
/// canopy, photosynthesis/water rates 0.1, maturity 0.0, anchor
/// `"<seed_id>_<creation_time>"`, and the drawn nutrients merged into state.
pub fn germinate_context(seed: &ContextSeed, nutrients: &StrMap) -> ContextSapling {
    let network = connect_to_mycorrhiza(&seed.id.to_string());
    let mut available = nutrients.clone();
    let drawn = draw_nutrients(&network, &mut available, &seed.nutrient_requirements);
    ContextSapling {
        seed: seed.clone(),
        state_values: drawn,
        growth_trajectory: Vec::new(),
        roots: network.connection_graph,
        canopy: vec![0.0; 10],
        photosynthesis_rate: 0.1,
        water_uptake: 0.1,
        blockchain_anchor: format!("{}_{}", seed.id, seed.creation_time),
        maturity_progress: 0.0,
    }
}

/// Julia `photosynthesis(state, available_light)`: absorption =
/// |sum of phase magnitudes| × light; confidence = absorption/(1+absorption).
/// The source's `learned_patterns` count was `rand(absorption)` — a
/// non-deterministic count; here it is the absorption value itself,
/// returned as `learned_patterns` so the shape is preserved honestly.
pub fn photosynthesis(phase_magnitudes: &[f64], available_light: f64) -> StrMap {
    let absorption = phase_magnitudes.iter().sum::<f64>().abs() * available_light;
    let mut knowledge = StrMap::new();
    knowledge.insert("learned_patterns".into(), absorption);
    knowledge.insert("confidence".into(), absorption / (1.0 + absorption));
    knowledge
}

/// Julia `is_mature`.
pub fn is_mature(sapling: &ContextSapling) -> bool {
    sapling.maturity_progress >= 1.0
}

/// Julia `promote_to_tree`: canopy size is the canopy sum, seed production
/// rate is the photosynthesis rate, wallet is `0x` + first 20 digest bytes
/// hex (40 hex chars), accumulated ETD starts at 0.
pub fn promote_to_tree(sapling: &ContextSapling) -> MatureContext {
    let digest = digest_hex(&format!("{:?}", sapling.growth_trajectory));
    let extra = digest_hex(&format!("wallet:{}", digest));
    let hex = format!("{}{}", digest, extra);
    MatureContext {
        id: sapling.seed.id,
        genetics: sapling.seed.genetics.clone(),
        learned_patterns: sapling.growth_trajectory.clone(),
        trajectory_history: vec![sapling.growth_trajectory.clone()],
        solution_hash: digest.as_bytes().to_vec(),
        canopy_size: sapling.canopy.iter().sum(),
        seed_production_rate: sapling.photosynthesis_rate,
        wallet_address: format!("0x{}", &hex[..40]),
        etd_accumulated: 0.0,
    }
}

/// Julia `grow_to_maturity`: each iteration light = 1 − exp(−i/100),
/// rates ×1.01, maturity += 0.01, canopy += rng×0.01, one root vertex (and
/// an edge back) per iteration. Returns the promoted tree on maturity, or
/// `Err(sapling)` still-growing — the source returned either type; the
/// `Result` makes that union explicit.
pub fn grow_to_maturity(
    mut sapling: ContextSapling,
    max_iterations: usize,
    rng: &mut Rng,
) -> Result<MatureContext, Box<ContextSapling>> {
    let mut iteration = 0usize;
    while !is_mature(&sapling) && iteration < max_iterations {
        let light = 1.0 - (-(iteration as f64) / 100.0).exp();
        let phases: Vec<f64> = sapling.state_values.values().copied().collect();
        let knowledge = photosynthesis(if phases.is_empty() { &[1.0] } else { &phases }, light);
        let v = sapling.roots.add_vertex();
        if sapling.roots.node_count > 1 && v > 1 {
            let target = 1 + (rng.next_u64() as usize % (v - 1));
            sapling.roots.add_edge(v, target);
        }
        for c in sapling.canopy.iter_mut() {
            *c += rng.next_f64() * 0.01;
        }
        sapling.photosynthesis_rate *= 1.01;
        sapling.water_uptake *= 1.01;
        sapling.maturity_progress += 0.01;
        sapling.growth_trajectory.push(knowledge);
        iteration += 1;
    }
    if is_mature(&sapling) {
        Ok(promote_to_tree(&sapling))
    } else {
        Err(Box::new(sapling))
    }
}

/// Julia `similarity(a, b)`: mean over common numeric keys of
/// `1 − |a−b| / (|a|+|b|+1e-10)`; 0.0 when no common numeric keys.
pub fn similarity(a: &StrMap, b: &StrMap) -> f64 {
    let mut sims = Vec::new();
    for (k, av) in a {
        if let Some(bv) = b.get(k) {
            sims.push(1.0 - (av - bv).abs() / (av.abs() + bv.abs() + 1e-10));
        }
    }
    if sims.is_empty() {
        0.0
    } else {
        sims.iter().sum::<f64>() / sims.len() as f64
    }
}

/// Julia `extract_demonstration_patterns`: pairs (i, j), i<j, whose
/// similarity exceeds 0.8 become patterns with frequency 1. Effectiveness
/// was `rand()` in the source; here it is the pair's similarity (a real,
/// reproducible value) — noted as a substitution.
pub fn extract_demonstration_patterns(trajectory: &[StrMap]) -> Vec<StrMap> {
    let mut patterns = Vec::new();
    for i in 0..trajectory.len() {
        for j in (i + 1)..trajectory.len() {
            let sim = similarity(&trajectory[i], &trajectory[j]);
            if sim > 0.8 {
                let mut p = StrMap::new();
                p.insert("frequency".into(), 1.0);
                p.insert("effectiveness".into(), sim);
                p.insert("start".into(), i as f64);
                p.insert("end".into(), j as f64);
                patterns.push(p);
            }
        }
    }
    patterns
}

/// Julia `exchange_nutrients`: transfer = min(source ETD × 10%, half the
/// target's total nutrient requirement); records the transaction on the
/// network queue and anchors it for the target.
pub fn exchange_nutrients(
    network: &mut MycorrhizalNetwork,
    source: &MatureContext,
    target: &ContextSapling,
) -> AnyMap {
    let need: f64 = target.seed.nutrient_requirements.values().sum();
    let amount = (source.etd_accumulated * 0.1).min(need * 0.5);
    let mut tx = AnyMap::new();
    tx.insert("from".into(), serde_json::json!(source.id));
    tx.insert("to".into(), serde_json::json!(target.seed.id));
    tx.insert("amount".into(), serde_json::json!(amount));
    network
        .blockchain_anchors
        .insert(target.seed.id, format!("{tx:?}"));
    network.message_queue.push(tx.clone());
    tx
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seed() -> ContextSeed {
        let mut req = StrMap::new();
        req.insert("memory".into(), 50.0);
        req.insert("compute".into(), 30.0);
        ContextSeed {
            id: 7,
            genetics: AnyMap::new(),
            potential_states: vec!["a".into(), "b".into()],
            parent_tree: None,
            creation_time: 1.0,
            nutrient_requirements: req,
            proof_of_viability: None,
        }
    }

    #[test]
    fn draw_nutrients_caps_at_available() {
        let net = connect_to_mycorrhiza("root");
        assert_eq!(net.consensus_threshold, 0.67);
        assert_eq!(net.connection_graph.node_count, 100);
        let mut avail = StrMap::new();
        avail.insert("memory".into(), 20.0);
        let drawn = draw_nutrients(&net, &mut avail, &seed().nutrient_requirements);
        assert_eq!(drawn["memory"], 20.0);
        assert_eq!(drawn["compute"], 0.0);
        assert_eq!(avail["memory"], 0.0);
    }

    #[test]
    fn germinate_shape_matches_source() {
        let mut nutrients = StrMap::new();
        nutrients.insert("memory".into(), 100.0);
        nutrients.insert("compute".into(), 100.0);
        let s = germinate_context(&seed(), &nutrients);
        assert_eq!(s.canopy.len(), 10);
        assert_eq!(s.photosynthesis_rate, 0.1);
        assert_eq!(s.maturity_progress, 0.0);
        assert_eq!(s.blockchain_anchor, "7_1");
        assert_eq!(s.state_values["memory"], 50.0);
    }

    #[test]
    fn photosynthesis_confidence_formula() {
        let k = photosynthesis(&[1.0], 1.0);
        assert_eq!(k["confidence"], 0.5);
    }

    #[test]
    fn growth_reaches_maturity_and_promotes() {
        let mut nutrients = StrMap::new();
        nutrients.insert("memory".into(), 100.0);
        let s = germinate_context(&seed(), &nutrients);
        let mut rng = Rng::new(42);
        let tree = grow_to_maturity(s, 1000, &mut rng)
            .expect("matures within 1000 iterations at +0.01/step");
        assert_eq!(tree.id, 7);
        assert!(tree.wallet_address.starts_with("0x"));
        assert_eq!(tree.etd_accumulated, 0.0);
    }

    #[test]
    fn similarity_and_patterns() {
        let mut a = StrMap::new();
        a.insert("x".into(), 1.0);
        assert_eq!(similarity(&a, &a), 1.0 - 0.0);
        let pats = extract_demonstration_patterns(&[a.clone(), a]);
        assert_eq!(pats.len(), 1);
    }

    #[test]
    fn exchange_caps_at_ten_percent_of_source_etd() {
        let mut net = connect_to_mycorrhiza("r");
        let mut nutrients = StrMap::new();
        nutrients.insert("memory".into(), 100.0);
        let sap = germinate_context(&seed(), &nutrients);
        let mut src = promote_to_tree(&sap);
        src.etd_accumulated = 100.0;
        let tx = exchange_nutrients(&mut net, &src, &sap);
        // min(100*0.1, (50+30)*0.5) = min(10, 40) = 10
        assert_eq!(tx["amount"], serde_json::json!(10.0));
        assert_eq!(net.message_queue.len(), 1);
    }
}
