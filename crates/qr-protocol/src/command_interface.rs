//! Port of `010_function-patterns/universal_protocol/command_interface.jl`
//! (module `SupercomputeCommands`).
//!
//! The adapter trait, result types, the universal-syntax parser, the
//! ETD / quantum-metrics calculators and the adapter registry.
//!
//! The source's `ETDValue` (immediate / compound / annual / ROI) is
//! [`EtdValue`] here. It is a different shape from the canonical
//! `qr-etd-core` [`qr_etd_core::EtdValue`]; conversions between the two
//! are provided ([`EtdValue::to_core`] / [`EtdValue::from_core`]) and
//! the canonical formula itself is re-exported as [`canonical_etd`].

use std::collections::{HashMap, HashSet};

use serde_json::{json, Map, Value};

/// Errors for protocol operations (Julia: `error(...)`).
#[derive(Debug, Clone, PartialEq)]
pub enum ProtocolError {
    /// The source's `error("... not implemented for ...")` interface
    /// defaults, and other source-level `error(...)` conditions.
    Rejected(String),
    /// An adapter name missing from the registry (Julia:
    /// `error("Adapter not found: ...")`).
    AdapterNotFound(String),
}

impl std::fmt::Display for ProtocolError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ProtocolError::Rejected(m) => write!(f, "{m}"),
            ProtocolError::AdapterNotFound(m) => write!(f, "Adapter not found: {m}"),
        }
    }
}
impl std::error::Error for ProtocolError {}

/// Julia `ETDValue` — Engineering Time Diverted value calculation
/// results (the protocol module's own breakdown shape).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EtdValue {
    /// Immediate time savings value in USD.
    pub immediate: f64,
    /// Compound value including knowledge reuse.
    pub compound: f64,
    /// Projected annual value.
    pub annual_projection: f64,
    /// Return on investment percentage.
    pub roi_percentage: f64,
}

impl EtdValue {
    pub fn zero() -> Self {
        EtdValue {
            immediate: 0.0,
            compound: 0.0,
            annual_projection: 0.0,
            roi_percentage: 0.0,
        }
    }

    /// Convert to the canonical `qr-etd-core` value: the core type
    /// retains the inputs of `ETD = (T_traditional − T_enhanced) × Rate`,
    /// so the immediate value is carried as the core `value` with the
    /// inputs zeroed (they are not recoverable from the breakdown).
    pub fn to_core(&self) -> qr_etd_core::EtdValue {
        qr_etd_core::EtdValue {
            t_traditional: 0.0,
            t_enhanced: 0.0,
            rate: 0.0,
            value: self.immediate,
        }
    }

    /// Build a breakdown from a canonical core value: the core `value`
    /// becomes `immediate`, with the source's standard 5× compound and
    /// 250-working-day annualisation from [`calculate_etd_value`].
    pub fn from_core(core: &qr_etd_core::EtdValue) -> Self {
        let immediate = core.value;
        let compound = immediate * 5.0;
        EtdValue {
            immediate,
            compound,
            annual_projection: compound * 250.0,
            roi_percentage: (compound / immediate.max(0.01) - 1.0) * 100.0,
        }
    }

    pub fn to_json(&self) -> Value {
        json!({
            "immediate": self.immediate,
            "compound": self.compound,
            "annual_projection": self.annual_projection,
            "roi_percentage": self.roi_percentage,
        })
    }
}

/// The canonical ETD formula from `qr-etd-core`:
/// `ETD = (T_traditional − T_enhanced) × Rate`.
pub fn canonical_etd(t_traditional: f64, t_enhanced: f64, rate: f64) -> f64 {
    qr_etd_core::etd_value(t_traditional, t_enhanced, rate)
}

/// Julia `QuantumMetrics` — quantum-enhanced parallel processing
/// metrics.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QuantumMetrics {
    pub coherence_score: f64,
    pub branches_activated: u32,
    pub parallel_speedup: f64,
    pub entanglement_efficiency: f64,
}

impl QuantumMetrics {
    pub fn to_json(&self) -> Value {
        json!({
            "coherence_score": self.coherence_score,
            "branches_activated": self.branches_activated,
            "parallel_speedup": self.parallel_speedup,
            "entanglement_efficiency": self.entanglement_efficiency,
        })
    }
}

/// Julia `BlockchainRecord` — blockchain anchoring record.
#[derive(Debug, Clone, PartialEq)]
pub struct BlockchainRecord {
    pub transaction_hash: String,
    pub network: String,
    /// Epoch seconds (Julia: `DateTime`).
    pub timestamp: i64,
    pub verified: bool,
    pub block_number: Option<i64>,
    pub gas_used: Option<f64>,
}

impl BlockchainRecord {
    pub fn to_json(&self) -> Value {
        json!({
            "transaction_hash": self.transaction_hash,
            "network": self.network,
            "timestamp": self.timestamp,
            "verified": self.verified,
            "block_number": self.block_number,
            "gas_used": self.gas_used,
        })
    }
}

/// Julia `JuliaCommandResult <: CommandResult` — the complete result
/// structure for command execution with Web3 enhancements.
#[derive(Debug, Clone, PartialEq)]
pub struct JuliaCommandResult {
    pub success: bool,
    pub command: String,
    /// Julia: `Dict{String,Any}`.
    pub result: Value,
    pub etd_value: EtdValue,
    pub blockchain_record: Option<BlockchainRecord>,
    pub quantum_metrics: QuantumMetrics,
    pub execution_time: f64,
    pub knowledge_hash: String,
}

impl JuliaCommandResult {
    pub fn to_json(&self) -> Value {
        json!({
            "success": self.success,
            "command": self.command,
            "result": self.result,
            "etd_value": self.etd_value.to_json(),
            "blockchain_record": self.blockchain_record.as_ref().map(|r| r.to_json()),
            "quantum_metrics": self.quantum_metrics.to_json(),
            "execution_time": self.execution_time,
            "knowledge_hash": self.knowledge_hash,
        })
    }
}

/// The Web3 enhancement flags of a parsed command (Julia: the `web3`
/// sub-dictionary of `parse_universal_syntax`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Web3Flags {
    pub blockchain: bool,
    pub quantum: bool,
    pub etd: bool,
}

/// A parsed universal command (Julia: the `Dict{String,Any}` returned
/// by `parse_universal_syntax`, typed). `extras` carries the additional
/// keys downstream modules attach (the Claude adapter's `agent` /
/// `capabilities`, the Warp-Speed adapter's routing fields).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ParsedCommand {
    /// Julia: `nothing` until a leading `/command` is matched.
    pub command: Option<String>,
    pub arguments: HashMap<String, Value>,
    pub files: Vec<String>,
    pub commands: Vec<String>,
    pub web3: Web3Flags,
    pub extras: HashMap<String, Value>,
}

impl ParsedCommand {
    pub fn command_name(&self) -> &str {
        self.command.as_deref().unwrap_or("")
    }

    /// String argument lookup (the common case: parser values are
    /// strings).
    pub fn arg_str(&self, key: &str) -> Option<&str> {
        self.arguments.get(key).and_then(|v| v.as_str())
    }

    pub fn arg_or<'a>(&'a self, key: &str, default: &'a str) -> &'a str {
        self.arg_str(key).unwrap_or(default)
    }

    pub fn to_json(&self) -> Value {
        let mut m = Map::new();
        m.insert(
            "command".into(),
            self.command.clone().map(Value::String).unwrap_or(Value::Null),
        );
        m.insert("arguments".into(), Value::Object(self.arguments.iter().map(|(k, v)| (k.clone(), v.clone())).collect()));
        m.insert("files".into(), json!(self.files));
        m.insert("commands".into(), json!(self.commands));
        m.insert(
            "web3".into(),
            json!({
                "blockchain": self.web3.blockchain,
                "quantum": self.web3.quantum,
                "etd": self.web3.etd,
            }),
        );
        for (k, v) in &self.extras {
            m.insert(k.clone(), v.clone());
        }
        Value::Object(m)
    }
}

/// Julia `abstract type UniversalCommandAdapter end` — the interface
/// every terminal agent adapter implements. The source's generic
/// methods `error(...)` out; that behaviour is the trait's default
/// implementation here.
pub trait UniversalCommandAdapter {
    /// Name used in the not-implemented error, mirroring Julia's
    /// `$(typeof(adapter))`.
    fn adapter_type_name(&self) -> &str;

    /// Julia `parse_command`.
    fn parse_command(&self, _input: &str) -> Result<ParsedCommand, ProtocolError> {
        Err(ProtocolError::Rejected(format!(
            "parse_command not implemented for {}",
            self.adapter_type_name()
        )))
    }

    /// Julia `execute_command`.
    fn execute_command(&self, _parsed: &ParsedCommand) -> Result<JuliaCommandResult, ProtocolError> {
        Err(ProtocolError::Rejected(format!(
            "execute_command not implemented for {}",
            self.adapter_type_name()
        )))
    }

    /// Julia `get_capabilities`.
    fn get_capabilities(&self) -> Result<HashMap<String, bool>, ProtocolError> {
        Err(ProtocolError::Rejected(format!(
            "get_capabilities not implemented for {}",
            self.adapter_type_name()
        )))
    }
}

/// Julia `abstract type CommandCategory end`, as data: a named set of
/// command objects with named morphisms. Julia's parametric
/// `Functor{C1,C2}` / `NaturalTransformation{F,G}` are represented by
/// the object/morphism names they connect — the source never
/// instantiates them beyond these containers.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CommandCategory {
    pub objects: HashSet<String>,
    /// (from, to) → transformation name (Julia: `Function`; the port
    /// names the transformation, it does not hold Julia closures).
    pub morphisms: HashMap<(String, String), String>,
}

/// Julia `UniversalProtocol <: CommandCategory`.
pub type UniversalProtocol = CommandCategory;

/// A natural transformation's components, by object name.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NaturalTransformation {
    pub components: HashMap<String, String>,
}

/// Julia `calculate_etd_value` — ETD(t, c, s) with the source's model:
/// hours saved = t / 3600 (t in seconds), $150/hr, 0.99 accuracy,
/// compound = 5× immediate, annual = 250× compound.
pub fn calculate_etd_value(time_saved_secs: f64, complexity: f64, scale: f64) -> EtdValue {
    let hourly_rate = 150.0;
    let accuracy = 0.99;
    let hours_saved = time_saved_secs / 3600.0;
    let immediate = hours_saved * hourly_rate * complexity * accuracy * scale;
    let compound = immediate * 5.0;
    let annual = compound * 250.0;
    let roi = (compound / immediate.max(0.01) - 1.0) * 100.0;
    EtdValue {
        immediate,
        compound,
        annual_projection: annual,
        roi_percentage: roi,
    }
}

/// Julia `create_quantum_metrics` — speedup by the source's Amdahl
/// approximation, entanglement at 95% of coherence.
pub fn create_quantum_metrics(branches: u32, coherence: f64) -> QuantumMetrics {
    QuantumMetrics {
        coherence_score: coherence,
        branches_activated: branches,
        parallel_speedup: branches as f64 * coherence * 0.85,
        entanglement_efficiency: coherence * 0.95,
    }
}

/// Julia `hash_knowledge` — SHA-256 hex of the JSON-serialised result.
pub fn hash_knowledge(result: &Value) -> String {
    qr_etd_core::sha256::sha256_hex(&result.to_string())
}

/// Current Unix time in seconds (Julia: `now()` / `time()`).
pub fn now_epoch_secs() -> i64 {
    qr_etd_core::rng::now_epoch_secs()
}

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Julia `parse_universal_syntax` — parse
/// `/command arg="value" arg2=value @file.txt !shell_command`.
/// The source's regexes are hand-implemented here with the same match
/// semantics: the command is the leading `/word`; arguments are
/// `word=value` with quoted or bare values; `@...` runs are files;
/// `!...` runs are shell commands; the three Web3 flags are substring
/// checks.
pub fn parse_universal_syntax(input: &str) -> Result<ParsedCommand, ProtocolError> {
    let chars: Vec<char> = input.chars().collect();
    let mut parsed = ParsedCommand::default();

    // Command name: ^/(\w+)
    if chars.first() == Some(&'/') {
        let mut name = String::new();
        for &c in &chars[1..] {
            if is_word_char(c) {
                name.push(c);
            } else {
                break;
            }
        }
        if !name.is_empty() {
            parsed.command = Some(name);
        }
    }
    if parsed.command.is_none() {
        return Err(ProtocolError::Rejected(format!(
            "Invalid command format: must start with /command: {input}"
        )));
    }

    // Named arguments: (\w+)=["']([^"']*)["'] | (\w+)=([^\s]+)
    let mut i = 0;
    while i < chars.len() {
        if is_word_char(chars[i]) {
            let start = i;
            while i < chars.len() && is_word_char(chars[i]) {
                i += 1;
            }
            let key: String = chars[start..i].iter().collect();
            if i < chars.len() && chars[i] == '=' {
                i += 1;
                if i < chars.len() && (chars[i] == '"' || chars[i] == '\'') {
                    let quote = chars[i];
                    i += 1;
                    let vstart = i;
                    while i < chars.len() && chars[i] != quote {
                        i += 1;
                    }
                    let value: String = chars[vstart..i].iter().collect();
                    if i < chars.len() {
                        i += 1; // closing quote
                    }
                    parsed.arguments.insert(key, Value::String(value));
                    continue;
                } else {
                    let vstart = i;
                    while i < chars.len() && !chars[i].is_whitespace() {
                        i += 1;
                    }
                    let value: String = chars[vstart..i].iter().collect();
                    if !value.is_empty() {
                        parsed.arguments.insert(key, Value::String(value));
                    }
                    continue;
                }
            }
            continue;
        }
        i += 1;
    }

    // File references: @([^\s]+)
    let mut j = 0;
    while j < chars.len() {
        if chars[j] == '@' {
            let start = j + 1;
            let mut k = start;
            while k < chars.len() && !chars[k].is_whitespace() {
                k += 1;
            }
            if k > start {
                parsed.files.push(chars[start..k].iter().collect());
            }
            j = k;
        } else {
            j += 1;
        }
    }

    // Shell commands: !([^\s]+)
    let mut j = 0;
    while j < chars.len() {
        if chars[j] == '!' {
            let start = j + 1;
            let mut k = start;
            while k < chars.len() && !chars[k].is_whitespace() {
                k += 1;
            }
            if k > start {
                parsed.commands.push(chars[start..k].iter().collect());
            }
            j = k;
        } else {
            j += 1;
        }
    }

    // Web3 flags: substring checks, as in the source.
    parsed.web3.blockchain = input.contains("blockchain=true");
    parsed.web3.quantum = input.contains("quantum=true");
    parsed.web3.etd = input.contains("etd=track");

    Ok(parsed)
}

/// Run a parsed command's `!cmd` shell commands through
/// `qr-template-engine`'s shell runner (the §6.1 shell-execution
/// dependency). Returns one result per command, in order.
pub fn execute_shell_commands(
    parsed: &ParsedCommand,
) -> Vec<qr_template_engine::shell_runner::CommandResult> {
    let params = HashMap::new();
    parsed
        .commands
        .iter()
        .map(|cmd| {
            qr_template_engine::shell_runner::execute_command(
                &json!({"type": "shell", "command": cmd}),
                &params,
            )
        })
        .collect()
}

/// Julia `AdapterRegistry` — the adapter registry (the source's global
/// singleton is an owned value here; construct one per process).
pub struct AdapterRegistry {
    pub adapters: HashMap<String, Box<dyn UniversalCommandAdapter>>,
    pub default_adapter: Option<String>,
}

impl Default for AdapterRegistry {
    fn default() -> Self {
        AdapterRegistry {
            adapters: HashMap::new(),
            default_adapter: None,
        }
    }
}

impl AdapterRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Julia `register_adapter` — the first registered adapter becomes
    /// the default.
    pub fn register_adapter(
        &mut self,
        name: &str,
        adapter: Box<dyn UniversalCommandAdapter>,
    ) {
        self.adapters.insert(name.to_string(), adapter);
        if self.default_adapter.is_none() {
            self.default_adapter = Some(name.to_string());
        }
    }

    /// Julia `get_adapter`.
    pub fn get_adapter(
        &self,
        name: &str,
    ) -> Result<&dyn UniversalCommandAdapter, ProtocolError> {
        self.adapters
            .get(name)
            .map(|a| a.as_ref())
            .ok_or_else(|| ProtocolError::AdapterNotFound(name.to_string()))
    }

    /// Julia `detect_agent` — environment-variable detection, falling
    /// back to the registry default, then `"custom"`.
    pub fn detect_agent(&self) -> String {
        detect_agent_with(|k| std::env::var(k).ok(), self.default_adapter.as_deref())
    }
}

/// [`AdapterRegistry::detect_agent`] with an injectable environment
/// lookup, for tests.
pub fn detect_agent_with(
    env: impl Fn(&str) -> Option<String>,
    default_adapter: Option<&str>,
) -> String {
    if env("CLAUDE_CODE").is_some() {
        "claude_code".to_string()
    } else if env("CODEX_API").is_some() {
        "codex".to_string()
    } else if env("GEMINI_CLI").is_some() {
        "gemini_cli".to_string()
    } else if env("QWEN_CODE").is_some() {
        "qwen_code".to_string()
    } else {
        default_adapter.unwrap_or("custom").to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_full_syntax() {
        let p = parse_universal_syntax(
            "/deploy target=\"prod server\" mode=fast @config.toml !ls blockchain=true quantum=true etd=track",
        )
        .unwrap();
        assert_eq!(p.command.as_deref(), Some("deploy"));
        assert_eq!(p.arg_str("target"), Some("prod server"));
        assert_eq!(p.arg_str("mode"), Some("fast"));
        assert_eq!(p.files, vec!["config.toml"]);
        assert_eq!(p.commands, vec!["ls"]);
        assert!(p.web3.blockchain && p.web3.quantum && p.web3.etd);
    }

    #[test]
    fn parse_rejects_missing_slash() {
        assert!(parse_universal_syntax("deploy now").is_err());
        assert!(parse_universal_syntax("/").is_err());
    }

    #[test]
    fn parse_defaults_flags_false() {
        let p = parse_universal_syntax("/help").unwrap();
        assert!(!p.web3.blockchain && !p.web3.quantum && !p.web3.etd);
        assert!(p.arguments.is_empty());
    }

    #[test]
    fn etd_value_model() {
        // 3600s saved = 1h × $150 × 1.0 × 0.99 × 1.0 = 148.5 immediate.
        let v = calculate_etd_value(3600.0, 1.0, 1.0);
        assert_eq!(v.immediate, 148.5);
        assert_eq!(v.compound, 742.5);
        assert_eq!(v.annual_projection, 185_625.0);
        assert_eq!(v.roi_percentage, 400.0);
    }

    #[test]
    fn etd_core_conversion_roundtrip() {
        let core = qr_etd_core::EtdValue::new(40.0, 2.7, 150.0);
        assert_eq!(core.value, 5595.0);
        let breakdown = EtdValue::from_core(&core);
        assert_eq!(breakdown.immediate, 5595.0);
        assert_eq!(breakdown.compound, 27_975.0);
        assert_eq!(breakdown.to_core().value, 5595.0);
        assert_eq!(canonical_etd(40.0, 2.7, 150.0), 5595.0);
    }

    #[test]
    fn quantum_metrics_model() {
        let m = create_quantum_metrics(4, 0.97);
        assert_eq!(m.branches_activated, 4);
        assert!((m.parallel_speedup - 3.298).abs() < 1e-9);
        assert!((m.entanglement_efficiency - 0.9215).abs() < 1e-9);
    }

    #[test]
    fn knowledge_hash_is_sha256_of_json() {
        let h = hash_knowledge(&json!({"a": 1}));
        assert_eq!(h.len(), 64);
        assert_eq!(h, hash_knowledge(&json!({"a": 1})));
        assert_ne!(h, hash_knowledge(&json!({"a": 2})));
    }

    struct BareAdapter;
    impl UniversalCommandAdapter for BareAdapter {
        fn adapter_type_name(&self) -> &str {
            "BareAdapter"
        }
    }

    #[test]
    fn trait_defaults_error_like_source() {
        let a = BareAdapter;
        let err = a.parse_command("/x").unwrap_err();
        assert_eq!(
            err,
            ProtocolError::Rejected("parse_command not implemented for BareAdapter".into())
        );
        assert!(a.get_capabilities().is_err());
    }

    #[test]
    fn registry_register_get_detect() {
        let mut reg = AdapterRegistry::new();
        reg.register_adapter("bare", Box::new(BareAdapter));
        assert_eq!(reg.default_adapter.as_deref(), Some("bare"));
        assert!(reg.get_adapter("bare").is_ok());
        match reg.get_adapter("nope") {
            Err(e) => assert_eq!(e, ProtocolError::AdapterNotFound("nope".into())),
            Ok(_) => panic!("expected AdapterNotFound"),
        }
        assert_eq!(
            detect_agent_with(|_| None, Some("bare")),
            "bare"
        );
        assert_eq!(detect_agent_with(|_| None, None), "custom");
        assert_eq!(
            detect_agent_with(|k| (k == "GEMINI_CLI").then(|| "1".to_string()), None),
            "gemini_cli"
        );
    }

    #[test]
    fn shell_commands_execute_via_template_engine() {
        let p = parse_universal_syntax("/run !echo").unwrap();
        // `!echo` with no argument prints an empty line and succeeds.
        let results = execute_shell_commands(&p);
        assert_eq!(results.len(), 1);
        match &results[0] {
            qr_template_engine::shell_runner::CommandResult::Shell { returncode, .. } => {
                assert_eq!(*returncode, 0)
            }
            other => panic!("expected shell result, got {other:?}"),
        }
    }
}
