//! Port of `010_function-patterns/commands/warp_speed_commands.jl`
//! (module `WarpSpeedCommands`).
//!
//! Warp-Speed slash commands for revenue-optimised terminal
//! operations: the adapter, its handler registry, the six top-level
//! command handlers, and the sub-handlers the source actually defines
//! (`revenue status`, `revenue track`, `collaborate start`,
//! `scientist experiment`) plus its helper functions.
//!
//! PART-C BOUNDARY: the source `include`s three modules that belong
//! to W3 part C's crates — `WarpSpeedRevenue.jl` and
//! `RevenueScience.jl` (→ `qr-warp-revenue`) and
//! `DualTerminalIdentity.jl` (→ `qr-warp-terminal`). Those crates do
//! not exist yet, so their surfaces are traits here —
//! [`WarpRevenueBackend`], [`WarpTerminalBackend`],
//! [`RevenueScientistBackend`] — with documented unavailable stubs
//! ([`UnavailableWarpBackends`]). Nothing from those modules is
//! reimplemented or faked. The one exception is
//! `WarpSpeedRevenue.calculate_etd_value` / `create_quantum_metrics` /
//! `hash_knowledge`, which the source calls as re-exports of the
//! protocol module's functions; the port calls `qr-protocol`'s
//! directly, as the source's own module does.
//!
//! The remaining sub-handlers (revenue optimize/project/analyze/
//! report, terminal switch/configure/sync/balance/status, collaborate
//! join/sync/share/end/status, monetize *, optimize *, scientist
//! analyze/model/validate/publish/status) are named in the source's
//! dispatchers but never defined — the source file ends with a comment
//! saying they "would go here". Their dispatch arms return the
//! adapter's error result saying so, rather than invented logic.
//!
//! `terminal-mesh.jl` is not part of this source and nothing from it
//! is reproduced here.

use std::collections::HashMap;

use serde_json::{json, Value};

use qr_etd_core::rng::Rng;
use qr_etd_core::sha256::sha256_hex;
use qr_protocol::command_interface::{
    calculate_etd_value, create_quantum_metrics, hash_knowledge, now_epoch_secs,
    parse_universal_syntax, BlockchainRecord, JuliaCommandResult, ParsedCommand, ProtocolError,
    UniversalCommandAdapter,
};

/// Errors from part-C backend calls.
#[derive(Debug, Clone, PartialEq)]
pub enum WarpError {
    /// The backend is the documented unavailable stub.
    Unavailable(String),
    /// A backend-level failure.
    Failed(String),
}

impl std::fmt::Display for WarpError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WarpError::Unavailable(m) => write!(f, "warp backend unavailable: {m}"),
            WarpError::Failed(m) => write!(f, "{m}"),
        }
    }
}
impl std::error::Error for WarpError {}

/// Which of the two terminals (Julia: `terminal_1` / `terminal_2`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminalSlot {
    One,
    Two,
}

/// A terminal's status essentials (Julia: the fields of
/// `RevenueTerminal` that `format_terminal_status` reads).
#[derive(Debug, Clone, PartialEq)]
pub struct TerminalStatus {
    pub user_identity: String,
    pub accumulated_etd: f64,
    pub current_etd_rate: f64,
    pub efficiency_score: f64,
    pub consciousness_level: String,
    pub quantum_coherence: f64,
    pub commands_executed: usize,
    /// Tracking configuration (Julia: `etd_tracker.blockchain_verified`
    /// and `alert_thresholds`).
    pub blockchain_verified: bool,
    pub alert_thresholds: HashMap<String, f64>,
}

/// Dual-terminal performance snapshot (Julia: the Dict returned by
/// `track_dual_performance` in `qr-warp-terminal`'s source).
#[derive(Debug, Clone, PartialEq)]
pub struct DualPerformance {
    pub combined_etd: f64,
    pub collaboration_bonus: f64,
    pub system_efficiency: f64,
    pub optimization_opportunities: Vec<String>,
}

/// A collaboration session (Julia: `create_collaboration_session`'s
/// return in the terminal source).
#[derive(Debug, Clone, PartialEq)]
pub struct CollaborationSessionInfo {
    pub session_id: String,
    pub collaboration_mode: String,
    pub sync_frequency: f64,
}

/// The `qr-warp-terminal` surface this adapter uses (Julia:
/// `DualTerminalManager` and its functions).
pub trait WarpTerminalBackend {
    /// Julia `track_dual_performance`.
    fn track_dual_performance(&self) -> Result<DualPerformance, WarpError>;
    /// The terminal in a slot, if initialised.
    fn terminal(&self, slot: TerminalSlot) -> Option<TerminalStatus>;
    /// Mutable access for tracking configuration / optimisation.
    fn terminal_mut(&mut self, slot: TerminalSlot) -> Option<&mut TerminalStatus>;
    /// Number of active collaboration sessions (Julia:
    /// `length(manager.active_sessions)`).
    fn active_session_count(&self) -> usize;
    /// User profile ids (Julia: `keys(manager.user_profiles)`).
    fn user_profiles(&self) -> Vec<String>;
    /// Julia `create_collaboration_session`.
    fn create_collaboration_session(
        &mut self,
        participants: &[String],
        config: &Value,
    ) -> Result<CollaborationSessionInfo, WarpError>;
    /// Julia `get_optimal_terminal_routing` — returns the selected
    /// terminal number (1 or 2).
    fn get_optimal_terminal_routing(&self, command: &str, user_identity: &str) -> Result<i64, WarpError>;
    /// The manager's load-balancing strategy string.
    fn load_balancing_strategy(&self) -> &str;
}

/// The `qr-warp-revenue` surface this adapter uses beyond the protocol
/// functions (Julia: `WarpSpeedRevenue.project_annual_revenue` and
/// `optimize_terminal_performance!`).
pub trait WarpRevenueBackend {
    /// Julia `project_annual_revenue(terminal, scenario)` — the
    /// `"projected_annual"` figure.
    fn project_annual_revenue(&self, slot: TerminalSlot, scenario: &str) -> Result<f64, WarpError>;
    /// Julia `optimize_terminal_performance!`.
    fn optimize_terminal_performance(&mut self, slot: TerminalSlot) -> Result<(), WarpError>;
}

/// A conducted revenue experiment (Julia: the experiment record from
/// `conduct_revenue_experiment` in `RevenueScience`).
#[derive(Debug, Clone, PartialEq)]
pub struct ExperimentInfo {
    pub experiment_id: String,
    pub title: String,
    pub hypothesis: String,
    pub validation_status: String,
    pub duration_days: i64,
    pub statistical_significance: f64,
    pub effect_sizes: HashMap<String, f64>,
    pub conclusions: Vec<String>,
    pub recommendations: Vec<String>,
    pub peer_reviewed: bool,
}

/// The `qr-warp-revenue` revenue-science surface (Julia:
/// `RevenueScientist` / `conduct_revenue_experiment`).
pub trait RevenueScientistBackend {
    fn conduct_revenue_experiment(&self, design: &Value) -> Result<ExperimentInfo, WarpError>;
}

/// Documented stub for all three part-C backends: every operation
/// fails with [`WarpError::Unavailable`]. This is the default state of
/// a [`WarpSpeedAdapter`] until part C lands and real backends are
/// supplied to [`WarpSpeedAdapter::with_backends`].
#[derive(Debug, Default, Clone, Copy)]
pub struct UnavailableWarpBackends;

impl WarpTerminalBackend for UnavailableWarpBackends {
    fn track_dual_performance(&self) -> Result<DualPerformance, WarpError> {
        Err(WarpError::Unavailable("qr-warp-terminal not yet available (W3 part C)".into()))
    }
    fn terminal(&self, _slot: TerminalSlot) -> Option<TerminalStatus> {
        None
    }
    fn terminal_mut(&mut self, _slot: TerminalSlot) -> Option<&mut TerminalStatus> {
        None
    }
    fn active_session_count(&self) -> usize {
        0
    }
    fn user_profiles(&self) -> Vec<String> {
        Vec::new()
    }
    fn create_collaboration_session(
        &mut self,
        _participants: &[String],
        _config: &Value,
    ) -> Result<CollaborationSessionInfo, WarpError> {
        Err(WarpError::Unavailable("qr-warp-terminal not yet available (W3 part C)".into()))
    }
    fn get_optimal_terminal_routing(&self, _command: &str, _user: &str) -> Result<i64, WarpError> {
        Err(WarpError::Unavailable("qr-warp-terminal not yet available (W3 part C)".into()))
    }
    fn load_balancing_strategy(&self) -> &str {
        "intelligent"
    }
}

impl WarpRevenueBackend for UnavailableWarpBackends {
    fn project_annual_revenue(&self, _slot: TerminalSlot, _scenario: &str) -> Result<f64, WarpError> {
        Err(WarpError::Unavailable("qr-warp-revenue not yet available (W3 part C)".into()))
    }
    fn optimize_terminal_performance(&mut self, _slot: TerminalSlot) -> Result<(), WarpError> {
        Err(WarpError::Unavailable("qr-warp-revenue not yet available (W3 part C)".into()))
    }
}

impl RevenueScientistBackend for UnavailableWarpBackends {
    fn conduct_revenue_experiment(&self, _design: &Value) -> Result<ExperimentInfo, WarpError> {
        Err(WarpError::Unavailable("qr-warp-revenue not yet available (W3 part C)".into()))
    }
}

/// A Warp-Speed command handler (Julia: the `command_handlers` Dict
/// values).
pub type WarpHandlerFn =
    fn(&mut WarpSpeedAdapter, &ParsedCommand) -> JuliaCommandResult;

/// Julia `WarpSpeedAdapter <: UniversalCommandAdapter`.
pub struct WarpSpeedAdapter {
    pub adapter_id: String,
    /// The part-C backends (Julia: `terminal_manager` /
    /// `revenue_scientist`). `None` until supplied — the source's
    /// `Union{..., Nothing}` fields.
    pub terminal_backend: Option<Box<dyn WarpTerminalBackend>>,
    pub revenue_backend: Option<Box<dyn WarpRevenueBackend>>,
    pub scientist_backend: Option<Box<dyn RevenueScientistBackend>>,
    pub command_handlers: HashMap<String, WarpHandlerFn>,
    pub command_capabilities: HashMap<String, Vec<String>>,
    pub commands_executed: i64,
    pub total_etd_generated: f64,
    pub success_rate: f64,
    pub auto_optimize: bool,
    pub collaboration_enabled: bool,
    pub scientific_mode: bool,
}

/// Julia `initialize_warp_speed_commands(user1_id="kev",
/// user2_id="ryan")` — the source initialises the dual terminals and
/// the revenue scientist from the part-C modules; in the port those
/// arrive as backends (see [`WarpSpeedAdapter::with_backends`]). This
/// constructor mirrors the source's defaults with no backends
/// attached, which is the state the adapter is in until part C lands.
pub fn initialize_warp_speed_commands(_user1_id: &str, _user2_id: &str) -> WarpSpeedAdapter {
    WarpSpeedAdapter {
        adapter_id: generate_uuid4(),
        terminal_backend: None,
        revenue_backend: None,
        scientist_backend: None,
        command_handlers: create_warp_speed_handlers(),
        command_capabilities: warp_command_capabilities(),
        commands_executed: 0,
        total_etd_generated: 0.0,
        success_rate: 1.0,
        auto_optimize: true,
        collaboration_enabled: true,
        scientific_mode: true,
    }
}

/// The source's `command_capabilities` table, verbatim.
pub fn warp_command_capabilities() -> HashMap<String, Vec<String>> {
    let entries: [(&str, &[&str]); 6] = [
        ("revenue", &["track", "optimize", "project", "analyze", "report"]),
        ("terminal", &["switch", "status", "configure", "sync", "balance"]),
        ("collaborate", &["start", "join", "sync", "share", "end"]),
        ("monetize", &["activate", "configure", "optimize", "report", "forecast"]),
        ("optimize", &["performance", "efficiency", "routing", "collaboration", "auto"]),
        ("scientist", &["experiment", "analyze", "model", "validate", "publish"]),
    ];
    entries
        .iter()
        .map(|(k, v)| (k.to_string(), v.iter().map(|s| s.to_string()).collect()))
        .collect()
}

/// Julia `create_warp_speed_handlers` — the handler registry.
pub fn create_warp_speed_handlers() -> HashMap<String, WarpHandlerFn> {
    HashMap::from([
        ("revenue".to_string(), handle_revenue_command as WarpHandlerFn),
        ("terminal".to_string(), handle_terminal_command as WarpHandlerFn),
        ("collaborate".to_string(), handle_collaborate_command as WarpHandlerFn),
        ("monetize".to_string(), handle_monetize_command as WarpHandlerFn),
        ("optimize".to_string(), handle_optimize_command as WarpHandlerFn),
        ("scientist".to_string(), handle_scientist_command as WarpHandlerFn),
    ])
}

/// A UUID4-shaped id (Julia: `string(uuid4())`; the source's RNG is a
/// clock-seeded generator here).
pub fn generate_uuid4() -> String {
    let mut rng = Rng::from_time();
    let mut hex = String::new();
    for _ in 0..32 {
        hex.push_str(&format!("{:x}", rng.next_range_i64(0, 15)));
    }
    let nibbles: Vec<u8> = (0..32)
        .map(|i| u8::from_str_radix(&hex[i..i + 1], 16).unwrap_or(0))
        .collect();
    let variant_hex = format!("{:x}", 0b1000 | (nibbles[16] & 0b0011));
    format!(
        "{}-{}-4{}-{}{}-{}",
        &hex[0..8],
        &hex[8..12],
        &hex[12..15],
        variant_hex,
        &hex[17..20],
        &hex[20..32]
    )
}

impl WarpSpeedAdapter {
    /// Attach part-C backends (the port's counterpart of the source
    /// constructor's terminal-manager / revenue-scientist
    /// initialisation).
    pub fn with_backends(
        mut self,
        terminal: Box<dyn WarpTerminalBackend>,
        revenue: Box<dyn WarpRevenueBackend>,
        scientist: Box<dyn RevenueScientistBackend>,
    ) -> Self {
        self.terminal_backend = Some(terminal);
        self.revenue_backend = Some(revenue);
        self.scientist_backend = Some(scientist);
        self
    }

    fn terminal_backend(&self) -> Result<&dyn WarpTerminalBackend, WarpError> {
        self.terminal_backend
            .as_deref()
            .ok_or_else(|| WarpError::Unavailable("terminal manager not initialized".into()))
    }

    /// Julia `perform_auto_optimization` — optimise both terminals and
    /// note the intelligent-routing refresh. Backend failures are
    /// reported in the returned notes rather than hidden.
    pub fn perform_auto_optimization(&mut self) -> Vec<String> {
        let mut notes = Vec::new();
        if self.terminal_backend.is_some() {
            if let Some(revenue) = self.revenue_backend.as_deref_mut() {
                for slot in [TerminalSlot::One, TerminalSlot::Two] {
                    match revenue.optimize_terminal_performance(slot) {
                        Ok(()) => notes.push(format!("optimized terminal {slot:?}")),
                        Err(e) => notes.push(format!("optimize terminal {slot:?}: {e}")),
                    }
                }
            }
            if let Ok(terminal) = self.terminal_backend() {
                if terminal.load_balancing_strategy() == "intelligent" {
                    notes.push("Updated intelligent routing rules".to_string());
                }
            }
        }
        notes
    }
}

impl UniversalCommandAdapter for WarpSpeedAdapter {
    fn adapter_type_name(&self) -> &str {
        "WarpSpeedAdapter"
    }

    /// Julia `parse_command` (WarpSpeedAdapter method) — universal
    /// parsing plus the Warp-Speed extras for known commands.
    fn parse_command(&self, input: &str) -> Result<ParsedCommand, ProtocolError> {
        let mut parsed = parse_universal_syntax(input)?;
        if let Some(command) = parsed.command.clone() {
            if self.command_capabilities.contains_key(&command) {
                parsed
                    .extras
                    .insert("warp_speed_command".into(), Value::Bool(true));
                parsed.extras.insert(
                    "revenue_tracking".into(),
                    Value::Bool(parsed.arg_or("etd", "true") != "false"),
                );
                parsed.extras.insert(
                    "collaboration_mode".into(),
                    Value::String(parsed.arg_or("collab", "auto").to_string()),
                );
                parsed.extras.insert(
                    "optimization_level".into(),
                    Value::String(parsed.arg_or("optimize", "auto").to_string()),
                );
                if let Some(q) = parsed.arg_str("Q") {
                    if q.contains("I am") || q.contains("i am") {
                        let identity = extract_user_identity(q);
                        parsed
                            .extras
                            .insert("user_identity".into(), Value::String(identity));
                    }
                }
                let target = determine_target_terminal(&parsed, self.terminal_backend.as_deref());
                parsed
                    .extras
                    .insert("target_terminal".into(), Value::Number(target.into()));
            }
        }
        Ok(parsed)
    }

    /// Julia `execute_command` (WarpSpeedAdapter method) — dispatch
    /// through the handler registry with the source's metric updates
    /// and every-10th-command auto-optimisation.
    fn execute_command(&self, parsed: &ParsedCommand) -> Result<JuliaCommandResult, ProtocolError> {
        // Dispatch through the same handler registry as the inherent
        // [`WarpSpeedAdapter::execute`]. The trait's `&self` cannot
        // mutate this adapter (or its backends), so run the handlers
        // on a backend-less view holding the same handlers, flags and
        // metric snapshot; metric updates and backend mutations stay
        // on the inherent `&mut` path.
        let mut view = WarpSpeedAdapter {
            adapter_id: self.adapter_id.clone(),
            terminal_backend: None,
            revenue_backend: None,
            scientist_backend: None,
            command_handlers: self.command_handlers.clone(),
            command_capabilities: self.command_capabilities.clone(),
            commands_executed: self.commands_executed,
            total_etd_generated: self.total_etd_generated,
            success_rate: self.success_rate,
            auto_optimize: self.auto_optimize,
            collaboration_enabled: self.collaboration_enabled,
            scientific_mode: self.scientific_mode,
        };
        Ok(view.execute(parsed))
    }

    /// Julia `get_capabilities` (WarpSpeedAdapter method).
    fn get_capabilities(&self) -> Result<HashMap<String, bool>, ProtocolError> {
        Ok(HashMap::from([
            ("revenue_tracking".into(), true),
            ("dual_terminals".into(), true),
            ("collaboration".into(), self.collaboration_enabled),
            ("auto_optimization".into(), self.auto_optimize),
            ("scientific_analysis".into(), self.scientific_mode),
            ("etd_calculation".into(), true),
            ("quantum_processing".into(), true),
            ("blockchain_anchoring".into(), true),
            ("identity_routing".into(), true),
            ("performance_analytics".into(), true),
        ]))
    }
}

impl WarpSpeedAdapter {
    /// The source's `execute_command` body (mutable, as in the
    /// source).
    pub fn execute(&mut self, parsed: &ParsedCommand) -> JuliaCommandResult {
        let Some(command) = parsed.command.clone() else {
            return create_error_result("No command specified");
        };
        let Some(handler) = self.command_handlers.get(&command).copied() else {
            return create_error_result(&format!("Unknown Warp-Speed command: {command}"));
        };
        let result = handler(self, parsed);
        self.commands_executed += 1;
        if let Some(etd) = result.result.get("etd_generated").and_then(|v| v.as_f64()) {
            self.total_etd_generated += etd;
        }
        let outcome = if result.success { 1.0 } else { 0.0 };
        self.success_rate = 0.9 * self.success_rate + 0.1 * outcome;
        if self.auto_optimize && self.commands_executed % 10 == 0 {
            let _ = self.perform_auto_optimization();
        }
        result
    }
}

// ============================================================================
// Top-level handlers (the source's dispatchers)
// ============================================================================

fn action_of(parsed: &ParsedCommand) -> &str {
    parsed.arg_or("action", "status")
}

fn undefined_sub_handler(name: &str) -> JuliaCommandResult {
    create_error_result(&format!(
        "Sub-handler {name} is named in the source's dispatch but not defined in warp_speed_commands.jl"
    ))
}

/// Julia `handle_revenue_command`.
pub fn handle_revenue_command(adapter: &mut WarpSpeedAdapter, parsed: &ParsedCommand) -> JuliaCommandResult {
    match action_of(parsed) {
        "track" => handle_revenue_track(adapter, parsed),
        "optimize" => undefined_sub_handler("handle_revenue_optimize"),
        "project" => undefined_sub_handler("handle_revenue_project"),
        "analyze" => undefined_sub_handler("handle_revenue_analyze"),
        "report" => undefined_sub_handler("handle_revenue_report"),
        _ => handle_revenue_status(adapter, parsed),
    }
}

/// Julia `handle_terminal_command`.
pub fn handle_terminal_command(adapter: &mut WarpSpeedAdapter, parsed: &ParsedCommand) -> JuliaCommandResult {
    let _ = adapter;
    match action_of(parsed) {
        "switch" => undefined_sub_handler("handle_terminal_switch"),
        "configure" => undefined_sub_handler("handle_terminal_configure"),
        "sync" => undefined_sub_handler("handle_terminal_sync"),
        "balance" => undefined_sub_handler("handle_terminal_balance"),
        _ => undefined_sub_handler("handle_terminal_status"),
    }
}

/// Julia `handle_collaborate_command`.
pub fn handle_collaborate_command(adapter: &mut WarpSpeedAdapter, parsed: &ParsedCommand) -> JuliaCommandResult {
    match action_of(parsed) {
        "start" => handle_collaboration_start(adapter, parsed),
        "join" => undefined_sub_handler("handle_collaboration_join"),
        "sync" => undefined_sub_handler("handle_collaboration_sync"),
        "share" => undefined_sub_handler("handle_collaboration_share"),
        "end" => undefined_sub_handler("handle_collaboration_end"),
        _ => undefined_sub_handler("handle_collaboration_status"),
    }
}

/// Julia `handle_monetize_command` — none of its sub-handlers are
/// defined in the source.
pub fn handle_monetize_command(_adapter: &mut WarpSpeedAdapter, parsed: &ParsedCommand) -> JuliaCommandResult {
    match action_of(parsed) {
        "activate" => undefined_sub_handler("handle_monetization_activate"),
        "configure" => undefined_sub_handler("handle_monetization_configure"),
        "optimize" => undefined_sub_handler("handle_monetization_optimize"),
        "forecast" => undefined_sub_handler("handle_monetization_forecast"),
        _ => undefined_sub_handler("handle_monetization_status"),
    }
}

/// Julia `handle_optimize_command` — dispatches on `target`; none of
/// its sub-handlers are defined in the source.
pub fn handle_optimize_command(_adapter: &mut WarpSpeedAdapter, parsed: &ParsedCommand) -> JuliaCommandResult {
    match parsed.arg_or("target", "all") {
        "performance" => undefined_sub_handler("handle_performance_optimization"),
        "efficiency" => undefined_sub_handler("handle_efficiency_optimization"),
        "routing" => undefined_sub_handler("handle_routing_optimization"),
        "collaboration" => undefined_sub_handler("handle_collaboration_optimization"),
        _ => undefined_sub_handler("handle_comprehensive_optimization"),
    }
}

/// Julia `handle_scientist_command`.
pub fn handle_scientist_command(adapter: &mut WarpSpeedAdapter, parsed: &ParsedCommand) -> JuliaCommandResult {
    match action_of(parsed) {
        "experiment" => handle_scientific_experiment(adapter, parsed),
        "analyze" => undefined_sub_handler("handle_scientific_analysis"),
        "model" => undefined_sub_handler("handle_scientific_modeling"),
        "validate" => undefined_sub_handler("handle_scientific_validation"),
        "publish" => undefined_sub_handler("handle_scientific_publication"),
        _ => undefined_sub_handler("handle_scientist_status"),
    }
}

// ============================================================================
// Defined sub-handlers
// ============================================================================

/// Julia `handle_revenue_status` — the comprehensive revenue status
/// report from dual-terminal performance.
pub fn handle_revenue_status(adapter: &mut WarpSpeedAdapter, _parsed: &ParsedCommand) -> JuliaCommandResult {
    let Ok(terminal) = adapter.terminal_backend() else {
        return create_error_result("Terminal manager not initialized");
    };
    let performance = match terminal.track_dual_performance() {
        Ok(p) => p,
        Err(e) => return create_error_result(&format!("track_dual_performance failed: {e}")),
    };
    let annual = match (adapter.revenue_backend.as_deref(), terminal.terminal(TerminalSlot::One)) {
        (Some(revenue), Some(_)) => revenue
            .project_annual_revenue(TerminalSlot::One, "base")
            .unwrap_or(0.0),
        _ => 0.0,
    };
    let status_report = json!({
        "timestamp": now_epoch_secs(),
        "total_etd_generated": performance.combined_etd,
        "collaboration_bonus": performance.collaboration_bonus,
        "system_efficiency": performance.system_efficiency,
        "terminal_1_status": format_terminal_status(terminal.terminal(TerminalSlot::One).as_ref()),
        "terminal_2_status": format_terminal_status(terminal.terminal(TerminalSlot::Two).as_ref()),
        "active_collaborations": terminal.active_session_count(),
        "optimization_opportunities": performance.optimization_opportunities,
        "performance_grade": calculate_performance_grade(performance.system_efficiency),
        "revenue_velocity": calculate_revenue_velocity(terminal),
        "projection_daily": project_daily_revenue(terminal),
        "projection_annual": annual,
    });
    JuliaCommandResult {
        success: true,
        command: "revenue_status".into(),
        result: status_report.clone(),
        etd_value: calculate_etd_value(5.0, 1.5, 2.0),
        blockchain_record: None,
        quantum_metrics: create_quantum_metrics(2, 0.95),
        execution_time: 5.0,
        knowledge_hash: hash_knowledge(&status_report),
    }
}

/// Julia `handle_revenue_track` — apply tracking configuration to
/// both terminals.
pub fn handle_revenue_track(adapter: &mut WarpSpeedAdapter, parsed: &ParsedCommand) -> JuliaCommandResult {
    let user_id = parsed
        .extras
        .get("user_identity")
        .and_then(|v| v.as_str())
        .unwrap_or("unknown")
        .to_string();
    let tracking_config = json!({
        "user_id": user_id,
        "granularity": parsed.arg_or("granularity", "real_time"),
        "metrics": parsed.arg_or("metrics", "all"),
        "alerts": parsed.arg_or("alerts", "true") == "true",
        "blockchain_anchor": parsed.arg_or("blockchain", "false") == "true",
    });
    let alerts = tracking_config["alerts"].as_bool().unwrap_or(false);
    let anchor = tracking_config["blockchain_anchor"].as_bool().unwrap_or(false);
    let mut active_terminals = 0;
    if let Some(terminal) = adapter.terminal_backend.as_deref_mut() {
        for slot in [TerminalSlot::One, TerminalSlot::Two] {
            if let Some(t) = terminal.terminal_mut(slot) {
                active_terminals += 1;
                t.blockchain_verified = anchor;
                if alerts {
                    t.alert_thresholds.insert("tracking_enabled".into(), 1.0);
                }
            }
        }
    }
    let result_data = json!({
        "tracking_enabled": true,
        "configuration": tracking_config,
        "active_terminals": active_terminals,
        "estimated_etd_impact": 1000.0,
        "blockchain_anchored": anchor,
    });
    JuliaCommandResult {
        success: true,
        command: "revenue_track".into(),
        result: result_data.clone(),
        etd_value: calculate_etd_value(3.0, 1.2, 1.0),
        blockchain_record: if anchor {
            Some(create_mock_blockchain_record())
        } else {
            None
        },
        quantum_metrics: create_quantum_metrics(1, 0.9),
        execution_time: 3.0,
        knowledge_hash: hash_knowledge(&result_data),
    }
}

/// Julia `handle_collaboration_start` — open a collaboration session
/// between the terminals.
pub fn handle_collaboration_start(adapter: &mut WarpSpeedAdapter, parsed: &ParsedCommand) -> JuliaCommandResult {
    let Some(terminal) = adapter.terminal_backend.as_deref_mut() else {
        return create_error_result("Terminal manager not available");
    };
    let participants = terminal.user_profiles();
    let mode = parsed.arg_or("mode", "real_time").to_string();
    let sync_frequency: f64 = parsed
        .arg_str("sync")
        .and_then(|s| s.parse().ok())
        .unwrap_or(30.0);
    let session_config = json!({
        "mode": mode,
        "sync_frequency": sync_frequency,
        "shared_context": {"etd_sharing": true, "optimization_sync": true},
    });
    let session = match terminal.create_collaboration_session(&participants, &session_config) {
        Ok(s) => s,
        Err(e) => return create_error_result(&format!("create_collaboration_session failed: {e}")),
    };
    let base_etd: f64 = [TerminalSlot::One, TerminalSlot::Two]
        .iter()
        .filter_map(|slot| terminal.terminal(*slot))
        .map(|t| t.accumulated_etd)
        .sum();
    let collaboration_bonus = base_etd * 0.15;
    let result_data = json!({
        "session_id": session.session_id,
        "participants": participants,
        "mode": session.collaboration_mode,
        "sync_frequency": session.sync_frequency,
        "collaboration_bonus": collaboration_bonus,
        "expected_efficiency_gain": "25-40%",
        "status": "active",
    });
    JuliaCommandResult {
        success: true,
        command: "collaboration_start".into(),
        result: result_data.clone(),
        etd_value: calculate_etd_value(8.0, 2.0, 2.0),
        blockchain_record: None,
        quantum_metrics: create_quantum_metrics(2, 0.95),
        execution_time: 8.0,
        knowledge_hash: hash_knowledge(&result_data),
    }
}

/// Julia `handle_scientific_experiment` — design and conduct a
/// revenue experiment through the scientist backend.
pub fn handle_scientific_experiment(adapter: &mut WarpSpeedAdapter, parsed: &ParsedCommand) -> JuliaCommandResult {
    let Some(scientist) = adapter.scientist_backend.as_deref() else {
        return create_error_result("Revenue scientist not available");
    };
    let experiment_type = parsed.arg_or("type", "a_b_test");
    let hypothesis = parsed
        .arg_or("hypothesis", "Optimization increases ETD generation");
    let duration_days: i64 = parsed
        .arg_str("duration")
        .and_then(|s| s.parse().ok())
        .unwrap_or(7);
    let experiment_design = json!({
        "title": format!("Revenue Optimization Experiment - {}", now_epoch_secs()),
        "hypothesis": hypothesis,
        "objectives": ["Measure ETD improvement", "Validate optimization strategies", "Identify best practices"],
        "experimental_design": experiment_type,
        "sample_size": 100,
        "duration_days": duration_days,
        "primary_metrics": ["etd_generation_rate", "efficiency_score", "user_satisfaction"],
        "success_criteria": {
            "etd_improvement": 0.15,
            "efficiency_gain": 0.10,
            "statistical_significance": 0.05,
        },
    });
    let experiment = match scientist.conduct_revenue_experiment(&experiment_design) {
        Ok(e) => e,
        Err(e) => return create_error_result(&format!("conduct_revenue_experiment failed: {e}")),
    };
    let result_data = json!({
        "experiment_id": experiment.experiment_id,
        "title": experiment.title,
        "hypothesis": experiment.hypothesis,
        "status": experiment.validation_status,
        "duration": experiment.duration_days,
        "statistical_significance": experiment.statistical_significance,
        "effect_sizes": experiment.effect_sizes,
        "conclusions": experiment.conclusions,
        "recommendations": experiment.recommendations,
        "peer_reviewed": experiment.peer_reviewed,
    });
    JuliaCommandResult {
        success: true,
        command: "scientific_experiment".into(),
        result: result_data.clone(),
        etd_value: calculate_etd_value(300.0, 5.0, 2.0),
        blockchain_record: None,
        quantum_metrics: create_quantum_metrics(5, 0.98),
        execution_time: 300.0,
        knowledge_hash: hash_knowledge(&result_data),
    }
}

// ============================================================================
// Helpers (the source's helper functions)
// ============================================================================

/// Julia `extract_user_identity` — strip "I am", lowercase, and map
/// the known users.
pub fn extract_user_identity(q_value: &str) -> String {
    let stripped = q_value
        .strip_prefix("I am ")
        .or_else(|| q_value.strip_prefix("i am "))
        .unwrap_or(q_value);
    let identity = stripped.trim().to_lowercase();
    if identity.contains("kev") {
        "kev".to_string()
    } else if identity.contains("ryan") {
        "ryan".to_string()
    } else if identity.contains("oveshen") {
        "oveshen".to_string()
    } else {
        identity
    }
}

/// Julia `determine_target_terminal` — routing through the terminal
/// backend when available, defaulting to terminal 1.
pub fn determine_target_terminal(
    parsed: &ParsedCommand,
    manager: Option<&dyn WarpTerminalBackend>,
) -> i64 {
    if let Some(manager) = manager {
        let user = parsed
            .extras
            .get("user_identity")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        if let Ok(selected) = manager.get_optimal_terminal_routing(parsed.command_name(), user) {
            return selected;
        }
    }
    1
}

/// Julia `format_terminal_status`.
pub fn format_terminal_status(terminal: Option<&TerminalStatus>) -> Value {
    match terminal {
        None => json!({"status": "inactive", "message": "Terminal not initialized"}),
        Some(t) => json!({
            "status": "active",
            "user": t.user_identity,
            "etd_accumulated": t.accumulated_etd,
            "etd_rate": t.current_etd_rate,
            "efficiency": t.efficiency_score,
            "consciousness": t.consciousness_level,
            "quantum_coherence": t.quantum_coherence,
            "commands_executed": t.commands_executed,
        }),
    }
}

/// Julia `calculate_performance_grade`.
pub fn calculate_performance_grade(efficiency: f64) -> &'static str {
    if efficiency >= 0.95 {
        "A+"
    } else if efficiency >= 0.9 {
        "A"
    } else if efficiency >= 0.85 {
        "B+"
    } else if efficiency >= 0.8 {
        "B"
    } else if efficiency >= 0.75 {
        "C+"
    } else {
        "C"
    }
}

/// Julia `calculate_revenue_velocity` — combined ETD per hour.
pub fn calculate_revenue_velocity(manager: &dyn WarpTerminalBackend) -> f64 {
    [TerminalSlot::One, TerminalSlot::Two]
        .iter()
        .filter_map(|slot| manager.terminal(*slot))
        .map(|t| t.current_etd_rate * 3600.0)
        .sum()
}

/// Julia `project_daily_revenue` — hourly velocity × 8 active hours.
pub fn project_daily_revenue(manager: &dyn WarpTerminalBackend) -> f64 {
    calculate_revenue_velocity(manager) * 8.0
}

/// Julia `create_error_result`.
pub fn create_error_result(message: &str) -> JuliaCommandResult {
    let error_data = json!({
        "error": true,
        "message": message,
        "timestamp": now_epoch_secs(),
    });
    JuliaCommandResult {
        success: false,
        command: "error".into(),
        result: error_data.clone(),
        etd_value: calculate_etd_value(1.0, 0.1, 1.0),
        blockchain_record: None,
        quantum_metrics: create_quantum_metrics(1, 0.1),
        execution_time: 1.0,
        knowledge_hash: hash_knowledge(&error_data),
    }
}

/// Julia `create_mock_blockchain_record` — the source's mock record
/// (its hash is the first 16 hex chars of the timestamp hash, with no
/// `0x` prefix, as written).
pub fn create_mock_blockchain_record() -> BlockchainRecord {
    BlockchainRecord {
        transaction_hash: sha256_hex(&now_epoch_secs().to_string())[..16].to_string(),
        network: "polygon".into(),
        timestamp: now_epoch_secs(),
        verified: true,
        block_number: Some(12345678),
        gas_used: Some(0.001),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capabilities_table_and_registry() {
        let caps = warp_command_capabilities();
        assert_eq!(caps.len(), 6);
        assert_eq!(caps["revenue"], vec!["track", "optimize", "project", "analyze", "report"]);
        assert_eq!(caps["scientist"][0], "experiment");
        let handlers = create_warp_speed_handlers();
        assert_eq!(handlers.len(), 6);
        let adapter = initialize_warp_speed_commands("kev", "ryan");
        assert_eq!(adapter.success_rate, 1.0);
        assert_eq!(adapter.commands_executed, 0);
        assert!(adapter.terminal_backend.is_none());
        let adapter_caps = adapter.get_capabilities().unwrap();
        assert!(adapter_caps["revenue_tracking"]);
        assert!(adapter_caps["collaboration"]);
    }

    #[test]
    fn extract_identity() {
        assert_eq!(extract_user_identity("I am Kev"), "kev");
        assert_eq!(extract_user_identity("i am Ryan"), "ryan");
        assert_eq!(extract_user_identity("I am Oveshen Govender"), "oveshen");
        assert_eq!(extract_user_identity("I am Someone Else"), "someone else");
    }

    #[test]
    fn performance_grades() {
        assert_eq!(calculate_performance_grade(0.97), "A+");
        assert_eq!(calculate_performance_grade(0.9), "A");
        assert_eq!(calculate_performance_grade(0.85), "B+");
        assert_eq!(calculate_performance_grade(0.8), "B");
        assert_eq!(calculate_performance_grade(0.75), "C+");
        assert_eq!(calculate_performance_grade(0.5), "C");
    }

    #[test]
    fn error_result_shape() {
        let r = create_error_result("boom");
        assert!(!r.success);
        assert_eq!(r.command, "error");
        assert_eq!(r.result["message"], "boom");
        assert_eq!(r.result["error"], true);
    }

    #[test]
    fn parse_adds_warp_extras() {
        let adapter = initialize_warp_speed_commands("kev", "ryan");
        let parsed = adapter
            .parse_command("/revenue action=\"track\" Q=\"I am Kev\" etd=false")
            .unwrap();
        assert_eq!(parsed.extras["warp_speed_command"], true);
        assert_eq!(parsed.extras["revenue_tracking"], false);
        assert_eq!(parsed.extras["user_identity"], "kev");
        assert_eq!(parsed.extras["target_terminal"], 1); // no backend → default
        // Unknown commands get no extras.
        let other = adapter.parse_command("/deploy").unwrap();
        assert!(other.extras.get("warp_speed_command").is_none());
    }

    #[test]
    fn execute_unknown_and_missing() {
        let mut adapter = initialize_warp_speed_commands("kev", "ryan");
        let parsed = adapter.parse_command("/unknowncmd").unwrap();
        let r = adapter.execute(&parsed);
        assert!(!r.success);
        assert!(r.result["message"]
            .as_str()
            .unwrap()
            .contains("Unknown Warp-Speed command"));
        let empty = ParsedCommand::default();
        let r2 = adapter.execute(&empty);
        assert_eq!(r2.result["message"], "No command specified");
        // Aligned to the source's contract: both early-return errors
        // bypass the metric updates entirely — the rate is untouched
        // and nothing was counted as executed.
        assert_eq!(adapter.success_rate, 1.0);
        assert_eq!(adapter.commands_executed, 0);
        // A handler that runs and returns an error result DOES update:
        // 0.9 × 1.0 + 0.1 × 0 = 0.9, and the execution is counted.
        let parsed3 = adapter.parse_command("/revenue").unwrap();
        let r3 = adapter.execute(&parsed3);
        assert!(!r3.success);
        assert!((adapter.success_rate - 0.9).abs() < 1e-12);
        assert_eq!(adapter.commands_executed, 1);
    }

    #[test]
    fn undefined_sub_handlers_report_source_gap() {
        let mut adapter = initialize_warp_speed_commands("kev", "ryan");
        let parsed = adapter.parse_command("/revenue action=\"optimize\"").unwrap();
        let r = adapter.execute(&parsed);
        assert!(!r.success);
        assert!(r.result["message"]
            .as_str()
            .unwrap()
            .contains("not defined in warp_speed_commands.jl"));
        let parsed2 = adapter.parse_command("/monetize action=\"activate\"").unwrap();
        let r2 = adapter.execute(&parsed2);
        assert!(!r2.success);
    }

    #[test]
    fn revenue_status_without_backend_errors() {
        let mut adapter = initialize_warp_speed_commands("kev", "ryan");
        let parsed = adapter.parse_command("/revenue").unwrap();
        let r = adapter.execute(&parsed);
        assert!(!r.success);
        assert_eq!(r.result["message"], "Terminal manager not initialized");
    }

    /// Scripted part-C backends for handler tests.
    struct ScriptedBackends {
        terminals: [Option<TerminalStatus>; 2],
    }

    fn terminal(user: &str, etd: f64, rate: f64) -> TerminalStatus {
        TerminalStatus {
            user_identity: user.into(),
            accumulated_etd: etd,
            current_etd_rate: rate,
            efficiency_score: 0.9,
            consciousness_level: "GAMMA".into(),
            quantum_coherence: 0.8,
            commands_executed: 3,
            blockchain_verified: false,
            alert_thresholds: HashMap::new(),
        }
    }

    impl ScriptedBackends {
        fn new() -> Self {
            ScriptedBackends {
                terminals: [Some(terminal("kev", 1000.0, 0.5)), Some(terminal("ryan", 2000.0, 0.25))],
            }
        }
        fn slot_idx(slot: TerminalSlot) -> usize {
            match slot {
                TerminalSlot::One => 0,
                TerminalSlot::Two => 1,
            }
        }
    }

    impl WarpTerminalBackend for ScriptedBackends {
        fn track_dual_performance(&self) -> Result<DualPerformance, WarpError> {
            Ok(DualPerformance {
                combined_etd: 3000.0,
                collaboration_bonus: 450.0,
                system_efficiency: 0.92,
                optimization_opportunities: vec!["routing".into()],
            })
        }
        fn terminal(&self, slot: TerminalSlot) -> Option<TerminalStatus> {
            self.terminals[Self::slot_idx(slot)].clone()
        }
        fn terminal_mut(&mut self, slot: TerminalSlot) -> Option<&mut TerminalStatus> {
            self.terminals[Self::slot_idx(slot)].as_mut()
        }
        fn active_session_count(&self) -> usize {
            2
        }
        fn user_profiles(&self) -> Vec<String> {
            vec!["kev".into(), "ryan".into()]
        }
        fn create_collaboration_session(
            &mut self,
            _participants: &[String],
            config: &Value,
        ) -> Result<CollaborationSessionInfo, WarpError> {
            Ok(CollaborationSessionInfo {
                session_id: "sess-1".into(),
                collaboration_mode: config["mode"].as_str().unwrap_or("").to_string(),
                sync_frequency: config["sync_frequency"].as_f64().unwrap_or(0.0),
            })
        }
        fn get_optimal_terminal_routing(&self, _cmd: &str, _user: &str) -> Result<i64, WarpError> {
            Ok(2)
        }
        fn load_balancing_strategy(&self) -> &str {
            "intelligent"
        }
    }

    impl WarpRevenueBackend for ScriptedBackends {
        fn project_annual_revenue(&self, _slot: TerminalSlot, _scenario: &str) -> Result<f64, WarpError> {
            Ok(5_000_000.0)
        }
        fn optimize_terminal_performance(&mut self, _slot: TerminalSlot) -> Result<(), WarpError> {
            Ok(())
        }
    }

    impl RevenueScientistBackend for ScriptedBackends {
        fn conduct_revenue_experiment(&self, design: &Value) -> Result<ExperimentInfo, WarpError> {
            Ok(ExperimentInfo {
                experiment_id: "exp-1".into(),
                title: design["title"].as_str().unwrap_or("").to_string(),
                hypothesis: design["hypothesis"].as_str().unwrap_or("").to_string(),
                validation_status: "validated".into(),
                duration_days: design["duration_days"].as_i64().unwrap_or(0),
                statistical_significance: 0.03,
                effect_sizes: HashMap::from([("etd".into(), 0.2)]),
                conclusions: vec!["works".into()],
                recommendations: vec!["ship".into()],
                peer_reviewed: true,
            })
        }
    }

    fn scripted_adapter() -> WarpSpeedAdapter {
        initialize_warp_speed_commands("kev", "ryan").with_backends(
            Box::new(ScriptedBackends::new()),
            Box::new(ScriptedBackends::new()),
            Box::new(ScriptedBackends::new()),
        )
    }

    #[test]
    fn revenue_status_with_backends() {
        let mut adapter = scripted_adapter();
        let parsed = adapter.parse_command("/revenue").unwrap();
        // Routing through the scripted backend selects terminal 2.
        assert_eq!(parsed.extras["target_terminal"], 2);
        let r = adapter.execute(&parsed);
        assert!(r.success, "result: {}", r.result);
        assert_eq!(r.command, "revenue_status");
        assert_eq!(r.result["total_etd_generated"], 3000.0);
        assert_eq!(r.result["performance_grade"], "A");
        // Velocity: (0.5 + 0.25) × 3600 = 2700/h; daily = ×8.
        assert_eq!(r.result["revenue_velocity"], 2700.0);
        assert_eq!(r.result["projection_daily"], 21600.0);
        assert_eq!(r.result["projection_annual"], 5_000_000.0);
        assert_eq!(r.result["active_collaborations"], 2);
        assert_eq!(r.result["terminal_1_status"]["user"], "kev");
    }

    #[test]
    fn revenue_track_applies_config() {
        let mut adapter = scripted_adapter();
        let parsed = adapter
            .parse_command("/revenue action=\"track\" blockchain=true")
            .unwrap();
        let r = adapter.execute(&parsed);
        assert!(r.success);
        assert_eq!(r.result["active_terminals"], 2);
        assert_eq!(r.result["blockchain_anchored"], true);
        assert!(r.blockchain_record.is_some());
        let backend = adapter.terminal_backend.as_deref().unwrap();
        let t = backend.terminal(TerminalSlot::One).unwrap();
        assert!(t.blockchain_verified);
        assert_eq!(t.alert_thresholds["tracking_enabled"], 1.0);
    }

    #[test]
    fn collaboration_start_with_backends() {
        let mut adapter = scripted_adapter();
        let parsed = adapter.parse_command("/collaborate action=\"start\"").unwrap();
        let r = adapter.execute(&parsed);
        assert!(r.success);
        assert_eq!(r.result["session_id"], "sess-1");
        assert_eq!(r.result["participants"], json!(["kev", "ryan"]));
        // (1000 + 2000) × 15% bonus.
        assert_eq!(r.result["collaboration_bonus"], 450.0);
    }

    #[test]
    fn scientific_experiment_with_backends() {
        let mut adapter = scripted_adapter();
        let parsed = adapter
            .parse_command("/scientist action=\"experiment\" duration=\"14\"")
            .unwrap();
        let r = adapter.execute(&parsed);
        assert!(r.success);
        assert_eq!(r.result["experiment_id"], "exp-1");
        assert_eq!(r.result["duration"], 14);
        assert_eq!(r.result["peer_reviewed"], true);
        assert_eq!(r.execution_time, 300.0);
    }

    #[test]
    fn unavailable_backends_stub() {
        let stub = UnavailableWarpBackends;
        assert!(stub.track_dual_performance().is_err());
        assert!(stub.project_annual_revenue(TerminalSlot::One, "base").is_err());
        assert!(stub.conduct_revenue_experiment(&json!({})).is_err());
        assert!(stub.terminal(TerminalSlot::One).is_none());
    }

    #[test]
    fn mock_blockchain_record_shape() {
        let record = create_mock_blockchain_record();
        assert_eq!(record.transaction_hash.len(), 16);
        assert_eq!(record.network, "polygon");
        assert_eq!(record.block_number, Some(12345678));
        assert_eq!(record.gas_used, Some(0.001));
    }

    #[test]
    fn uuid4_shape() {
        let id = generate_uuid4();
        assert_eq!(id.len(), 36);
        assert_eq!(id.chars().nth(14), Some('4'));
        assert!(matches!(id.chars().nth(19), Some('8' | '9' | 'a' | 'b')));
    }

    #[test]
    fn trait_execute_command_dispatches() {
        let adapter = scripted_adapter();
        let parsed = adapter.parse_command("/nope").unwrap();
        let boxed: Box<dyn UniversalCommandAdapter> = Box::new(adapter);
        let result = boxed.execute_command(&parsed).expect("dyn dispatch");
        assert!(!result.success);
    }
}
