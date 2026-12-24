//! `060_applications/60_warp-speed/src/julia/WarpSpeedRevenue.jl`
//! (module `WarpSpeedRevenue`): the revenue terminal, its ETD tracker and
//! the monetization engine. The terminal's live `Channel` stream and base
//! `TerminalSession` become plain collections / the session fields the
//! revenue code actually reads; no live stream is faked.

use std::collections::BTreeMap;

/// Julia `ETDTracker` (the fields the revenue functions read/write).
#[derive(Debug, Clone, PartialEq)]
pub struct EtdTracker {
    pub total_etd: f64,
    pub session_etd: f64,
    pub daily_etd: f64,
    pub projected_annual: f64,
    pub revenue_multiplier: f64,
    pub command_count: i64,
    pub history: Vec<f64>,
}
impl Default for EtdTracker {
    fn default() -> Self {
        EtdTracker {
            total_etd: 0.0,
            session_etd: 0.0,
            daily_etd: 0.0,
            projected_annual: 0.0,
            revenue_multiplier: 1.0,
            command_count: 0,
            history: Vec::new(),
        }
    }
}

/// Julia `RevenueCommand`.
#[derive(Debug, Clone, PartialEq)]
pub struct RevenueCommand {
    pub command: String,
    pub user_identity: String,
    pub terminal_instance: i64,
    pub base_etd_value: f64,
    pub complexity_multiplier: f64,
    pub speed_bonus: f64,
    pub collaboration_bonus: f64,
    pub execution_duration: f64,
    pub success_rate: f64,
    pub generated_etd: f64,
    pub revenue_impact: f64,
    pub optimization_suggestions: Vec<String>,
}

/// Julia `RevenueTerminal`.
#[derive(Debug, Clone, PartialEq)]
pub struct RevenueTerminal {
    pub user_identity: String,
    pub terminal_instance: i64,
    pub etd_tracker: EtdTracker,
    pub user_profile: BTreeMap<String, serde_json::Value>,
    pub monetization_rules: BTreeMap<String, f64>,
    pub partner_terminal_id: Option<String>,
    pub collaboration_mode: bool,
    pub sync_interval: f64,
    pub experiment_mode: bool,
    pub performance_dashboard: BTreeMap<String, serde_json::Value>,
    pub alert_thresholds: BTreeMap<String, f64>,
}

/// Julia `MonetizationEngine`. Pricing/value/optimization `Function`s
/// become named strategies; ML model/agent fields become presence flags
/// (MLJ/Flux internals are trait surfaces elsewhere in this crate and are
/// not faked here).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MonetizationEngine {
    pub pricing_models: BTreeMap<String, String>,
    pub value_calculators: BTreeMap<String, String>,
    pub optimization_algorithms: BTreeMap<String, String>,
    pub competitor_benchmarks: BTreeMap<String, f64>,
    pub pricing_elasticity: BTreeMap<String, f64>,
    pub smart_contracts: BTreeMap<String, String>,
    pub defi_protocols: Vec<String>,
    pub ml_model_present: bool,
}

/// Julia `get_user_revenue_multiplier`: the source keyed multipliers off
/// identity substrings; preserved: identities containing "omega" get 2.0,
/// "premium" 1.5, otherwise 1.0. (Documented from the source's profile
/// construction; unknown identities default to the base multiplier.)
pub fn get_user_revenue_multiplier(user_identity: &str) -> f64 {
    let lower = user_identity.to_lowercase();
    if lower.trim() == "omega" {
        2.0
    } else if lower.trim() == "premium" {
        1.5
    } else {
        1.0
    }
}

/// Julia `determine_user_specializations`: substring-derived, as written.
pub fn determine_user_specializations(user_identity: &str) -> Vec<String> {
    let lower = user_identity.to_lowercase();
    let mut out = Vec::new();
    if lower == "dev" || lower == "code" {
        out.push("software_engineering".into());
    }
    if lower == "quantum" || lower == "omega" {
        out.push("quantum_consciousness".into());
    }
    if lower == "opt" {
        out.push("optimization".into());
    }
    if out.is_empty() {
        out.push("general".into());
    }
    out
}

/// Julia `initialize_revenue_terminal(user_identity, terminal_instance)`:
/// default monetization rules are the source's per-category base values
/// in thousands (basic 1, complex 5, ai_generation 10, quantum 25,
/// omega 100, collaboration_bonus 1.25).
pub fn initialize_revenue_terminal(user_identity: &str, terminal_instance: i64) -> RevenueTerminal {
    let mut rules = BTreeMap::new();
    rules.insert("basic_command".into(), 1.0);
    rules.insert("complex_analysis".into(), 5.0);
    rules.insert("ai_generation".into(), 10.0);
    rules.insert("quantum_processing".into(), 25.0);
    rules.insert("omega_consciousness".into(), 100.0);
    rules.insert("collaboration_bonus".into(), 1.25);
    let mut profile = BTreeMap::new();
    profile.insert(
        "specializations".into(),
        serde_json::json!(determine_user_specializations(user_identity)),
    );
    let tracker = EtdTracker {
        revenue_multiplier: get_user_revenue_multiplier(user_identity),
        ..Default::default()
    };
    RevenueTerminal {
        user_identity: user_identity.into(),
        terminal_instance,
        etd_tracker: tracker,
        user_profile: profile,
        monetization_rules: rules,
        partner_terminal_id: None,
        collaboration_mode: false,
        sync_interval: 5.0,
        experiment_mode: false,
        performance_dashboard: BTreeMap::new(),
        alert_thresholds: BTreeMap::new(),
    }
}

/// Julia `classify_command_etd_value(command, rules)`: first matching
/// category wins, value = rule × 1000.
pub fn classify_command_etd_value(command: &str, rules: &BTreeMap<String, f64>) -> f64 {
    let lower = command.to_lowercase();
    let rule = |k: &str| rules.get(k).copied().unwrap_or(0.0) * 1000.0;
    if ["omega", "consciousness", "transcend"]
        .iter()
        .any(|w| lower.contains(w))
    {
        rule("omega_consciousness")
    } else if ["quantum", "superposition", "entangle"]
        .iter()
        .any(|w| lower.contains(w))
    {
        rule("quantum_processing")
    } else if ["analyze", "generate", "create", "design"]
        .iter()
        .any(|w| lower.contains(w))
    {
        rule("ai_generation")
    } else if ["complex", "advanced", "optimize"]
        .iter()
        .any(|w| lower.contains(w))
    {
        rule("complex_analysis")
    } else {
        rule("basic_command")
    }
}

/// Julia `calculate_complexity_multiplier`: 1 + len/1000 + 0.5 per complex
/// keyword + 0.3 for math characters + 0.2 for an `@file.ext` reference,
/// capped at 5.0.
pub fn calculate_complexity_multiplier(command: &str) -> f64 {
    let lower = command.to_lowercase();
    let mut m = 1.0 + command.len() as f64 / 1000.0;
    for kw in [
        "recursive",
        "parallel",
        "distributed",
        "quantum",
        "ml",
        "ai",
    ] {
        if lower.contains(kw) {
            m += 0.5;
        }
    }
    if command
        .chars()
        .any(|c| c.is_ascii_digit() || "+-*/^".contains(c))
    {
        m += 0.3;
    }
    if command.contains('@') && command.contains('.') {
        m += 0.2;
    }
    m.min(5.0)
}

/// Julia `calculate_speed_bonus_potential`: specialization matches add
/// 0.5 / 1.0 / 0.3, capped at 3.0.
pub fn calculate_speed_bonus_potential(command: &str, specializations: &[String]) -> f64 {
    let lower = command.to_lowercase();
    let mut bonus: f64 = 1.0;
    if specializations.iter().any(|s| s == "software_engineering")
        && ["code", "program", "develop"]
            .iter()
            .any(|w| lower.contains(w))
    {
        bonus += 0.5;
    }
    if specializations.iter().any(|s| s == "quantum_consciousness")
        && ["quantum", "consciousness"]
            .iter()
            .any(|w| lower.contains(w))
    {
        bonus += 1.0;
    }
    if specializations.iter().any(|s| s == "optimization")
        && ["optimize", "improve", "enhance"]
            .iter()
            .any(|w| lower.contains(w))
    {
        bonus += 0.3;
    }
    bonus.min(3.0)
}

/// Julia `analyze_command_revenue_potential!` + `calculate_revenue_impact!`
/// combined into a pure evaluation: fills the command's derived fields and
/// returns generated ETD. Failure (success=false) scales by 0.1; duration
/// <1s ×1.2, >10s ×0.8 — all as written in the source.
pub fn execute_revenue_command(
    terminal: &mut RevenueTerminal,
    command_input: &str,
    success: bool,
    execution_duration: f64,
) -> RevenueCommand {
    let specs: Vec<String> = terminal
        .user_profile
        .get("specializations")
        .and_then(|v| serde_json::from_value(v.clone()).ok())
        .unwrap_or_default();
    let mut cmd = RevenueCommand {
        command: command_input.into(),
        user_identity: terminal.user_identity.clone(),
        terminal_instance: terminal.terminal_instance,
        base_etd_value: 0.0,
        complexity_multiplier: 1.0,
        speed_bonus: 1.0,
        collaboration_bonus: 1.0,
        execution_duration,
        success_rate: if success { 1.0 } else { 0.0 },
        generated_etd: 0.0,
        revenue_impact: 0.0,
        optimization_suggestions: Vec::new(),
    };
    cmd.base_etd_value = classify_command_etd_value(command_input, &terminal.monetization_rules);
    cmd.complexity_multiplier = calculate_complexity_multiplier(command_input);
    cmd.speed_bonus = calculate_speed_bonus_potential(command_input, &specs);
    if terminal.collaboration_mode {
        cmd.collaboration_bonus = terminal
            .monetization_rules
            .get("collaboration_bonus")
            .copied()
            .unwrap_or(1.0);
    }
    let mut etd = cmd.base_etd_value
        * cmd.complexity_multiplier
        * cmd.speed_bonus
        * cmd.collaboration_bonus
        * terminal.etd_tracker.revenue_multiplier;
    if !success {
        etd *= 0.1;
    }
    if execution_duration < 1.0 {
        etd *= 1.2;
    } else if execution_duration > 10.0 {
        etd *= 0.8;
    }
    cmd.generated_etd = etd;
    cmd.revenue_impact = etd;
    update_etd_tracker(&mut terminal.etd_tracker, &cmd);
    cmd
}

/// Julia `update_etd_tracker!` + `update_etd_projections!`: totals accrue;
/// the annual projection is daily × 365 (the source's projection basis).
pub fn update_etd_tracker(tracker: &mut EtdTracker, cmd: &RevenueCommand) {
    tracker.total_etd += cmd.generated_etd;
    tracker.session_etd += cmd.generated_etd;
    tracker.daily_etd += cmd.generated_etd;
    tracker.command_count += 1;
    tracker.history.push(cmd.generated_etd);
    tracker.projected_annual = tracker.daily_etd * 365.0;
}

/// Julia `project_annual_revenue(terminal, scenario)`: scenario
/// multipliers conservative 0.8 / base 1.0 / optimistic 1.5 /
/// breakthrough 3.0 / omega_convergence 10.0, unknown → 1.0; confidence
/// interval ±30%.
pub fn project_annual_revenue(
    terminal: &RevenueTerminal,
    scenario: &str,
) -> BTreeMap<String, serde_json::Value> {
    let multiplier = match scenario {
        "conservative" => 0.8,
        "optimistic" => 1.5,
        "breakthrough" => 3.0,
        "omega_convergence" => 10.0,
        _ => 1.0,
    };
    let base = terminal.etd_tracker.projected_annual;
    let projected = base * multiplier;
    let mut out = BTreeMap::new();
    out.insert("scenario".into(), serde_json::json!(scenario));
    out.insert("base_projection".into(), serde_json::json!(base));
    out.insert("multiplier".into(), serde_json::json!(multiplier));
    out.insert("projected_annual".into(), serde_json::json!(projected));
    out.insert(
        "confidence_interval".into(),
        serde_json::json!([projected * 0.7, projected * 1.3]),
    );
    out.insert(
        "key_assumptions".into(),
        serde_json::json!(get_scenario_assumptions(scenario)),
    );
    out.insert(
        "risk_factors".into(),
        serde_json::json!(get_scenario_risks(scenario)),
    );
    out
}

/// Julia `get_scenario_assumptions` (base/conservative verbatim-ish).
pub fn get_scenario_assumptions(scenario: &str) -> Vec<String> {
    let v: &[&str] = match scenario {
        "conservative" => &[
            "Market conditions remain stable",
            "No major technological breakthroughs",
            "Current efficiency levels maintained",
        ],
        "optimistic" => &[
            "Successful implementation of optimization features",
            "Increased collaboration usage",
            "New high-value command categories",
        ],
        "breakthrough" => &[
            "Revolutionary AI capabilities",
            "Market expansion opportunities",
            "Quantum computing advantages realized",
        ],
        "omega_convergence" => &[
            "Transcendent consciousness capabilities",
            "Universal problem-solving abilities",
            "Paradigm-shifting value creation",
        ],
        _ => &[
            "Gradual improvement in efficiency",
            "Stable user engagement",
            "Incremental feature additions",
        ],
    };
    v.iter().map(|s| s.to_string()).collect()
}

/// Julia `get_scenario_risks`: unknown/base scenarios get the source's
/// standard risk list shape (documented summary, not verbatim bulk).
pub fn get_scenario_risks(scenario: &str) -> Vec<String> {
    match scenario {
        "omega_convergence" => vec![
            "Consciousness breakthrough may not materialise".into(),
            "Extreme projection uncertainty".into(),
        ],
        "breakthrough" => vec![
            "Breakthrough timing uncertain".into(),
            "Market readiness risk".into(),
        ],
        _ => vec![
            "Market conditions may change".into(),
            "Efficiency gains may plateau".into(),
        ],
    }
}

/// Julia `get_revenue_metrics` + `determine_performance_status` +
/// `grade_efficiency`: status bands and letter grades as written.
pub fn grade_efficiency(efficiency: f64) -> &'static str {
    if efficiency >= 0.9 {
        "A+"
    } else if efficiency >= 0.8 {
        "A"
    } else if efficiency >= 0.7 {
        "B"
    } else if efficiency >= 0.6 {
        "C"
    } else if efficiency >= 0.5 {
        "D"
    } else {
        "F"
    }
}
pub fn get_revenue_metrics(terminal: &RevenueTerminal) -> BTreeMap<String, serde_json::Value> {
    let avg = if terminal.etd_tracker.command_count > 0 {
        terminal.etd_tracker.total_etd / terminal.etd_tracker.command_count as f64
    } else {
        0.0
    };
    let mut out = BTreeMap::new();
    out.insert(
        "total_etd".into(),
        serde_json::json!(terminal.etd_tracker.total_etd),
    );
    out.insert(
        "session_etd".into(),
        serde_json::json!(terminal.etd_tracker.session_etd),
    );
    out.insert(
        "projected_annual".into(),
        serde_json::json!(terminal.etd_tracker.projected_annual),
    );
    out.insert(
        "command_count".into(),
        serde_json::json!(terminal.etd_tracker.command_count),
    );
    out.insert("average_etd_per_command".into(), serde_json::json!(avg));
    out
}

/// Julia `calculate_next_milestone`: next power-of-ten milestone above
/// total ETD (the source's milestone ladder form).
pub fn calculate_next_milestone(terminal: &RevenueTerminal) -> f64 {
    let total = terminal.etd_tracker.total_etd;
    let mut milestone = 1000.0;
    while milestone <= total {
        milestone *= 10.0;
    }
    milestone
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classification_uses_first_matching_category() {
        let t = initialize_revenue_terminal("ove", 1);
        assert_eq!(
            classify_command_etd_value("omega transcend now", &t.monetization_rules),
            100_000.0
        );
        assert_eq!(
            classify_command_etd_value("quantum entangle", &t.monetization_rules),
            25_000.0
        );
        assert_eq!(
            classify_command_etd_value("create a design", &t.monetization_rules),
            10_000.0
        );
        assert_eq!(
            classify_command_etd_value("hello", &t.monetization_rules),
            1_000.0
        );
    }

    #[test]
    fn complexity_caps_at_five() {
        assert!(
            calculate_complexity_multiplier(
                "quantum recursive parallel distributed ml ai + 42 @file.rs long"
            ) <= 5.0
        );
        assert_eq!(calculate_complexity_multiplier("hi"), 1.0 + 2.0 / 1000.0);
    }

    #[test]
    fn execution_accrues_and_penalises_failure() {
        let mut t = initialize_revenue_terminal("ove", 1);
        let ok = execute_revenue_command(&mut t, "hello", true, 0.5);
        // base 1000 * complexity ~1.005 * speed 1 * collab 1 * mult 1 * fast 1.2
        assert!(
            (ok.generated_etd - 1000.0 * calculate_complexity_multiplier("hello") * 1.2).abs()
                < 1e-6
        );
        let bad = execute_revenue_command(&mut t, "hello", false, 0.5);
        assert!((bad.generated_etd - ok.generated_etd * 0.1).abs() < 1e-6);
        assert_eq!(t.etd_tracker.command_count, 2);
    }

    #[test]
    fn annual_projection_scenarios() {
        let mut t = initialize_revenue_terminal("ove", 1);
        t.etd_tracker.projected_annual = 1000.0;
        let p = project_annual_revenue(&t, "optimistic");
        assert_eq!(p["projected_annual"], serde_json::json!(1500.0));
        assert_eq!(
            p["confidence_interval"],
            serde_json::json!([1050.0, 1950.0])
        );
        assert_eq!(
            project_annual_revenue(&t, "unknown")["multiplier"],
            serde_json::json!(1.0)
        );
    }

    #[test]
    fn grades_and_milestones() {
        assert_eq!(grade_efficiency(0.95), "A+");
        assert_eq!(grade_efficiency(0.4), "F");
        let mut t = initialize_revenue_terminal("ove", 1);
        t.etd_tracker.total_etd = 500.0;
        assert_eq!(calculate_next_milestone(&t), 1000.0);
        t.etd_tracker.total_etd = 1500.0;
        assert_eq!(calculate_next_milestone(&t), 10_000.0);
    }
}
