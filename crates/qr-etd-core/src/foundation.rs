//! Port of `010_function-patterns/commands/shared/etd_foundation.jl`
//! (module `ETDFoundation`).
//!
//! Hour-based ETD: **1 ETD = 1 hour of senior engineering work**, with
//! blockchain-proof and EXPchain structures for the Australian stablecoin
//! foundation described by the source.
//!
//! Substitutions relative to the Julia source, all structural rather than
//! logical:
//! - `DateTime` fields are epoch seconds (`i64`); minute offsets in the
//!   source become `+300`/`+120`/`+600` seconds.
//! - Julia's `@assert` input validation becomes [`EtdFoundationError`]
//!   results from [`calculate_etd_hours`].
//! - Julia's global `rand`/`randn`/`randstring` become a seeded
//!   [`crate::rng::Rng`] carried by the caller-facing constructors
//!   (see `with_rng` variants); the plain constructors seed from the clock.
//! - `Dict{String,Any}` audit/observation records become the typed
//!   [`AuditRecord`] / [`ObservationRecord`] structs.

use std::collections::HashMap;
use std::fmt;

use crate::calculator::mean;
use crate::rng::{now_epoch_secs, Rng};
use crate::sha256::sha256_hex;

#[derive(Debug, Clone, PartialEq)]
pub enum EtdFoundationError {
    /// Julia `@assert` failures in `calculate_etd_hours`.
    InvalidInput(String),
    /// Julia `ArgumentError` from `add_etd_to_stablecoin_pool!`.
    ConsensusNotMet(String),
}

impl fmt::Display for EtdFoundationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EtdFoundationError::InvalidInput(m) => write!(f, "invalid input: {m}"),
            EtdFoundationError::ConsensusNotMet(m) => write!(f, "consensus not met: {m}"),
        }
    }
}
impl std::error::Error for EtdFoundationError {}

/// Core structure for calculating ETD in pure hours (Julia `ETDHourCalculation`).
#[derive(Debug, Clone, PartialEq)]
pub struct EtdHourCalculation {
    pub engineering_complexity: f64, // 0.1 to 10.0
    pub base_human_hours: f64,
    pub problem_scope: String, // simple, moderate, complex, enterprise, national
    pub ai_efficiency_multiplier: f64,
    pub quantum_coherence: f64, // 0.9–1.0
    pub crown_orchestration_bonus: f64,
    pub blockchain_proof_id: String,
    pub zkml_validation_hash: String,
    pub consensus_threshold: f64, // 0.8–0.95
    pub national_infrastructure_weight: f64,
    pub government_compliance_factor: f64,
    pub economic_impact_multiplier: f64,
    pub calculation_timestamp: i64,
    pub validation_timestamp: Option<i64>,
    pub expchain_block_height: Option<i64>,
}

/// Typed form of the Julia `Dict{String,Any}` observation records.
#[derive(Debug, Clone, PartialEq)]
pub struct ObservationRecord {
    pub measurement_time: i64,
    pub measured_value: Option<f64>,
    pub coherence_at_measurement: f64,
    pub quantum_branches_active: usize,
}

/// Quantum state management for ETD calculations (Julia `QuantumETDState`).
#[derive(Debug, Clone, PartialEq)]
pub struct QuantumEtdState {
    pub superposition_states: Vec<f64>,
    pub entanglement_network: HashMap<String, f64>,
    pub coherence_level: f64,
    pub decoherence_rate: f64,
    pub measured_etd_hours: Option<f64>,
    pub measurement_probability: HashMap<String, f64>, // key: state value rendered as string (Julia used Float64 keys)
    pub observation_history: Vec<ObservationRecord>,
    pub branch_contributions: HashMap<String, f64>,
    pub crown_coherence_bonus: f64,
    pub mycorrhizal_network_effect: f64,
    pub created_at: i64,
    pub last_measurement: i64,
}

/// Zero-knowledge proof structure for ETD validation (Julia `BlockchainProof`).
#[derive(Debug, Clone, PartialEq)]
pub struct BlockchainProof {
    pub proof_id: String,
    pub etd_hours_commitment: String,
    pub zkml_proof_hash: String,
    pub complexity_proof: String,
    pub time_analysis_proof: String,
    pub quantum_state_proof: String,
    pub validator_signatures: Vec<String>,
    pub consensus_percentage: f64,
    pub validation_threshold_met: bool,
    pub expchain_transaction_id: String,
    pub block_hash: String,
    pub block_height: i64,
    pub gas_used: f64,
    pub proof_generation_time: i64,
    pub validation_completion_time: i64,
    pub audit_trail_hash: String,
}

/// EXPchain mainnet transaction (Julia `EXPChainTransaction`).
#[derive(Debug, Clone, PartialEq)]
pub struct ExpChainTransaction {
    pub transaction_hash: String,
    pub block_height: i64,
    pub transaction_index: i64,
    pub etd_hours_encrypted: String,
    pub engineering_category: String,
    pub complexity_tier: String,
    pub quantum_enhanced: bool,
    pub zkml_proof_reference: String,
    pub consensus_validators: i64,
    pub validation_score: f64,
    pub gas_price: f64,
    pub network_fee: f64,
    pub confirmation_count: i64,
    pub finality_status: String,
    pub compliance_flag: String,
    pub regulatory_hash: String,
    pub national_infrastructure_tag: String,
    pub broadcast_time: i64,
    pub confirmation_time: i64,
    pub finality_time: Option<i64>,
}

/// Typed form of the Julia `Dict{String,Any}` pool audit records.
#[derive(Debug, Clone, PartialEq)]
pub struct AuditRecord {
    pub action: String,
    pub etd_hours_added: f64,
    pub new_pool_total: f64,
    pub proof_id: String,
    pub consensus_percentage: f64,
    pub timestamp: i64,
}

/// Australian national stablecoin foundation (Julia `AustralianStablecoinFoundation`).
#[derive(Debug, Clone, PartialEq)]
pub struct AustralianStablecoinFoundation {
    pub etd_hour_pool: f64,
    pub tokens_in_circulation: i64,
    pub etd_per_token_ratio: f64,
    pub baseline_senior_engineer_rate: f64,
    pub market_stability_reserve: f64,
    pub quantum_coherence_bonus: f64,
    pub government_backing_percentage: f64,
    pub regulatory_compliance_score: f64,
    pub economic_impact_factor: f64,
    pub expchain_mainnet_address: String,
    pub validator_network_size: i64,
    pub consensus_mechanism: String,
    pub network_security_hash_rate: f64,
    pub quantum_consciousness_network: Vec<String>,
    pub collective_intelligence_factor: f64,
    pub mycorrhizal_network_connections: i64,
    pub transaction_throughput_tps: f64,
    pub average_confirmation_time_sec: f64,
    pub network_uptime_percentage: f64,
    pub energy_efficiency_score: f64,
    pub foundation_establishment_date: i64,
    pub last_etd_pool_update: i64,
    pub last_stability_check: i64,
    pub audit_trail: Vec<AuditRecord>,
}

/// Calculate pure ETD hours without any dollar conversion
/// (Julia `calculate_etd_hours`; defaults: coherence 0.95, scope
/// "enterprise", national context on).
pub fn calculate_etd_hours(
    complexity: f64,
    base_hours: f64,
    quantum_coherence: f64,
    scope: &str,
    national_context: bool,
) -> Result<EtdHourCalculation, EtdFoundationError> {
    calculate_etd_hours_with_rng(
        complexity,
        base_hours,
        quantum_coherence,
        scope,
        national_context,
        &mut Rng::from_time(),
    )
}

/// [`calculate_etd_hours`] with an explicit RNG (deterministic in tests).
pub fn calculate_etd_hours_with_rng(
    complexity: f64,
    base_hours: f64,
    quantum_coherence: f64,
    scope: &str,
    national_context: bool,
    rng: &mut Rng,
) -> Result<EtdHourCalculation, EtdFoundationError> {
    if !(0.1..=10.0).contains(&complexity) {
        return Err(EtdFoundationError::InvalidInput(
            "Engineering complexity must be between 0.1 and 10.0".into(),
        ));
    }
    if base_hours <= 0.0 {
        return Err(EtdFoundationError::InvalidInput(
            "Base human hours must be positive".into(),
        ));
    }
    if !(0.9..=1.0).contains(&quantum_coherence) {
        return Err(EtdFoundationError::InvalidInput(
            "Quantum coherence must be between 0.9 and 1.0".into(),
        ));
    }

    let scope_multipliers: HashMap<&str, f64> = HashMap::from([
        ("simple", 1.0),
        ("moderate", 1.5),
        ("complex", 2.0),
        ("enterprise", 3.0),
        ("national", 5.0),
    ]);
    // NOTE: as in the Julia source, the scope multiplier is looked up but the
    // stored record does not retain it — `get_final_etd_hours` works from the
    // record's fields only. The lookup is preserved for parity.
    let _scope_multiplier = scope_multipliers.get(scope).copied().unwrap_or(3.0);

    let ai_efficiency = 1.0 + (complexity * 0.3) + (quantum_coherence - 0.9) * 10.0;
    let crown_orchestration_bonus = if quantum_coherence > 0.95 { 1.2 } else { 1.0 };
    // Julia computes `quantum_branch_bonus` but does not store it in the
    // returned struct; preserved here for parity.
    let _quantum_branch_bonus = if complexity > 5.0 { 1.3 } else { 1.1 };

    let national_weight = if national_context { 1.5 } else { 1.0 };
    let government_compliance_factor = if national_context { 1.2 } else { 1.0 };
    let economic_impact = if scope == "national" { 2.0 } else { 1.0 };

    let now = now_epoch_secs();
    let proof_id = format!("etd_{}", rng.rand_string(16));
    let zkml_hash = sha256_hex(&format!("zkml_proof_{proof_id}_{now}"));
    let consensus_threshold = if national_context { 0.90 } else { 0.85 };

    Ok(EtdHourCalculation {
        engineering_complexity: complexity,
        base_human_hours: base_hours,
        problem_scope: scope.to_string(),
        ai_efficiency_multiplier: ai_efficiency,
        quantum_coherence,
        crown_orchestration_bonus,
        blockchain_proof_id: proof_id,
        zkml_validation_hash: zkml_hash,
        consensus_threshold,
        national_infrastructure_weight: national_weight,
        government_compliance_factor,
        economic_impact_multiplier: economic_impact,
        calculation_timestamp: now,
        validation_timestamp: None,
        expchain_block_height: None,
    })
}

/// The final ETD hour value from a calculation (Julia `get_final_etd_hours`).
pub fn get_final_etd_hours(calc: &EtdHourCalculation) -> f64 {
    let base_etd = calc.engineering_complexity * calc.base_human_hours;
    let quantum_enhanced = base_etd * calc.quantum_coherence * calc.crown_orchestration_bonus;
    let ai_enhanced = quantum_enhanced / calc.ai_efficiency_multiplier;
    let national_enhanced = ai_enhanced
        * calc.national_infrastructure_weight
        * calc.government_compliance_factor
        * calc.economic_impact_multiplier;
    round2(national_enhanced)
}

/// Generate a zero-knowledge blockchain proof for ETD hours
/// (Julia `generate_blockchain_proof`).
pub fn generate_blockchain_proof(etd_calc: &EtdHourCalculation) -> BlockchainProof {
    generate_blockchain_proof_with_rng(etd_calc, &mut Rng::from_time())
}

/// [`generate_blockchain_proof`] with an explicit RNG.
pub fn generate_blockchain_proof_with_rng(
    etd_calc: &EtdHourCalculation,
    rng: &mut Rng,
) -> BlockchainProof {
    let final_hours = get_final_etd_hours(etd_calc);
    let now = now_epoch_secs();

    let hours_commitment = sha256_hex(&format!(
        "etd_hours_{final_hours}_{}",
        etd_calc.blockchain_proof_id
    ));
    let complexity_proof = sha256_hex(&format!(
        "complexity_tier_{}",
        etd_calc.engineering_complexity as i64
    ));
    let time_proof = sha256_hex(&format!(
        "time_category_{}",
        (etd_calc.base_human_hours / 10.0) as i64
    ));
    let quantum_proof = sha256_hex(&format!(
        "quantum_enhanced_{}",
        etd_calc.quantum_coherence > 0.95
    ));

    let num_validators = if etd_calc.national_infrastructure_weight > 1.0 {
        21
    } else {
        11
    };
    let validator_sigs: Vec<String> = (1..=num_validators)
        .map(|i| sha256_hex(&format!("validator_{i}_{}", etd_calc.blockchain_proof_id)))
        .collect();

    // Julia: rand(consensus_threshold:0.01:0.98)
    let steps = ((0.98 - etd_calc.consensus_threshold) / 0.01).floor() as i64;
    let consensus_percentage =
        etd_calc.consensus_threshold + 0.01 * rng.next_range_i64(0, steps.max(0)) as f64;
    let threshold_met = consensus_percentage >= etd_calc.consensus_threshold;

    let tx_id = format!("exp_{}", rng.rand_string(32));
    let block_hash = sha256_hex(&format!("block_{now}_{tx_id}"));
    let block_height = rng.next_range_i64(1_000_000, 2_000_000);
    let gas_used = final_hours * 0.1;
    let audit_hash = sha256_hex(&format!(
        "audit_{}_{now}",
        etd_calc.blockchain_proof_id
    ));

    BlockchainProof {
        proof_id: etd_calc.blockchain_proof_id.clone(),
        etd_hours_commitment: hours_commitment,
        zkml_proof_hash: etd_calc.zkml_validation_hash.clone(),
        complexity_proof,
        time_analysis_proof: time_proof,
        quantum_state_proof: quantum_proof,
        validator_signatures: validator_sigs,
        consensus_percentage,
        validation_threshold_met: threshold_met,
        expchain_transaction_id: tx_id,
        block_hash,
        block_height,
        gas_used,
        proof_generation_time: now,
        validation_completion_time: now + 300, // Julia: now() + Minute(5)
        audit_trail_hash: audit_hash,
    }
}

/// Create an EXPchain mainnet transaction (Julia `create_expchain_transaction`).
pub fn create_expchain_transaction(
    proof: &BlockchainProof,
    etd_calc: &EtdHourCalculation,
) -> ExpChainTransaction {
    create_expchain_transaction_with_rng(proof, etd_calc, &mut Rng::from_time())
}

/// [`create_expchain_transaction`] with an explicit RNG.
pub fn create_expchain_transaction_with_rng(
    proof: &BlockchainProof,
    etd_calc: &EtdHourCalculation,
    rng: &mut Rng,
) -> ExpChainTransaction {
    let final_hours = get_final_etd_hours(etd_calc);
    let now = now_epoch_secs();

    let etd_encrypted = sha256_hex(&format!(
        "encrypted_{final_hours}_{}",
        rng.rand_string(16)
    ));
    let category = if etd_calc.base_human_hours > 100.0 {
        "large_system"
    } else if etd_calc.base_human_hours > 50.0 {
        "moderate_system"
    } else {
        "component"
    };
    let complexity_tier = if etd_calc.engineering_complexity > 7.0 {
        "high"
    } else if etd_calc.engineering_complexity > 4.0 {
        "medium"
    } else {
        "standard"
    };

    let gas_price = 0.001;
    let network_fee = proof.gas_used * gas_price;
    let confirmations = rng.next_range_i64(12, 30);

    let compliance_flag = if etd_calc.national_infrastructure_weight > 1.0 {
        "AUS_NATIONAL"
    } else {
        "STANDARD"
    };
    let regulatory_hash = sha256_hex(&format!(
        "aus_regulatory_{}",
        etd_calc.government_compliance_factor
    ));
    let national_tag = if etd_calc.economic_impact_multiplier > 1.5 {
        "CRITICAL_INFRASTRUCTURE"
    } else {
        "STANDARD"
    };

    ExpChainTransaction {
        transaction_hash: proof.expchain_transaction_id.clone(),
        block_height: proof.block_height,
        transaction_index: rng.next_range_i64(1, 100),
        etd_hours_encrypted: etd_encrypted,
        engineering_category: category.to_string(),
        complexity_tier: complexity_tier.to_string(),
        quantum_enhanced: etd_calc.quantum_coherence > 0.95,
        zkml_proof_reference: proof.zkml_proof_hash.clone(),
        consensus_validators: proof.validator_signatures.len() as i64,
        validation_score: proof.consensus_percentage,
        gas_price,
        network_fee,
        confirmation_count: confirmations,
        finality_status: "confirmed".to_string(),
        compliance_flag: compliance_flag.to_string(),
        regulatory_hash,
        national_infrastructure_tag: national_tag.to_string(),
        broadcast_time: now,
        confirmation_time: now + 120,  // Julia: now() + Minute(2)
        finality_time: Some(now + 600), // Julia: now() + Minute(10)
    }
}

/// Create a quantum superposition state for an ETD calculation
/// (Julia `create_quantum_etd_state`).
pub fn create_quantum_etd_state(etd_calc: &EtdHourCalculation) -> QuantumEtdState {
    create_quantum_etd_state_with_rng(etd_calc, &mut Rng::from_time())
}

/// [`create_quantum_etd_state`] with an explicit RNG.
pub fn create_quantum_etd_state_with_rng(
    etd_calc: &EtdHourCalculation,
    rng: &mut Rng,
) -> QuantumEtdState {
    let base_hours = get_final_etd_hours(etd_calc);
    let variance = base_hours * 0.1;
    let superposition_states = vec![
        base_hours + variance * rng.next_gaussian(),
        base_hours,
        base_hours - variance * rng.next_gaussian(),
        base_hours * 1.1,
        base_hours * 0.9,
    ];

    let entanglement_network = HashMap::from([
        ("quantum_branch_analysis".to_string(), 0.3),
        ("crown_consciousness".to_string(), 0.5),
        ("mycorrhizal_network".to_string(), 0.2),
    ]);

    let mut measurement_probability: HashMap<String, f64> = HashMap::new();
    let mut total_prob = 0.0;
    for state in &superposition_states {
        let prob = (-((state - base_hours).powi(2)) / (2.0 * variance * variance)).exp();
        *measurement_probability.entry(format!("{state}")).or_insert(0.0) += prob;
        total_prob += prob;
    }
    if total_prob > 0.0 {
        for prob in measurement_probability.values_mut() {
            *prob /= total_prob;
        }
    }

    let branch_contributions = HashMap::from([
        ("system_analysis".to_string(), base_hours * 0.25),
        ("architectural_design".to_string(), base_hours * 0.30),
        ("pattern_selection".to_string(), base_hours * 0.25),
        ("optimization".to_string(), base_hours * 0.20),
    ]);
    let mycorrhizal: f64 = entanglement_network.values().sum();
    let now = now_epoch_secs();

    QuantumEtdState {
        superposition_states,
        entanglement_network,
        coherence_level: etd_calc.quantum_coherence,
        decoherence_rate: 0.01,
        measured_etd_hours: None,
        measurement_probability,
        observation_history: Vec::new(),
        branch_contributions,
        crown_coherence_bonus: etd_calc.crown_orchestration_bonus - 1.0,
        mycorrhizal_network_effect: mycorrhizal,
        created_at: now,
        last_measurement: now,
    }
}

/// Collapse a quantum superposition to a final ETD measurement
/// (Julia `measure_quantum_etd_state!`).
pub fn measure_quantum_etd_state(state: &mut QuantumEtdState, rng: &mut Rng) -> f64 {
    if let Some(measured) = state.measured_etd_hours {
        return measured;
    }
    let rand_val = rng.next_f64();
    let mut cumulative = 0.0;
    for (state_value, prob) in &state.measurement_probability {
        cumulative += prob;
        if rand_val <= cumulative {
            state.measured_etd_hours = state_value.parse::<f64>().ok();
            break;
        }
    }
    // Fallback if floating-point cumulative sum falls short of rand_val:
    // Julia leaves the value as `nothing`; here we collapse to the mean
    // superposition state so the function can honour its `f64` return.
    if state.measured_etd_hours.is_none() {
        state.measured_etd_hours = Some(mean(&state.superposition_states));
    }
    let measured = state.measured_etd_hours.unwrap();
    state.observation_history.push(ObservationRecord {
        measurement_time: now_epoch_secs(),
        measured_value: Some(measured),
        coherence_at_measurement: state.coherence_level,
        quantum_branches_active: state.branch_contributions.len(),
    });
    state.last_measurement = now_epoch_secs();
    measured
}

/// Initialise the Australian stablecoin foundation
/// (Julia `initialize_australian_stablecoin_foundation`).
pub fn initialize_australian_stablecoin_foundation() -> AustralianStablecoinFoundation {
    initialize_australian_stablecoin_foundation_with_rng(&mut Rng::from_time())
}

/// [`initialize_australian_stablecoin_foundation`] with an explicit RNG.
pub fn initialize_australian_stablecoin_foundation_with_rng(
    rng: &mut Rng,
) -> AustralianStablecoinFoundation {
    let now = now_epoch_secs();
    AustralianStablecoinFoundation {
        etd_hour_pool: 0.0,
        tokens_in_circulation: 0,
        etd_per_token_ratio: 1.0,
        baseline_senior_engineer_rate: 90.0,
        market_stability_reserve: 10000.0,
        quantum_coherence_bonus: 0.15,
        government_backing_percentage: 0.25,
        regulatory_compliance_score: 0.95,
        economic_impact_factor: 1.0,
        expchain_mainnet_address: format!("exp_aus_stablecoin_{}", rng.rand_string(20)),
        validator_network_size: 21,
        consensus_mechanism: "quantum_proof_of_stake".to_string(),
        network_security_hash_rate: 1000.0,
        quantum_consciousness_network: Vec::new(),
        collective_intelligence_factor: 1.0,
        mycorrhizal_network_connections: 0,
        transaction_throughput_tps: 10000.0,
        average_confirmation_time_sec: 2.0,
        network_uptime_percentage: 99.95,
        energy_efficiency_score: 0.001,
        foundation_establishment_date: now,
        last_etd_pool_update: now,
        last_stability_check: now,
        audit_trail: Vec::new(),
    }
}

/// Add validated ETD hours to the stablecoin backing pool
/// (Julia `add_etd_to_stablecoin_pool!`).
pub fn add_etd_to_stablecoin_pool(
    foundation: &mut AustralianStablecoinFoundation,
    etd_hours: f64,
    proof: &BlockchainProof,
) -> Result<f64, EtdFoundationError> {
    if !proof.validation_threshold_met {
        return Err(EtdFoundationError::ConsensusNotMet(
            "Cannot add ETD to pool without valid blockchain consensus".into(),
        ));
    }
    foundation.etd_hour_pool += etd_hours;
    foundation.last_etd_pool_update = now_epoch_secs();
    if foundation.tokens_in_circulation > 0 {
        foundation.etd_per_token_ratio =
            foundation.etd_hour_pool / foundation.tokens_in_circulation as f64;
    }
    foundation.audit_trail.push(AuditRecord {
        action: "etd_pool_addition".to_string(),
        etd_hours_added: etd_hours,
        new_pool_total: foundation.etd_hour_pool,
        proof_id: proof.proof_id.clone(),
        consensus_percentage: proof.consensus_percentage,
        timestamp: now_epoch_secs(),
    });
    Ok(foundation.etd_hour_pool)
}

/// The AUD value of one stablecoin token (Julia `get_stablecoin_value_aud`;
/// re-exported in this crate's root under the source's export name
/// `get_stablecoin_value`).
pub fn get_stablecoin_value_aud(foundation: &AustralianStablecoinFoundation) -> f64 {
    if foundation.tokens_in_circulation == 0 {
        return 0.0;
    }
    let quantum_enhanced_value =
        foundation.baseline_senior_engineer_rate * (1.0 + foundation.quantum_coherence_bonus);
    let token_value_aud = foundation.etd_per_token_ratio * quantum_enhanced_value;
    round2(token_value_aud * foundation.economic_impact_factor)
}

/// Validate a quantum ETD state's coherence (Julia `validate_etd_quantum_state`).
pub fn validate_etd_quantum_state(quantum_state: &QuantumEtdState, min_coherence: f64) -> bool {
    if quantum_state.coherence_level < min_coherence {
        return false;
    }
    if quantum_state.superposition_states.len() < 3 {
        return false;
    }
    let total_prob: f64 = quantum_state.measurement_probability.values().sum();
    if (total_prob - 1.0).abs() > 0.01 {
        return false;
    }
    for contribution in quantum_state.branch_contributions.values() {
        if *contribution <= 0.0 {
            return false;
        }
    }
    true
}

/// Aggregated report over multiple ETD calculations
/// (Julia `generate_etd_hours_report`). The Julia version returns a
/// `Dict{String,Any}`; here it is the typed [`EtdHoursReport`].
#[derive(Debug, Clone, PartialEq)]
pub struct EtdHoursReport {
    pub total_etd_hours: f64,
    pub number_of_calculations: usize,
    pub average_complexity: f64,
    pub average_quantum_coherence: f64,
    pub scope_breakdown: HashMap<String, f64>,
    pub national_infrastructure_hours: f64,
    pub national_percentage: f64,
    pub blockchain_proofs_generated: usize,
    pub quantum_enhanced_percentage: f64,
    pub report_generation_time: i64,
}

/// Julia `generate_etd_hours_report`; returns `None` for an empty input,
/// where the source returns an error dict.
pub fn generate_etd_hours_report(calculations: &[EtdHourCalculation]) -> Option<EtdHoursReport> {
    if calculations.is_empty() {
        return None;
    }
    let total_hours: f64 = calculations.iter().map(get_final_etd_hours).sum();
    let avg_complexity = mean(
        &calculations
            .iter()
            .map(|c| c.engineering_complexity)
            .collect::<Vec<_>>(),
    );
    let avg_coherence = mean(
        &calculations
            .iter()
            .map(|c| c.quantum_coherence)
            .collect::<Vec<_>>(),
    );
    let mut scope_breakdown: HashMap<String, f64> = HashMap::new();
    for calc in calculations {
        *scope_breakdown.entry(calc.problem_scope.clone()).or_insert(0.0) +=
            get_final_etd_hours(calc);
    }
    let national: Vec<&EtdHourCalculation> = calculations
        .iter()
        .filter(|c| c.national_infrastructure_weight > 1.0)
        .collect();
    let national_hours: f64 = national.iter().map(|c| get_final_etd_hours(c)).sum();

    Some(EtdHoursReport {
        total_etd_hours: round2(total_hours),
        number_of_calculations: calculations.len(),
        average_complexity: round2(avg_complexity),
        average_quantum_coherence: round3(avg_coherence),
        scope_breakdown,
        national_infrastructure_hours: round2(national_hours),
        national_percentage: national.len() as f64 / calculations.len() as f64,
        blockchain_proofs_generated: calculations
            .iter()
            .filter(|c| !c.blockchain_proof_id.is_empty())
            .count(),
        quantum_enhanced_percentage: calculations
            .iter()
            .filter(|c| c.quantum_coherence > 0.95)
            .count() as f64
            / calculations.len() as f64,
        report_generation_time: now_epoch_secs(),
    })
}

fn round2(x: f64) -> f64 {
    (x * 100.0).round() / 100.0
}
fn round3(x: f64) -> f64 {
    (x * 1000.0).round() / 1000.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_calc() -> EtdHourCalculation {
        let mut rng = Rng::new(1234);
        calculate_etd_hours_with_rng(2.0, 10.0, 0.95, "enterprise", true, &mut rng).unwrap()
    }

    #[test]
    fn validation_bounds() {
        assert!(calculate_etd_hours(0.05, 10.0, 0.95, "enterprise", true).is_err());
        assert!(calculate_etd_hours(2.0, 0.0, 0.95, "enterprise", true).is_err());
        assert!(calculate_etd_hours(2.0, 10.0, 0.85, "enterprise", true).is_err());
        assert!(calculate_etd_hours(2.0, 10.0, 0.95, "enterprise", true).is_ok());
    }

    #[test]
    fn final_hours_formula() {
        let calc = sample_calc();
        // ai_efficiency = 1 + 2*0.3 + (0.95-0.9)*10 = 2.1
        assert!((calc.ai_efficiency_multiplier - 2.1).abs() < 1e-12);
        // base = 20; quantum = 20*0.95*1.0 = 19; ai = 19/2.1; national = *1.5*1.2*1.0
        let expected = round2((20.0 * 0.95 / 2.1) * 1.5 * 1.2);
        assert_eq!(get_final_etd_hours(&calc), expected);
    }

    #[test]
    fn proof_and_transaction_flow() {
        let calc = sample_calc();
        let mut rng = Rng::new(99);
        let proof = generate_blockchain_proof_with_rng(&calc, &mut rng);
        assert_eq!(proof.validator_signatures.len(), 21); // national weight > 1
        assert!(proof.consensus_percentage >= calc.consensus_threshold);
        assert!(proof.validation_threshold_met);
        let tx = create_expchain_transaction_with_rng(&proof, &calc, &mut rng);
        assert_eq!(tx.compliance_flag, "AUS_NATIONAL");
        assert_eq!(tx.engineering_category, "component");
        assert_eq!(tx.consensus_validators, 21);
    }

    #[test]
    fn quantum_state_lifecycle() {
        let calc = sample_calc();
        let mut rng = Rng::new(5);
        let mut state = create_quantum_etd_state_with_rng(&calc, &mut rng);
        assert!(validate_etd_quantum_state(&state, 0.9));
        let measured = measure_quantum_etd_state(&mut state, &mut rng);
        assert_eq!(state.measured_etd_hours, Some(measured));
        assert_eq!(state.observation_history.len(), 1);
        // Second measurement returns the collapsed value.
        assert_eq!(measure_quantum_etd_state(&mut state, &mut rng), measured);
    }

    #[test]
    fn stablecoin_pool_flow() {
        let calc = sample_calc();
        let mut rng = Rng::new(77);
        let proof = generate_blockchain_proof_with_rng(&calc, &mut rng);
        let mut foundation = initialize_australian_stablecoin_foundation_with_rng(&mut rng);
        assert_eq!(get_stablecoin_value_aud(&foundation), 0.0);
        let total = add_etd_to_stablecoin_pool(&mut foundation, 100.0, &proof).unwrap();
        assert_eq!(total, 100.0);
        foundation.tokens_in_circulation = 50;
        foundation.etd_per_token_ratio = foundation.etd_hour_pool / 50.0;
        // 2.0 hours/token * 90 * 1.15 * 1.0 = 207.0
        assert_eq!(get_stablecoin_value_aud(&foundation), 207.0);
    }

    #[test]
    fn hours_report() {
        let calc = sample_calc();
        let report = generate_etd_hours_report(&[calc]).unwrap();
        assert_eq!(report.number_of_calculations, 1);
        assert_eq!(report.blockchain_proofs_generated, 1);
        assert!(generate_etd_hours_report(&[]).is_none());
    }
}
