//! Port of `010_function-patterns/agent_adapters/claude_adapter.jl`
//! (module `ClaudeAdapter`).
//!
//! The Claude Code adapter for the Universal Command Protocol:
//! tool mapping, blockchain configuration, quantum-branched execution
//! with crown synthesis, and the alignment / optimize / research
//! command implementations.
//!
//! Substitutions and source notes:
//! - The Python bridge (PythonCall `pyimport("anthropic")`, only when
//!   `CLAUDE_PYTHON_BRIDGE=true`) has no Rust equivalent in scope: it
//!   is a documented stub — [`ClaudeCodeAdapter::python_bridge_requested`]
//!   records the env request, and the `python_bridge` capability
//!   reports `false` because no bridge exists in this port.
//! - The source's `anchor_to_blockchain` reads
//!   `blockchain_config["network"]`, a key the config never sets (it
//!   sets `default_network`), and uses `SHA.sha256` without importing
//!   SHA — it would throw on first use. The port uses
//!   `default_network` and the workspace SHA-256, with the behaviour
//!   the source intends.
//! - The source's `__init__` registers the adapter in the global
//!   registry at module load; the port exposes
//!   [`register_claude_adapter`] for the caller to register explicitly.

use std::collections::{HashMap, HashSet};

use serde_json::{json, Value};

use qr_protocol::command_interface::{
    calculate_etd_value, create_quantum_metrics, hash_knowledge, now_epoch_secs,
    parse_universal_syntax, AdapterRegistry, BlockchainRecord, EtdValue, JuliaCommandResult,
    ParsedCommand, ProtocolError, UniversalCommandAdapter,
};
/// One network entry of the blockchain config (Julia: the nested
/// network Dicts).
#[derive(Debug, Clone, PartialEq)]
pub struct NetworkConfig {
    pub rpc: String,
    pub chain_id: i64,
    pub explorer: String,
}

/// Julia: the adapter's `blockchain_config` Dict, typed.
#[derive(Debug, Clone, PartialEq)]
pub struct BlockchainConfig {
    pub networks: HashMap<String, NetworkConfig>,
    pub default_network: String,
    pub enabled: bool,
    pub auto_anchor: bool,
    pub contract_addresses: HashMap<String, String>,
}

impl Default for BlockchainConfig {
    fn default() -> Self {
        BlockchainConfig {
            networks: HashMap::from([
                (
                    "polygon".into(),
                    NetworkConfig {
                        rpc: "https://polygon-rpc.com".into(),
                        chain_id: 137,
                        explorer: "https://polygonscan.com".into(),
                    },
                ),
                (
                    "ethereum".into(),
                    NetworkConfig {
                        rpc: "https://mainnet.infura.io/v3/YOUR-PROJECT-ID".into(),
                        chain_id: 1,
                        explorer: "https://etherscan.io".into(),
                    },
                ),
            ]),
            default_network: "polygon".into(),
            enabled: true,
            auto_anchor: true,
            contract_addresses: HashMap::from([
                ("registry".into(), "0x...".into()),
                ("etd_tracker".into(), "0x...".into()),
            ]),
        }
    }
}

/// Julia `ClaudeCodeAdapter <: UniversalCommandAdapter`.
#[derive(Debug, Clone, PartialEq)]
pub struct ClaudeCodeAdapter {
    pub tool_mapping: HashMap<String, String>,
    pub web3_enabled: bool,
    pub blockchain_config: BlockchainConfig,
    pub quantum_enabled: bool,
    pub registered_commands: HashSet<String>,
    /// Whether `CLAUDE_PYTHON_BRIDGE=true` requested the Python
    /// bridge at construction. The bridge itself is a documented stub
    /// in this port (see the module docs).
    pub python_bridge_requested: bool,
}

impl Default for ClaudeCodeAdapter {
    /// Julia `ClaudeCodeAdapter()` — the default constructor with the
    /// source's tool mapping, blockchain config and command set.
    fn default() -> Self {
        let tool_mapping: HashMap<String, String> = [
            ("file_read", "Read"),
            ("file_write", "Write"),
            ("file_edit", "Edit"),
            ("file_multi_edit", "MultiEdit"),
            ("notebook_edit", "NotebookEdit"),
            ("execute_command", "Bash"),
            ("bash_output", "BashOutput"),
            ("kill_process", "KillBash"),
            ("search_content", "Grep"),
            ("search_files", "Glob"),
            ("web_search", "WebSearch"),
            ("web_fetch", "WebFetch"),
            ("spawn_agent", "Task"),
            ("todo_tracking", "TodoWrite"),
            ("exit_plan", "ExitPlanMode"),
        ]
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
        let registered_commands: HashSet<String> = [
            "alignment",
            "cli",
            "comms",
            "data",
            "deploy",
            "diligence",
            "doc",
            "legal",
            "lit",
            "marketing",
            "meta",
            "monitor",
            "optimize",
            "research",
            "security",
            "test",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        ClaudeCodeAdapter {
            tool_mapping,
            web3_enabled: true,
            blockchain_config: BlockchainConfig::default(),
            quantum_enabled: true,
            registered_commands,
            python_bridge_requested: std::env::var("CLAUDE_PYTHON_BRIDGE")
                .map(|v| v == "true")
                .unwrap_or(false),
        }
    }
}

impl ClaudeCodeAdapter {
    pub fn new() -> Self {
        Self::default()
    }

    /// Julia `quantum_execute` — run the four branches and crown-
    /// synthesize their results. (The source runs them `@async`; the
    /// branch functions are pure, so sequential execution yields the
    /// same synthesis.)
    pub fn quantum_execute(&self, parsed: &ParsedCommand) -> Value {
        let branch_results: HashMap<String, Value> = HashMap::from([
            ("analysis".into(), analyze_branch(self, parsed)),
            ("planning".into(), planning_branch(self, parsed)),
            ("execution".into(), execution_branch(self, parsed)),
            ("synthesis".into(), synthesis_branch(self, parsed)),
        ]);
        crown_synthesis(&branch_results)
    }

    /// Julia `standard_execute` — single-threaded routing to the
    /// command implementations.
    pub fn standard_execute(&self, parsed: &ParsedCommand) -> Value {
        match parsed.command_name() {
            "alignment" => execute_alignment(self, &parsed.arguments),
            "optimize" => execute_optimize(self, &parsed.arguments),
            "research" => execute_research(self, &parsed.arguments),
            command => json!({
                "status": "executed",
                "command": command,
                "args": args_json(&parsed.arguments),
                "result": "Command executed successfully",
            }),
        }
    }

    /// Julia `anchor_to_blockchain` (with the source's config-key bug
    /// corrected to `default_network` — see the module docs).
    pub fn anchor_to_blockchain(
        &self,
        parsed: &ParsedCommand,
        result: &Value,
        etd_value: &EtdValue,
    ) -> BlockchainRecord {
        let tx_data = json!({
            "command": parsed.command_name(),
            "timestamp": now_epoch_secs(),
            "result_hash": hash_knowledge(result),
            "etd_value": etd_value.immediate,
            "agent": "claude_code",
        });
        let tx_hash = qr_etd_core::sha256::sha256_hex(&tx_data.to_string());
        BlockchainRecord {
            transaction_hash: format!("0x{tx_hash}"),
            network: self.blockchain_config.default_network.clone(),
            timestamp: now_epoch_secs(),
            verified: true,
            block_number: None,
            gas_used: None,
        }
    }
}

impl UniversalCommandAdapter for ClaudeCodeAdapter {
    fn adapter_type_name(&self) -> &str {
        "ClaudeCodeAdapter"
    }

    /// Julia `parse_command` — universal parsing plus Claude-specific
    /// context (`agent`, `capabilities`) in the parsed extras.
    fn parse_command(&self, input: &str) -> Result<ParsedCommand, ProtocolError> {
        let mut parsed = parse_universal_syntax(input)?;
        parsed
            .extras
            .insert("agent".into(), Value::String("claude_code".into()));
        let caps = self.get_capabilities()?;
        parsed.extras.insert(
            "capabilities".into(),
            Value::Object(caps.into_iter().map(|(k, v)| (k, Value::Bool(v))).collect()),
        );
        Ok(parsed)
    }

    /// Julia `execute_command` — quantum-branched execution when
    /// quantum is enabled and requested, standard otherwise; ETD from
    /// the command tables; blockchain anchoring when enabled and
    /// requested.
    fn execute_command(&self, parsed: &ParsedCommand) -> Result<JuliaCommandResult, ProtocolError> {
        let start = std::time::Instant::now();
        let (result, quantum_metrics) = if self.quantum_enabled && parsed.web3.quantum {
            (
                self.quantum_execute(parsed),
                create_quantum_metrics(4, 0.97),
            )
        } else {
            (
                self.standard_execute(parsed),
                create_quantum_metrics(1, 1.0),
            )
        };
        let execution_time = start.elapsed().as_secs_f64();
        let etd_value = calculate_command_etd(parsed.command_name(), execution_time, &result);
        let blockchain_record = if self.web3_enabled && parsed.web3.blockchain {
            Some(self.anchor_to_blockchain(parsed, &result, &etd_value))
        } else {
            None
        };
        let knowledge_hash = hash_knowledge(&result);
        Ok(JuliaCommandResult {
            success: true,
            command: parsed.command_name().to_string(),
            result,
            etd_value,
            blockchain_record,
            quantum_metrics,
            execution_time,
            knowledge_hash,
        })
    }

    /// Julia `get_capabilities`.
    fn get_capabilities(&self) -> Result<HashMap<String, bool>, ProtocolError> {
        Ok(HashMap::from([
            ("file_read".into(), true),
            ("file_write".into(), true),
            ("file_edit".into(), true),
            ("file_multi_edit".into(), true),
            ("notebook_edit".into(), true),
            ("execute_command".into(), true),
            ("background_execution".into(), true),
            ("process_management".into(), true),
            ("search_content".into(), true),
            ("search_files".into(), true),
            ("web_search".into(), true),
            ("web_fetch".into(), true),
            ("multi_agent".into(), true),
            ("todo_tracking".into(), true),
            ("plan_mode".into(), true),
            ("mcp_tools".into(), true),
            ("quantum_processing".into(), self.quantum_enabled),
            ("blockchain_anchor".into(), self.web3_enabled),
            ("etd_tracking".into(), true),
            ("mycorrhizal_network".into(), true),
            // The Python bridge is a documented stub in this port.
            ("python_bridge".into(), false),
        ]))
    }
}

/// Julia `register_adapter("claude_code", adapter)` from the source's
/// `__init__`, as an explicit call.
pub fn register_claude_adapter(registry: &mut AdapterRegistry) {
    registry.register_adapter("claude_code", Box::new(ClaudeCodeAdapter::new()));
}

/// Julia `crown_synthesis` — combine branch results: unique insights
/// across branches, mean branch confidence (default 0.95).
pub fn crown_synthesis(branch_results: &HashMap<String, Value>) -> Value {
    let mut all_insights: Vec<String> = Vec::new();
    for result in branch_results.values() {
        if let Some(insights) = result.get("insights").and_then(|v| v.as_array()) {
            for insight in insights {
                if let Some(s) = insight.as_str() {
                    if !all_insights.contains(&s.to_string()) {
                        all_insights.push(s.to_string());
                    }
                }
            }
        }
    }
    json!({
        "unified_solution": format!(
            "Quantum-synthesized from {} branches",
            branch_results.len()
        ),
        "branch_contributions": Value::Object(
            branch_results
                .iter()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect()
        ),
        "key_insights": all_insights,
        "confidence_score": calculate_confidence(branch_results),
        "optimization_achieved": true,
    })
}

/// Julia `calculate_confidence` — mean of branch `confidence` fields,
/// defaulting to 0.95 when none report one.
pub fn calculate_confidence(branch_results: &HashMap<String, Value>) -> f64 {
    let confidences: Vec<f64> = branch_results
        .values()
        .filter_map(|r| r.get("confidence").and_then(|v| v.as_f64()))
        .collect();
    if confidences.is_empty() {
        0.95
    } else {
        confidences.iter().sum::<f64>() / confidences.len() as f64
    }
}

/// Julia `analyze_branch`.
pub fn analyze_branch(_adapter: &ClaudeCodeAdapter, _parsed: &ParsedCommand) -> Value {
    json!({
        "analysis": "Deep analysis completed",
        "patterns": ["pattern1", "pattern2"],
        "insights": ["Analysis insight 1", "Analysis insight 2"],
    })
}

/// Julia `planning_branch`.
pub fn planning_branch(_adapter: &ClaudeCodeAdapter, _parsed: &ParsedCommand) -> Value {
    json!({
        "plan": "Strategic plan created",
        "optimizations": ["opt1", "opt2"],
        "insights": ["Planning insight 1", "Planning insight 2"],
    })
}

/// Julia `execution_branch`.
pub fn execution_branch(_adapter: &ClaudeCodeAdapter, _parsed: &ParsedCommand) -> Value {
    json!({
        "execution": "Implementation completed",
        "actions_taken": ["action1", "action2"],
        "insights": ["Execution insight 1", "Execution insight 2"],
    })
}

/// Julia `synthesis_branch`.
pub fn synthesis_branch(_adapter: &ClaudeCodeAdapter, _parsed: &ParsedCommand) -> Value {
    json!({
        "synthesis": "Knowledge integrated",
        "value_created": "High",
        "insights": ["Synthesis insight 1", "Synthesis insight 2"],
    })
}

/// Julia `execute_alignment`.
pub fn execute_alignment(_adapter: &ClaudeCodeAdapter, _args: &HashMap<String, Value>) -> Value {
    json!({
        "alignment_analysis": "Safety evaluation completed",
        "risk_vectors": ["prompt_injection", "jailbreak", "drift"],
        "mitigations": ["filter_upgrade", "monitoring", "validation"],
        "confidence": 0.95,
    })
}

/// Julia `execute_optimize`.
pub fn execute_optimize(_adapter: &ClaudeCodeAdapter, args: &HashMap<String, Value>) -> Value {
    json!({
        "optimization": "Code optimized",
        "target": arg_or(args, "target", "unknown"),
        "metric": arg_or(args, "metric", "speed"),
        "improvement": "42% faster",
        "techniques": ["vectorization", "parallelization", "caching"],
    })
}

/// Julia `execute_research`.
pub fn execute_research(_adapter: &ClaudeCodeAdapter, args: &HashMap<String, Value>) -> Value {
    json!({
        "research": "Research completed",
        "topic": arg_or(args, "topic", "general"),
        "depth": arg_or(args, "depth", "standard"),
        "findings": ["finding1", "finding2", "finding3"],
        "references": ["ref1", "ref2"],
    })
}

/// Julia `calculate_command_etd` (adapter variant) — manual-time and
/// complexity tables, scale from the result's `scope`.
pub fn calculate_command_etd(command: &str, exec_time: f64, result: &Value) -> EtdValue {
    let manual_time = match command {
        "alignment" => 14400.0,
        "research" | "optimize" => 7200.0,
        "deploy" | "doc" => 3600.0,
        "test" => 1800.0,
        _ => 3600.0,
    };
    let complexity = match command {
        "alignment" => 5.0,
        "diligence" => 8.0,
        "meta" => 10.0,
        "research" => 3.0,
        "optimize" => 4.0,
        "test" => 2.0,
        _ => 2.5,
    };
    let time_saved = (manual_time - exec_time).max(0.0);
    let scale = match result.get("scope").and_then(|v| v.as_str()) {
        Some("enterprise") => 10.0,
        Some("team") => 5.0,
        _ => 2.0,
    };
    calculate_etd_value(time_saved, complexity, scale)
}

fn arg_or<'a>(args: &'a HashMap<String, Value>, key: &str, default: &'a str) -> &'a str {
    args.get(key).and_then(|v| v.as_str()).unwrap_or(default)
}

fn args_json(args: &HashMap<String, Value>) -> Value {
    Value::Object(args.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_adapter_configuration() {
        let a = ClaudeCodeAdapter::new();
        assert_eq!(a.tool_mapping.len(), 15);
        assert_eq!(a.tool_mapping["execute_command"], "Bash");
        assert_eq!(a.tool_mapping["spawn_agent"], "Task");
        assert_eq!(a.registered_commands.len(), 16);
        assert!(a.registered_commands.contains("alignment"));
        assert_eq!(a.blockchain_config.default_network, "polygon");
        assert_eq!(a.blockchain_config.networks["ethereum"].chain_id, 1);
        assert_eq!(a.blockchain_config.networks["polygon"].chain_id, 137);
        assert!(a.web3_enabled && a.quantum_enabled);
    }

    #[test]
    fn capabilities_surface() {
        let a = ClaudeCodeAdapter::new();
        let caps = a.get_capabilities().unwrap();
        assert_eq!(caps.len(), 21);
        assert!(caps["quantum_processing"]);
        assert!(caps["blockchain_anchor"]);
        assert!(!caps["python_bridge"]); // documented stub
        let mut b = ClaudeCodeAdapter::new();
        b.quantum_enabled = false;
        assert!(!b.get_capabilities().unwrap()["quantum_processing"]);
    }

    #[test]
    fn parse_adds_claude_context() {
        let a = ClaudeCodeAdapter::new();
        let parsed = a.parse_command("/optimize target=\"api\"").unwrap();
        assert_eq!(parsed.command_name(), "optimize");
        assert_eq!(parsed.extras["agent"], "claude_code");
        assert_eq!(parsed.extras["capabilities"]["file_read"], true);
    }

    #[test]
    fn standard_execute_routes() {
        let a = ClaudeCodeAdapter::new();
        let parsed = a
            .parse_command("/optimize target=\"api\" metric=\"memory\"")
            .unwrap();
        let r = a.standard_execute(&parsed);
        assert_eq!(r["improvement"], "42% faster");
        assert_eq!(r["target"], "api");
        assert_eq!(r["metric"], "memory");
        let parsed2 = a.parse_command("/research topic=\"etd\"").unwrap();
        let r2 = a.standard_execute(&parsed2);
        assert_eq!(r2["findings"].as_array().unwrap().len(), 3);
        let parsed3 = a.parse_command("/deploy").unwrap();
        let r3 = a.standard_execute(&parsed3);
        assert_eq!(r3["status"], "executed");
        let parsed4 = a.parse_command("/alignment").unwrap();
        let r4 = a.standard_execute(&parsed4);
        assert_eq!(r4["confidence"], 0.95);
    }

    #[test]
    fn quantum_execute_and_crown_synthesis() {
        let a = ClaudeCodeAdapter::new();
        let parsed = a.parse_command("/research topic=\"x\"").unwrap();
        let r = a.quantum_execute(&parsed);
        assert_eq!(r["unified_solution"], "Quantum-synthesized from 4 branches");
        assert_eq!(r["key_insights"].as_array().unwrap().len(), 8);
        assert_eq!(r["confidence_score"], 0.95); // no branch reports confidence
        assert_eq!(r["optimization_achieved"], true);
    }

    #[test]
    fn execute_command_quantum_and_standard_paths() {
        let a = ClaudeCodeAdapter::new();
        // quantum=true → quantum branches, 4-branch metrics at 0.97.
        let parsed = a
            .parse_command("/research topic=\"x\" quantum=true")
            .unwrap();
        let result = a.execute_command(&parsed).unwrap();
        assert!(result.success);
        assert_eq!(result.quantum_metrics.branches_activated, 4);
        assert_eq!(result.quantum_metrics.coherence_score, 0.97);
        assert!(result.blockchain_record.is_none());
        // Standard path with blockchain anchoring.
        let parsed2 = a.parse_command("/optimize blockchain=true").unwrap();
        let result2 = a.execute_command(&parsed2).unwrap();
        assert_eq!(result2.quantum_metrics.branches_activated, 1);
        let record = result2.blockchain_record.unwrap();
        assert_eq!(record.network, "polygon");
        assert!(record.transaction_hash.starts_with("0x"));
        assert!(record.verified);
    }

    #[test]
    fn command_etd_tables_and_scale() {
        // alignment: manual 14400s, complexity 5, default scale 2.
        let v = calculate_command_etd("alignment", 400.0, &json!({}));
        assert_eq!(v.immediate, (14000.0 / 3600.0) * 150.0 * 5.0 * 0.99 * 2.0);
        let team = calculate_command_etd("test", 800.0, &json!({"scope": "team"}));
        assert_eq!(team.immediate, (1000.0 / 3600.0) * 150.0 * 2.0 * 0.99 * 5.0);
        let ent = calculate_command_etd("meta", 0.0, &json!({"scope": "enterprise"}));
        assert_eq!(ent.immediate, 1.0 * 150.0 * 10.0 * 0.99 * 10.0);
        // Execution slower than manual → no time saved.
        let none = calculate_command_etd("test", 99999.0, &json!({}));
        assert_eq!(none.immediate, 0.0);
    }

    #[test]
    fn register_into_registry() {
        let mut registry = AdapterRegistry::new();
        register_claude_adapter(&mut registry);
        assert_eq!(registry.default_adapter.as_deref(), Some("claude_code"));
        let adapter = registry.get_adapter("claude_code").unwrap();
        assert_eq!(adapter.adapter_type_name(), "ClaudeCodeAdapter");
    }
}
