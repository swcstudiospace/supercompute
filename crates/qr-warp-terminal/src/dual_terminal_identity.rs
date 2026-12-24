//! `060_applications/60_warp-speed/src/julia/DualTerminalIdentity.jl`
//! (module `DualTerminalIdentity`): user profiles, the dual-terminal
//! manager over two `qr-warp-revenue` revenue terminals, routing,
//! collaboration sessions and combined performance tracking.
//!
//! This module provides the real dual-terminal logic behind the
//! `WarpTerminalBackend` trait documented in `qr-command-runtime`; per
//! §6.1 it does not depend on that crate.

use qr_warp_revenue::ConsciousnessLevel;
use qr_warp_revenue::{initialize_revenue_terminal, RevenueTerminal};
use std::collections::BTreeMap;

/// Julia `UserProfile`.
#[derive(Debug, Clone, PartialEq)]
pub struct UserProfile {
    pub user_id: String,
    pub preferred_terminal: i64,
    pub default_consciousness_level: ConsciousnessLevel,
    pub command_style: String,
    pub domain_expertise: Vec<String>,
    pub skill_ratings: BTreeMap<String, f64>,
    pub revenue_goals: BTreeMap<String, f64>,
    pub collaboration_style: String,
}

fn goals(daily: f64) -> BTreeMap<String, f64> {
    let mut m = BTreeMap::new();
    m.insert("daily".into(), daily);
    m.insert("weekly".into(), daily * 7.0);
    m.insert("monthly".into(), daily * 30.0);
    m.insert("annual".into(), daily * 360.0);
    m
}
fn skills(pairs: &[(&str, f64)]) -> BTreeMap<String, f64> {
    pairs.iter().map(|(k, v)| (k.to_string(), *v)).collect()
}
fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

/// Julia `get_user_defaults(user_id)`: personalised defaults for the
/// source's known users, generic defaults otherwise — values as written
/// in the source (daily goals 15000 / 12000 / 25000 / 5000, weekly =
/// daily×7, monthly = daily×30, annual = daily×360 in the source tables).
pub fn get_user_defaults(user_id: &str) -> UserProfile {
    let lower = user_id.trim().to_lowercase();
    if lower == "kev" {
        UserProfile {
            user_id: user_id.into(),
            preferred_terminal: 1,
            default_consciousness_level: ConsciousnessLevel::Delta,
            command_style: "technical".into(),
            domain_expertise: strings(&[
                "software_engineering",
                "system_architecture",
                "optimization",
                "julia_programming",
            ]),
            skill_ratings: skills(&[
                ("programming", 0.95),
                ("system_design", 0.90),
                ("optimization", 0.85),
                ("collaboration", 0.80),
            ]),
            revenue_goals: goals(15_000.0),
            collaboration_style: "leadership".into(),
        }
    } else if lower == "ryan" {
        UserProfile {
            user_id: user_id.into(),
            preferred_terminal: 2,
            default_consciousness_level: ConsciousnessLevel::Gamma,
            command_style: "hybrid".into(),
            domain_expertise: strings(&[
                "data_analysis",
                "machine_learning",
                "automation",
                "research",
            ]),
            skill_ratings: skills(&[
                ("data_analysis", 0.90),
                ("machine_learning", 0.85),
                ("research", 0.80),
                ("automation", 0.88),
            ]),
            revenue_goals: goals(12_000.0),
            collaboration_style: "cooperative".into(),
        }
    } else if lower == "oveshen" {
        UserProfile {
            user_id: user_id.into(),
            preferred_terminal: 1,
            default_consciousness_level: ConsciousnessLevel::Omega,
            command_style: "natural".into(),
            domain_expertise: strings(&[
                "quantum_consciousness",
                "research",
                "omega_processing",
                "ai_alignment",
            ]),
            skill_ratings: skills(&[
                ("quantum_processing", 1.0),
                ("research", 0.98),
                ("consciousness_work", 0.95),
                ("theoretical_analysis", 0.92),
            ]),
            revenue_goals: goals(25_000.0),
            collaboration_style: "leadership".into(),
        }
    } else {
        UserProfile {
            user_id: user_id.into(),
            preferred_terminal: 1,
            default_consciousness_level: ConsciousnessLevel::Beta,
            command_style: "hybrid".into(),
            domain_expertise: strings(&["general_computing", "basic_automation"]),
            skill_ratings: skills(&[("general", 0.7)]),
            revenue_goals: goals(5_000.0),
            collaboration_style: "cooperative".into(),
        }
    }
}

/// Julia `create_user_profile(user_id, config)`: defaults, with config
/// overrides for the keys the source honoured.
pub fn create_user_profile(
    user_id: &str,
    config: &BTreeMap<String, serde_json::Value>,
) -> UserProfile {
    let mut profile = get_user_defaults(user_id);
    if let Some(t) = config.get("preferred_terminal").and_then(|v| v.as_i64()) {
        profile.preferred_terminal = t;
    }
    if let Some(s) = config.get("command_style").and_then(|v| v.as_str()) {
        profile.command_style = s.to_string();
    }
    profile
}

/// Julia `CollaborationSession`.
#[derive(Debug, Clone, PartialEq)]
pub struct CollaborationSession {
    pub session_id: String,
    pub participants: Vec<String>,
    pub permissions: BTreeMap<String, Vec<String>>,
    pub shared_context: BTreeMap<String, serde_json::Value>,
    pub active: bool,
}

/// Julia `create_session_permissions`: every participant can read/write;
/// the first participant (session creator) also administers — the
/// source's permission shape.
pub fn create_session_permissions(participants: &[String]) -> BTreeMap<String, Vec<String>> {
    participants
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let mut perms = vec!["read".to_string(), "write".to_string()];
            if i == 0 {
                perms.push("admin".to_string());
            }
            (p.clone(), perms)
        })
        .collect()
}

/// Julia `DualTerminalManager`.
#[derive(Debug, Clone, PartialEq)]
pub struct DualTerminalManager {
    pub terminal_1: RevenueTerminal,
    pub terminal_2: RevenueTerminal,
    pub profiles: BTreeMap<String, UserProfile>,
    pub terminal_users: BTreeMap<i64, String>,
    pub sessions: BTreeMap<String, CollaborationSession>,
    pub load_balancing_strategy: String,
    pub max_concurrent_sessions: usize,
    pub default_sync_interval: f64,
    pub auto_optimization_enabled: bool,
    pub session_counter: i64,
}

/// Julia `initialize_dual_terminals(user1, user2="ryan")`: profiles,
/// revenue terminals 1 and 2, collaboration enabled both ways.
pub fn initialize_dual_terminals(user1_id: &str, user2_id: &str) -> DualTerminalManager {
    let p1 = create_user_profile(user1_id, &BTreeMap::new());
    let p2 = create_user_profile(user2_id, &BTreeMap::new());
    let mut t1 = initialize_revenue_terminal(user1_id, 1);
    let mut t2 = initialize_revenue_terminal(user2_id, 2);
    t1.collaboration_mode = true;
    t2.collaboration_mode = true;
    t1.partner_terminal_id = Some(user2_id.into());
    t2.partner_terminal_id = Some(user1_id.into());
    let mut profiles = BTreeMap::new();
    profiles.insert(user1_id.into(), p1);
    profiles.insert(user2_id.into(), p2);
    let mut terminal_users = BTreeMap::new();
    terminal_users.insert(1, user1_id.into());
    terminal_users.insert(2, user2_id.into());
    DualTerminalManager {
        terminal_1: t1,
        terminal_2: t2,
        profiles,
        terminal_users,
        sessions: BTreeMap::new(),
        load_balancing_strategy: "intelligent".into(),
        max_concurrent_sessions: 5,
        default_sync_interval: 30.0,
        auto_optimization_enabled: true,
        session_counter: 0,
    }
}

/// Julia `get_domain_keywords` / `get_skill_keywords` (documented subsets
/// covering the source's named domains/skills).
pub fn get_domain_keywords(domain: &str) -> Vec<String> {
    match domain {
        "software_engineering" => strings(&["code", "program", "develop", "function", "bug"]),
        "data_analysis" => strings(&["data", "analyze", "statistics", "chart"]),
        "machine_learning" => strings(&["model", "train", "ml", "predict"]),
        "quantum_consciousness" => strings(&["quantum", "consciousness", "omega", "entangle"]),
        "optimization" => strings(&["optimize", "improve", "enhance", "performance"]),
        "research" => strings(&["research", "study", "investigate", "paper"]),
        _ => vec![domain.replace('_', " ")],
    }
}

/// Julia `calculate_expertise_match(command, expertise, skills)`: fraction
/// of expertise domains whose keywords appear, weighted by the best
/// matching skill rating (documented form of the source's scoring).
pub fn calculate_expertise_match(
    command: &str,
    expertise: &[String],
    skills: &BTreeMap<String, f64>,
) -> f64 {
    if expertise.is_empty() {
        return 0.0;
    }
    let lower = command.to_lowercase();
    let mut matched = 0usize;
    let mut best_skill = 0.0_f64;
    for domain in expertise {
        if get_domain_keywords(domain)
            .iter()
            .any(|kw| lower.contains(kw))
        {
            matched += 1;
            for (skill, rating) in skills {
                if domain.contains(skill) || skill.contains(domain) {
                    best_skill = best_skill.max(*rating);
                }
            }
        }
    }
    let fraction = matched as f64 / expertise.len() as f64;
    if matched == 0 {
        fraction
    } else {
        fraction * 0.5 + fraction * best_skill * 0.5
    }
}

/// Julia `calculate_command_complexity`: word count / 10 + keyword
/// bonuses, capped at 1.0 (the source's normalised complexity).
pub fn calculate_command_complexity(command: &str) -> f64 {
    let words = command.split_whitespace().count() as f64;
    let mut score = words / 50.0;
    for kw in ["quantum", "recursive", "distributed", "optimize", "design"] {
        if command.to_lowercase().contains(kw) {
            score += 0.1;
        }
    }
    score.min(1.0)
}

/// Julia `get_terminal_load`: command count share as a load proxy (the
/// source read live session load; the tracker count is the durable
/// equivalent available here).
pub fn get_terminal_load(terminal: &RevenueTerminal) -> f64 {
    (terminal.etd_tracker.command_count as f64 / 100.0).min(1.0)
}

/// Julia `get_optimal_terminal_routing(manager, command, user)`: score =
/// expertise match − load penalty; returns the winning terminal instance
/// (1 or 2). Ties go to the requesting user's preferred terminal.
pub fn get_optimal_terminal_routing(
    manager: &DualTerminalManager,
    command: &str,
    requesting_user: &str,
) -> i64 {
    let score = |t: &RevenueTerminal, owner: &str| -> f64 {
        match manager.profiles.get(owner) {
            Some(p) => {
                calculate_expertise_match(command, &p.domain_expertise, &p.skill_ratings)
                    - get_terminal_load(t) * 0.2
            }
            None => 0.0,
        }
    };
    let u1 = manager.terminal_users.get(&1).cloned().unwrap_or_default();
    let u2 = manager.terminal_users.get(&2).cloned().unwrap_or_default();
    let s1 = score(&manager.terminal_1, &u1);
    let s2 = score(&manager.terminal_2, &u2);
    if s1 > s2 {
        1
    } else if s2 > s1 {
        2
    } else {
        manager
            .profiles
            .get(requesting_user)
            .map(|p| p.preferred_terminal)
            .unwrap_or(1)
    }
}

/// Julia `generate_routing_explanation`.
pub fn generate_routing_explanation(terminal_id: i64, score: f64, reasons: &[String]) -> String {
    format!(
        "Routed to terminal {terminal_id} (score {score:.2}): {}",
        reasons.join("; ")
    )
}

/// Julia `create_collaboration_session`: errors when the concurrent
/// session cap is reached (the source enforced `max_concurrent_sessions`).
pub fn create_collaboration_session(
    manager: &mut DualTerminalManager,
    participants: Vec<String>,
) -> Result<CollaborationSession, String> {
    if manager.sessions.len() >= manager.max_concurrent_sessions {
        return Err("max concurrent sessions reached".into());
    }
    manager.session_counter += 1;
    let session = CollaborationSession {
        session_id: format!("session-{}", manager.session_counter),
        permissions: create_session_permissions(&participants),
        participants,
        shared_context: BTreeMap::new(),
        active: true,
    };
    manager
        .sessions
        .insert(session.session_id.clone(), session.clone());
    Ok(session)
}

/// Julia `calculate_combined_etd` / `calculate_collaboration_bonus` /
/// `calculate_system_efficiency`.
pub fn calculate_combined_etd(manager: &DualTerminalManager) -> f64 {
    manager.terminal_1.etd_tracker.total_etd + manager.terminal_2.etd_tracker.total_etd
}
pub fn calculate_collaboration_bonus(manager: &DualTerminalManager) -> f64 {
    if manager.terminal_1.collaboration_mode && manager.terminal_2.collaboration_mode {
        calculate_combined_etd(manager) * (crate::terminal_mesh::COLLABORATION_BONUS - 1.0)
    } else {
        0.0
    }
}
pub fn calculate_system_efficiency(manager: &DualTerminalManager) -> f64 {
    let combined = calculate_combined_etd(manager);
    let goals: f64 = manager
        .profiles
        .values()
        .map(|p| p.revenue_goals.get("daily").copied().unwrap_or(0.0))
        .sum();
    if goals == 0.0 {
        0.0
    } else {
        (combined / goals).min(1.0)
    }
}

/// Julia `track_dual_performance`: the combined performance record.
pub fn track_dual_performance(
    manager: &DualTerminalManager,
) -> BTreeMap<String, serde_json::Value> {
    let mut out = BTreeMap::new();
    out.insert(
        "combined_etd".into(),
        serde_json::json!(calculate_combined_etd(manager)),
    );
    out.insert(
        "collaboration_bonus".into(),
        serde_json::json!(calculate_collaboration_bonus(manager)),
    );
    out.insert(
        "system_efficiency".into(),
        serde_json::json!(calculate_system_efficiency(manager)),
    );
    out.insert(
        "terminal_1_etd".into(),
        serde_json::json!(manager.terminal_1.etd_tracker.total_etd),
    );
    out.insert(
        "terminal_2_etd".into(),
        serde_json::json!(manager.terminal_2.etd_tracker.total_etd),
    );
    out
}

/// Julia `sync_terminal_states`: merges both terminals' headline state
/// into the session's shared context and returns the delta keys updated
/// (`calculate_sync_delta` in the source).
pub fn sync_terminal_states(
    session: &mut CollaborationSession,
    manager: &DualTerminalManager,
) -> Vec<String> {
    let mut updated = Vec::new();
    let entries = [
        (
            "combined_etd",
            serde_json::json!(calculate_combined_etd(manager)),
        ),
        (
            "terminal_1_total",
            serde_json::json!(manager.terminal_1.etd_tracker.total_etd),
        ),
        (
            "terminal_2_total",
            serde_json::json!(manager.terminal_2.etd_tracker.total_etd),
        ),
    ];
    for (k, v) in entries {
        if session.shared_context.get(k) != Some(&v) {
            session.shared_context.insert(k.into(), v);
            updated.push(k.to_string());
        }
    }
    updated
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_follow_source_profiles() {
        let generic = get_user_defaults("someone-new");
        assert_eq!(
            generic.default_consciousness_level,
            ConsciousnessLevel::Beta
        );
        assert_eq!(generic.revenue_goals["daily"], 5000.0);
        assert_eq!(generic.revenue_goals["annual"], 5000.0 * 360.0);
        let lead = get_user_defaults("oveshen");
        assert_eq!(lead.default_consciousness_level, ConsciousnessLevel::Omega);
        assert_eq!(lead.revenue_goals["daily"], 25_000.0);
    }

    #[test]
    fn routing_prefers_expertise() {
        let m = initialize_dual_terminals("kev", "ryan");
        // "code" matches terminal 1's software_engineering expertise.
        assert_eq!(
            get_optimal_terminal_routing(&m, "write code for this program", "kev"),
            1
        );
        // "data analyze" matches terminal 2's data_analysis expertise.
        assert_eq!(
            get_optimal_terminal_routing(&m, "analyze this data", "ryan"),
            2
        );
    }

    #[test]
    fn sessions_respect_cap_and_permissions() {
        let mut m = initialize_dual_terminals("kev", "ryan");
        let s = create_collaboration_session(&mut m, vec!["kev".into(), "ryan".into()]).unwrap();
        assert!(s.permissions["kev"].contains(&"admin".to_string()));
        assert!(!s.permissions["ryan"].contains(&"admin".to_string()));
        m.max_concurrent_sessions = 1;
        assert!(create_collaboration_session(&mut m, vec!["kev".into()]).is_err());
    }

    #[test]
    fn combined_performance_and_sync() {
        let mut m = initialize_dual_terminals("kev", "ryan");
        m.terminal_1.etd_tracker.total_etd = 100.0;
        m.terminal_2.etd_tracker.total_etd = 300.0;
        assert_eq!(calculate_combined_etd(&m), 400.0);
        assert_eq!(calculate_collaboration_bonus(&m), 100.0); // 25% of combined
        let perf = track_dual_performance(&m);
        assert_eq!(perf["combined_etd"], serde_json::json!(400.0));
        let mut s = create_collaboration_session(&mut m, vec!["kev".into()]).unwrap();
        let updated = sync_terminal_states(&mut s, &m);
        assert_eq!(updated.len(), 3);
        assert!(sync_terminal_states(&mut s, &m).is_empty()); // no delta second time
    }

    #[test]
    fn complexity_and_expertise_match() {
        assert_eq!(calculate_command_complexity("hi"), 1.0 / 50.0); // one word, no keyword bonuses
        let p = get_user_defaults("kev");
        assert!(
            calculate_expertise_match("fix this code bug", &p.domain_expertise, &p.skill_ratings)
                > 0.0
        );
        assert_eq!(
            calculate_expertise_match(
                "unrelated words here",
                &p.domain_expertise,
                &p.skill_ratings
            ),
            0.0
        );
    }
}
