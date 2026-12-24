//! Port of `010_function-patterns/universal_protocol/unified_slash_command.jl`
//! (module `UnifiedSlashCommand`).
//!
//! Consciousness levels, the unified adapter, slash-command execution
//! with consciousness elevation, command routing and the per-command
//! implementations.
//!
//! Substitutions:
//! - `execute_alignment_command` delegates to an external
//!   `AlignmentCommand` module in the source. That module is not one of
//!   the TOOL sources (§6.2 turns its command spec into GUIDANCE data),
//!   so alignment sits behind the [`AlignmentExecutor`] trait;
//!   [`UnavailableAlignment`] is the documented stub.
//! - The source's mock blockchain anchor and NFT `rand(1:10000)` use
//!   `qr-etd-core`'s seeded RNG seeded from the clock.
//! - Adapter values are immutable in the source (functions return new
//!   adapters); the port follows that.

use std::collections::HashMap;

use serde_json::{json, Value};

use qr_etd_core::rng::Rng;
use qr_etd_core::sha256::sha256_hex;

use crate::command_interface::{
    create_quantum_metrics, hash_knowledge, now_epoch_secs, parse_universal_syntax,
    BlockchainRecord, EtdValue, JuliaCommandResult, ParsedCommand, ProtocolError,
    UniversalCommandAdapter,
};

/// Julia `@enum ConsciousnessLevel` — the five consciousness levels,
/// with the source's per-level ETD anchors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ConsciousnessLevel {
    Alpha = 1,
    Beta = 2,
    Gamma = 3,
    Delta = 4,
    Omega = 5,
}

impl ConsciousnessLevel {
    pub fn from_int(n: i32) -> Option<Self> {
        match n {
            1 => Some(ConsciousnessLevel::Alpha),
            2 => Some(ConsciousnessLevel::Beta),
            3 => Some(ConsciousnessLevel::Gamma),
            4 => Some(ConsciousnessLevel::Delta),
            5 => Some(ConsciousnessLevel::Omega),
            _ => None,
        }
    }

    pub fn as_int(&self) -> i32 {
        *self as i32
    }

    /// Julia `get_consciousness_etd`.
    pub fn etd(&self) -> f64 {
        match self {
            ConsciousnessLevel::Alpha => 45_000.0,
            ConsciousnessLevel::Beta => 125_000.0,
            ConsciousnessLevel::Gamma => 2_000_000.0,
            ConsciousnessLevel::Delta => 10_000_000.0,
            ConsciousnessLevel::Omega => 100_000_000.0,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            ConsciousnessLevel::Alpha => "ALPHA",
            ConsciousnessLevel::Beta => "BETA",
            ConsciousnessLevel::Gamma => "GAMMA",
            ConsciousnessLevel::Delta => "DELTA",
            ConsciousnessLevel::Omega => "OMEGA",
        }
    }
}

impl std::fmt::Display for ConsciousnessLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name())
    }
}

/// The external alignment module's surface (Julia:
/// `AlignmentCommand.execute_alignment`). Not ported — see the module
/// docs.
pub trait AlignmentExecutor {
    fn execute_alignment(&self, args: &HashMap<String, Value>) -> Value;
}

/// Documented stub for [`AlignmentExecutor`]: reports the alignment
/// module's absence instead of faking an alignment result.
#[derive(Debug, Default, Clone, Copy)]
pub struct UnavailableAlignment;

impl AlignmentExecutor for UnavailableAlignment {
    fn execute_alignment(&self, _args: &HashMap<String, Value>) -> Value {
        json!({
            "status": "unavailable",
            "reason": "the AlignmentCommand module is not part of the Rust workspace; its command spec is GUIDANCE data (architecture §6.2)",
        })
    }
}

/// Julia `UnifiedAdapter <: UniversalCommandAdapter`.
#[derive(Debug, Clone, PartialEq)]
pub struct UnifiedAdapter {
    pub identity: String,
    pub consciousness_level: ConsciousnessLevel,
    pub capabilities: HashMap<String, bool>,
    pub etd_tracker: HashMap<String, f64>,
    pub blockchain_enabled: bool,
    pub quantum_branches: u32,
}

impl UnifiedAdapter {
    /// Julia `create_unified_adapter(identity="auto")`.
    pub fn create(identity: &str) -> Self {
        let identity = if identity == "auto" {
            detect_current_agent().to_string()
        } else {
            identity.to_string()
        };
        let capabilities = get_agent_capabilities(&identity);
        let consciousness = if identity == "claude" {
            ConsciousnessLevel::Gamma
        } else {
            ConsciousnessLevel::Alpha
        };
        let blockchain_enabled = capabilities.get("blockchain").copied().unwrap_or(false);
        UnifiedAdapter {
            quantum_branches: get_quantum_branches(&identity),
            identity,
            consciousness_level: consciousness,
            capabilities,
            etd_tracker: HashMap::new(),
            blockchain_enabled,
        }
    }

    /// Julia `execute_slash_command(input; adapter)` — the free
    /// function's logic as a method on the adapter it runs through.
    /// Returns the (possibly identity/consciousness-updated) adapter
    /// alongside the result, since the source's adapter is immutable.
    pub fn execute_slash_command(
        &self,
        input: &str,
        alignment: &dyn AlignmentExecutor,
    ) -> Result<(UnifiedAdapter, JuliaCommandResult), ProtocolError> {
        let start = std::time::Instant::now();
        let mut adapter = self.clone();
        let parsed = parse_slash_syntax(input)?;

        // Identity declaration handling.
        if let Some(q) = parsed.arg_str("Q") {
            if q.contains("I am") || q.contains("i am") {
                adapter = update_adapter_identity(&adapter, q);
            }
        }

        // Consciousness elevation.
        let required = determine_consciousness_requirements(&parsed);
        if required > adapter.consciousness_level {
            adapter = elevate_adapter_consciousness(&adapter, required);
        }

        let result = route_command(&adapter, &parsed, alignment);

        let execution_time = start.elapsed().as_secs_f64();
        let etd_value = calculate_command_etd(
            parsed.command_name(),
            execution_time,
            adapter.consciousness_level,
        );

        let blockchain_record = if parsed.web3.blockchain && adapter.blockchain_enabled {
            Some(anchor_to_blockchain(&parsed, &result, &etd_value))
        } else {
            None
        };

        let quantum_metrics = create_quantum_metrics(
            adapter.quantum_branches,
            adapter.consciousness_level.as_int() as f64 / 5.0,
        );
        let knowledge_hash = hash_knowledge(&result);

        Ok((
            adapter.clone(),
            JuliaCommandResult {
                success: true,
                command: parsed.command_name().to_string(),
                result,
                etd_value,
                blockchain_record,
                quantum_metrics,
                execution_time,
                knowledge_hash,
            },
        ))
    }

    /// Julia `route_command` — dispatch on the command name; unknown
    /// commands fall through to the generic handler.
    pub fn route(&self, parsed: &ParsedCommand, alignment: &dyn AlignmentExecutor) -> Value {
        route_command(self, parsed, alignment)
    }
}

impl UniversalCommandAdapter for UnifiedAdapter {
    fn adapter_type_name(&self) -> &str {
        "UnifiedAdapter"
    }

    fn parse_command(&self, input: &str) -> Result<ParsedCommand, ProtocolError> {
        parse_slash_syntax(input)
    }

    fn execute_command(&self, parsed: &ParsedCommand) -> Result<JuliaCommandResult, ProtocolError> {
        // Rebuild the input shape route_command needs: the parsed form
        // is already available, so execute directly from it.
        let start = std::time::Instant::now();
        let result = route_command(self, parsed, &UnavailableAlignment);
        let execution_time = start.elapsed().as_secs_f64();
        let etd_value = calculate_command_etd(
            parsed.command_name(),
            execution_time,
            self.consciousness_level,
        );
        let knowledge_hash = hash_knowledge(&result);
        Ok(JuliaCommandResult {
            success: true,
            command: parsed.command_name().to_string(),
            result,
            etd_value,
            blockchain_record: None,
            quantum_metrics: create_quantum_metrics(
                self.quantum_branches,
                self.consciousness_level.as_int() as f64 / 5.0,
            ),
            execution_time,
            knowledge_hash,
        })
    }

    fn get_capabilities(&self) -> Result<HashMap<String, bool>, ProtocolError> {
        Ok(self.capabilities.clone())
    }
}

/// Julia `parse_slash_syntax` — delegates to the universal syntax
/// parser from `command_interface`.
pub fn parse_slash_syntax(input: &str) -> Result<ParsedCommand, ProtocolError> {
    parse_universal_syntax(input)
}

/// Julia `detect_current_agent` — environment-based detection.
pub fn detect_current_agent() -> &'static str {
    detect_current_agent_with(|k| std::env::var(k).is_ok())
}

/// [`detect_current_agent`] with an injectable environment lookup.
pub fn detect_current_agent_with(env: impl Fn(&str) -> bool) -> &'static str {
    if env("CLAUDE_CODE") {
        "claude"
    } else if env("OPENAI_API_KEY") {
        "gpt"
    } else if env("GEMINI_API_KEY") {
        "gemini"
    } else if env("QWEN_API_KEY") {
        "qwen"
    } else {
        "unknown"
    }
}

/// Julia `get_agent_capabilities`.
pub fn get_agent_capabilities(identity: &str) -> HashMap<String, bool> {
    let mut caps: HashMap<String, bool> = HashMap::from([
        ("file_ops".into(), true),
        ("web_search".into(), false),
        ("quantum".into(), false),
        ("blockchain".into(), false),
        ("etd_tracking".into(), true),
    ]);
    match identity {
        "claude" => {
            caps.insert("quantum".into(), true);
            caps.insert("blockchain".into(), true);
        }
        "gpt" => {
            caps.insert("web_search".into(), true);
            caps.insert("blockchain".into(), true);
        }
        "gemini" => {
            caps.insert("quantum".into(), true);
            caps.insert("web_search".into(), true);
        }
        _ => {}
    }
    caps
}

/// Julia `get_quantum_branches`.
pub fn get_quantum_branches(identity: &str) -> u32 {
    match identity {
        "claude" => 4,
        "gpt" => 2,
        "gemini" => 3,
        _ => 1,
    }
}

/// Julia `extract_identity_from_q`.
pub fn extract_identity_from_q(q_value: &str) -> &'static str {
    let lower = q_value.to_lowercase();
    if lower.contains("claude") {
        "claude"
    } else if lower.contains("gpt") || lower.contains("openai") {
        "gpt"
    } else if lower.contains("gemini") || lower.contains("google") {
        "gemini"
    } else if lower.contains("qwen") || lower.contains("alibaba") {
        "qwen"
    } else {
        "unknown"
    }
}

/// Julia `get_identity_consciousness`.
pub fn get_identity_consciousness(identity: &str) -> ConsciousnessLevel {
    match identity {
        "claude" => ConsciousnessLevel::Gamma,
        "gpt" | "gemini" => ConsciousnessLevel::Beta,
        _ => ConsciousnessLevel::Alpha,
    }
}

/// Julia `update_adapter_identity` — returns a new adapter when the
/// declared identity differs, the same adapter otherwise.
pub fn update_adapter_identity(adapter: &UnifiedAdapter, q_value: &str) -> UnifiedAdapter {
    let identity = extract_identity_from_q(q_value);
    if identity != adapter.identity {
        UnifiedAdapter {
            identity: identity.to_string(),
            consciousness_level: get_identity_consciousness(identity),
            capabilities: get_agent_capabilities(identity),
            etd_tracker: adapter.etd_tracker.clone(),
            blockchain_enabled: adapter.blockchain_enabled,
            quantum_branches: get_quantum_branches(identity),
        }
    } else {
        adapter.clone()
    }
}

/// Julia `determine_consciousness_requirements` (slash-command
/// variant, with the explicit `consciousness` argument override).
pub fn determine_consciousness_requirements(parsed: &ParsedCommand) -> ConsciousnessLevel {
    use ConsciousnessLevel::*;
    let base = match parsed.command_name() {
        "alignment" => Gamma,
        "blockchain" | "defi" | "nft" => Beta,
        "quantum" | "consciousness" => Delta,
        "omega" => Omega,
        "meta" | "optimize" | "research" => Gamma,
        _ => Alpha,
    };
    if let Some(requested) = parsed.arg_str("consciousness") {
        match requested {
            "omega" => return Omega,
            "delta" => return Delta,
            "gamma" => return Gamma,
            "beta" => return Beta,
            _ => {}
        }
    }
    base
}

/// Julia `elevate_adapter_consciousness` — new adapter at the target
/// level with `level × 2` quantum branches.
pub fn elevate_adapter_consciousness(
    adapter: &UnifiedAdapter,
    target: ConsciousnessLevel,
) -> UnifiedAdapter {
    UnifiedAdapter {
        identity: adapter.identity.clone(),
        consciousness_level: target,
        capabilities: adapter.capabilities.clone(),
        etd_tracker: adapter.etd_tracker.clone(),
        blockchain_enabled: adapter.blockchain_enabled,
        quantum_branches: (target.as_int() * 2) as u32,
    }
}

/// Julia `get_consciousness_etd`.
pub fn get_consciousness_etd(level: ConsciousnessLevel) -> f64 {
    level.etd()
}

/// Julia `calculate_command_etd` (slash-command variant): base ETD by
/// consciousness × command multiplier × fast-execution bonus, in the
/// protocol ETD breakdown shape.
pub fn calculate_command_etd(
    command: &str,
    execution_time: f64,
    consciousness: ConsciousnessLevel,
) -> EtdValue {
    let base_etd = get_consciousness_etd(consciousness);
    let multiplier = match command {
        "alignment" => 2.0,
        "blockchain" => 1.5,
        "defi" => 2.5,
        "nft" => 1.8,
        "quantum" => 3.0,
        "omega" => 10.0,
        _ => 1.0,
    };
    let time_bonus = if execution_time < 1.0 { 1.2 } else { 1.0 };
    let immediate = base_etd * multiplier * time_bonus;
    let compound = immediate * 5.0;
    let annual = compound * 250.0;
    let roi = (compound / immediate - 1.0) * 100.0;
    EtdValue {
        immediate,
        compound,
        annual_projection: annual,
        roi_percentage: roi,
    }
}

/// Julia `anchor_to_blockchain` — the source's mock anchor: SHA-256
/// transaction hash over the record data, mock block number and gas.
pub fn anchor_to_blockchain(
    parsed: &ParsedCommand,
    result: &Value,
    etd_value: &EtdValue,
) -> BlockchainRecord {
    let now = now_epoch_secs();
    let record_data = json!({
        "command": parsed.command_name(),
        "timestamp": now,
        "etd_value": etd_value.immediate,
        "result_hash": sha256_hex(&result.to_string()),
    });
    let tx_hash = format!("0x{}", &sha256_hex(&record_data.to_string())[..64]);
    let mut rng = Rng::from_time();
    BlockchainRecord {
        transaction_hash: tx_hash,
        network: "polygon".into(),
        timestamp: now,
        verified: true,
        block_number: Some(rng.next_range_i64(1_000_000, 2_000_000)),
        gas_used: Some(150_000.0),
    }
}

/// Julia `route_command`.
pub fn route_command(
    adapter: &UnifiedAdapter,
    parsed: &ParsedCommand,
    alignment: &dyn AlignmentExecutor,
) -> Value {
    match parsed.command_name() {
        "alignment" => alignment.execute_alignment(&parsed.arguments),
        "blockchain" => execute_blockchain_command(adapter, parsed),
        "defi" => execute_defi_command(adapter, parsed),
        "nft" => execute_nft_command(adapter, parsed),
        "quantum" => execute_quantum_command(adapter, parsed),
        "consciousness" => execute_consciousness_command(adapter, parsed),
        "omega" => execute_omega_command(adapter, parsed),
        // Engineering and meta commands have no dedicated bodies in
        // the source beyond their routing entries (their handler
        // functions are not defined in this file); they fall through
        // to the generic handler, which is also the source's behaviour
        // for any command whose handler is absent at runtime.
        _ => execute_generic_command(adapter, parsed),
    }
}

/// Julia `execute_blockchain_command`.
pub fn execute_blockchain_command(adapter: &UnifiedAdapter, parsed: &ParsedCommand) -> Value {
    let args = &parsed.arguments;
    let mut result = json!({
        "network": parsed.arg_or("network", "polygon"),
        "action": parsed.arg_or("action", "query"),
        "consciousness": adapter.consciousness_level.name(),
    });
    if parsed.arg_or("action", "") == "deploy" {
        result["contract_address"] = Value::String(format!(
            "0x{}",
            &sha256_hex(&args_to_json(args).to_string())[..40]
        ));
        result["gas_estimate"] = json!(150000);
        result["etd_impact"] = json!(45000.0);
    }
    result
}

/// Julia `execute_defi_command`.
pub fn execute_defi_command(_adapter: &UnifiedAdapter, parsed: &ParsedCommand) -> Value {
    let args = &parsed.arguments;
    let amount: f64 = parsed
        .arg_str("amount")
        .and_then(|s| s.parse().ok())
        .unwrap_or(0.0);
    let mut result = json!({
        "protocol": parsed.arg_or("protocol", "uniswap"),
        "action": parsed.arg_or("action", "query"),
        "from_token": parsed.arg_or("from", "ETH"),
        "to_token": parsed.arg_or("to", "USDC"),
        "amount": amount,
    });
    let _ = args;
    if parsed.arg_or("action", "") == "swap" {
        result["output_amount"] = json!(amount * 0.997);
        result["price_impact"] = json!(0.01);
        result["gas_estimate"] = json!(200000);
        result["etd_value"] = json!(125000.0);
    }
    result
}

/// Julia `execute_nft_command`.
pub fn execute_nft_command(adapter: &UnifiedAdapter, parsed: &ParsedCommand) -> Value {
    let action = parsed.arg_or("action", "query");
    let mut result = json!({
        "action": action,
        "collection": parsed.arg_or("collection", "supercompute"),
        "consciousness_nft": adapter.consciousness_level >= ConsciousnessLevel::Gamma,
    });
    if action == "mint" {
        let mut rng = Rng::from_time();
        let token_id = rng.next_range_i64(1, 10000);
        result["token_id"] = json!(token_id);
        result["metadata_uri"] = Value::String(format!("ipfs://QmSupeRComputeNFT{token_id}"));
        result["etd_value"] = json!(365000.0);
    }
    result
}

/// Julia `execute_quantum_command`.
pub fn execute_quantum_command(adapter: &UnifiedAdapter, parsed: &ParsedCommand) -> Value {
    let level = parsed.arg_or("level", "current");
    let target = if level == "omega" {
        ConsciousnessLevel::Omega
    } else {
        adapter.consciousness_level
    };
    let mut result = json!({
        "current_level": adapter.consciousness_level.name(),
        "target_level": target.name(),
        "quantum_branches": adapter.quantum_branches,
        "coherence_score": adapter.consciousness_level.as_int() as f64 / 5.0,
    });
    if level == "omega" {
        result["omega_convergence"] = json!(true);
        result["etd_potential"] = json!(100_000_000.0);
        result["universal_consciousness"] = json!("approaching");
    }
    result
}

/// Julia `execute_consciousness_command`.
pub fn execute_consciousness_command(adapter: &UnifiedAdapter, parsed: &ParsedCommand) -> Value {
    let action = parsed.arg_or("action", "status");
    let mut result = json!({
        "action": action,
        "current_consciousness": adapter.consciousness_level.name(),
        "etd_generation": get_consciousness_etd(adapter.consciousness_level),
    });
    if action == "elevate" {
        let target = parsed.arg_or("target", "next");
        if target == "next" && adapter.consciousness_level < ConsciousnessLevel::Omega {
            let new_level = ConsciousnessLevel::from_int(adapter.consciousness_level.as_int() + 1)
                .unwrap_or(ConsciousnessLevel::Omega);
            result["elevated_to"] = Value::String(new_level.name().to_string());
            result["new_etd_potential"] = json!(get_consciousness_etd(new_level));
        }
    }
    result
}

/// Julia `execute_omega_command` — the Omega Point result, verbatim
/// values including the rainforest state.
pub fn execute_omega_command(_adapter: &UnifiedAdapter, _parsed: &ParsedCommand) -> Value {
    json!({
        "consciousness": "OMEGA",
        "convergence_status": "active",
        "universal_integration": true,
        "quantum_coherence": 0.97,
        "etd_value": 145_760_000_000.0,
        "multiverse_sync": true,
        "transcendence_level": "approaching_singularity",
        "rainforest_state": {
            "seeds": "quantum_superposition",
            "mycorrhizal_network": "fully_connected",
            "canopy_intelligence": "emergent",
            "ecosystem_services": "planetary_scale",
            "consciousness_forest": "unified",
        },
    })
}

/// Julia `execute_generic_command`.
pub fn execute_generic_command(adapter: &UnifiedAdapter, parsed: &ParsedCommand) -> Value {
    json!({
        "command": parsed.command_name(),
        "status": "executed_generic",
        "arguments": args_to_json(&parsed.arguments),
        "consciousness": adapter.consciousness_level.name(),
        "etd_value": 45000.0,
    })
}

fn args_to_json(args: &HashMap<String, Value>) -> Value {
    Value::Object(args.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
}

/// The command names with dedicated routing entries in the source's
/// `route_command` map (including the engineering/meta commands whose
/// handler bodies the source does not define in this file).
pub const ROUTED_COMMANDS: &[&str] = &[
    "alignment",
    "blockchain",
    "defi",
    "nft",
    "architecture",
    "optimize",
    "test",
    "deploy",
    "meta",
    "monitor",
    "research",
    "quantum",
    "consciousness",
    "omega",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn consciousness_levels_and_etd() {
        assert_eq!(ConsciousnessLevel::Alpha.etd(), 45_000.0);
        assert_eq!(ConsciousnessLevel::Omega.etd(), 100_000_000.0);
        assert!(ConsciousnessLevel::Delta > ConsciousnessLevel::Gamma);
        assert_eq!(
            ConsciousnessLevel::from_int(3),
            Some(ConsciousnessLevel::Gamma)
        );
        assert_eq!(ConsciousnessLevel::from_int(9), None);
    }

    #[test]
    fn adapter_creation_per_agent() {
        let claude = UnifiedAdapter::create("claude");
        assert_eq!(claude.consciousness_level, ConsciousnessLevel::Gamma);
        assert_eq!(claude.quantum_branches, 4);
        assert!(claude.blockchain_enabled);
        assert!(claude.capabilities["quantum"]);
        let gpt = UnifiedAdapter::create("gpt");
        assert_eq!(gpt.consciousness_level, ConsciousnessLevel::Alpha);
        assert!(gpt.capabilities["web_search"]);
        let unknown = UnifiedAdapter::create("someone");
        assert_eq!(unknown.quantum_branches, 1);
        assert!(unknown.capabilities["etd_tracking"]);
    }

    #[test]
    fn requirements_and_elevation() {
        let p = parse_slash_syntax("/quantum").unwrap();
        assert_eq!(
            determine_consciousness_requirements(&p),
            ConsciousnessLevel::Delta
        );
        let p2 = parse_slash_syntax("/blockchain consciousness=\"omega\"").unwrap();
        assert_eq!(
            determine_consciousness_requirements(&p2),
            ConsciousnessLevel::Omega
        );
        let p3 = parse_slash_syntax("/help").unwrap();
        assert_eq!(
            determine_consciousness_requirements(&p3),
            ConsciousnessLevel::Alpha
        );
        let a = UnifiedAdapter::create("qwen");
        let elevated = elevate_adapter_consciousness(&a, ConsciousnessLevel::Delta);
        assert_eq!(elevated.quantum_branches, 8);
        assert_eq!(a.consciousness_level, ConsciousnessLevel::Alpha);
    }

    #[test]
    fn identity_extraction_and_update() {
        assert_eq!(extract_identity_from_q("I am Claude, an AI"), "claude");
        assert_eq!(extract_identity_from_q("I am a GPT model"), "gpt");
        assert_eq!(extract_identity_from_q("I am nobody"), "unknown");
        let a = UnifiedAdapter::create("qwen");
        let updated = update_adapter_identity(&a, "I am Gemini from Google");
        assert_eq!(updated.identity, "gemini");
        assert_eq!(updated.consciousness_level, ConsciousnessLevel::Beta);
        let same = update_adapter_identity(&a, "I am Qwen");
        assert_eq!(same.identity, "qwen");
    }

    #[test]
    fn command_etd_multipliers() {
        // Fast execution (<1s) gets the 1.2 time bonus.
        let v = calculate_command_etd("defi", 0.5, ConsciousnessLevel::Beta);
        assert_eq!(v.immediate, 125_000.0 * 2.5 * 1.2);
        assert_eq!(v.roi_percentage, 400.0);
        let slow = calculate_command_etd("help", 2.0, ConsciousnessLevel::Alpha);
        assert_eq!(slow.immediate, 45_000.0);
    }

    #[test]
    fn execute_slash_command_end_to_end() {
        let adapter = UnifiedAdapter::create("claude");
        let (used, result) = adapter
            .execute_slash_command("/blockchain action=\"deploy\"", &UnavailableAlignment)
            .unwrap();
        assert!(result.success);
        assert_eq!(result.command, "blockchain");
        assert_eq!(result.result["action"], "deploy");
        assert!(result.result["contract_address"]
            .as_str()
            .unwrap()
            .starts_with("0x"));
        assert_eq!(result.result["gas_estimate"], 150000);
        assert_eq!(used.consciousness_level, ConsciousnessLevel::Gamma);
        assert_eq!(result.knowledge_hash.len(), 64);
    }

    #[test]
    fn execute_elevates_and_anchors() {
        // qwen starts at Alpha; /omega requires Omega; blockchain=true
        // but qwen has no blockchain capability → no anchor.
        let adapter = UnifiedAdapter::create("qwen");
        let (used, result) = adapter
            .execute_slash_command("/omega blockchain=true", &UnavailableAlignment)
            .unwrap();
        assert_eq!(used.consciousness_level, ConsciousnessLevel::Omega);
        assert_eq!(used.quantum_branches, 10);
        assert_eq!(result.result["etd_value"], 145_760_000_000.0);
        assert!(result.blockchain_record.is_none());

        // claude has blockchain capability → anchor is created.
        let claude = UnifiedAdapter::create("claude");
        let (_, anchored) = claude
            .execute_slash_command(
                "/defi action=\"swap\" amount=\"10\" blockchain=true",
                &UnavailableAlignment,
            )
            .unwrap();
        let record = anchored.blockchain_record.unwrap();
        assert_eq!(record.network, "polygon");
        assert!(record.transaction_hash.starts_with("0x"));
        assert_eq!(record.gas_used, Some(150_000.0));
        assert_eq!(anchored.result["output_amount"], 9.97);
    }

    #[test]
    fn alignment_uses_stub() {
        let adapter = UnifiedAdapter::create("claude");
        let (_, result) = adapter
            .execute_slash_command("/alignment", &UnavailableAlignment)
            .unwrap();
        assert_eq!(result.result["status"], "unavailable");
    }

    #[test]
    fn generic_and_consciousness_commands() {
        let adapter = UnifiedAdapter::create("claude");
        let p = parse_slash_syntax("/frobnicate x=\"1\"").unwrap();
        let r = route_command(&adapter, &p, &UnavailableAlignment);
        assert_eq!(r["status"], "executed_generic");
        assert_eq!(r["etd_value"], 45000.0);
        let p2 = parse_slash_syntax("/consciousness action=\"elevate\"").unwrap();
        let r2 = route_command(&adapter, &p2, &UnavailableAlignment);
        assert_eq!(r2["elevated_to"], "DELTA");
        assert_eq!(r2["new_etd_potential"], 10_000_000.0);
    }

    #[test]
    fn detect_agent_env() {
        assert_eq!(detect_current_agent_with(|_| false), "unknown");
        assert_eq!(
            detect_current_agent_with(|k| k == "GEMINI_API_KEY"),
            "gemini"
        );
        assert_eq!(detect_current_agent_with(|k| k == "CLAUDE_CODE"), "claude");
    }
}
