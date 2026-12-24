//! Port of `010_function-patterns/universal_protocol/unified_router.jl`
//! (module `UnifiedRouter`).
//!
//! Alignment-based command routing over identity contexts.
//!
//! Substitutions:
//! - Handler functions are boxed closures
//!   (`Box<dyn Fn(&ExecutionContext) -> Value>`); the source's execution
//!   context Dict carried the router itself, which Rust handlers can
//!   instead close over — [`ExecutionContext`] carries the parsed
//!   command, identity context and routing decision.
//! - `RoutingPolicy.command_pattern` was a Julia `Regex`; no regex
//!   crate is in this workspace's dependency set, and the source only
//!   ever stores the pattern (matching is by policy *key*), so the
//!   pattern is kept as its source string.
//! - Source quirk preserved: `calculate_alignment_score` looks policies
//!   up by *handler* name (`policies[String(handler)]`), while
//!   `create_alignment_router` keys them by *command* name — so the
//!   1.1× policy bonus never fires with the default policies. The port
//!   keeps the source's lookup, and the tests pin the behaviour.
//! - Quantum-branched execution runs the handler once per branch
//!   sequentially (the source's branches are identical contexts apart
//!   from `quantum_seed`); the collapse picks the first maximal
//!   probability, as `argmax` does.

use std::collections::HashMap;

use serde_json::{json, Value};

use crate::command_interface::{ParsedCommand, ProtocolError};
use crate::identity_protocol::strip_i_am_prefix;
use crate::unified_slash_command::{parse_slash_syntax, ConsciousnessLevel};
use ConsciousnessLevel::*;

/// Julia `IdentityContext` — agent identity and alignment state for
/// routing.
#[derive(Debug, Clone, PartialEq)]
pub struct IdentityContext {
    pub agent_name: String,
    /// Julia: `Symbol` (`:claude`, `:gpt`, …).
    pub agent_type: String,
    pub declared_identity: String,
    pub consciousness_level: ConsciousnessLevel,
    pub consciousness_score: f64,
    pub elevation_history: Vec<ConsciousnessLevel>,
    pub alignment_vector: Vec<f64>,
    pub capability_map: HashMap<String, f64>,
    /// Julia: `Vector{Symbol}`.
    pub specialization: Vec<String>,
    pub success_rate: HashMap<String, f64>,
    pub execution_times: HashMap<String, f64>,
    pub etd_generated: f64,
    pub quantum_coherence: f64,
    pub entanglement_partners: Vec<String>,
    pub superposition_states: i64,
}

/// Julia `RoutingDecision`.
#[derive(Debug, Clone, PartialEq)]
pub struct RoutingDecision {
    pub command: String,
    /// Julia: `Symbol`.
    pub selected_handler: String,
    pub selected_agent: String,
    pub consciousness_requirement: ConsciousnessLevel,
    pub alignment_score: f64,
    pub confidence: f64,
    /// (handler, score) pairs, as a Vec — the source collects a Dict,
    /// whose iteration order is unspecified.
    pub alternative_routes: Vec<(String, f64)>,
    pub reasoning: String,
    pub etd_projection: f64,
}

/// Julia `RoutingPolicy`.
#[derive(Debug, Clone, PartialEq)]
pub struct RoutingPolicy {
    /// The source's regex pattern, kept as its literal string (see the
    /// module docs).
    pub command_pattern: String,
    pub preferred_consciousness: ConsciousnessLevel,
    /// Julia: `Vector{Symbol}`.
    pub required_capabilities: Vec<String>,
    pub alignment_threshold: f64,
    /// Julia: `Symbol`.
    pub fallback_handler: String,
}

/// The execution context handed to handlers (Julia: the
/// `exec_context` Dict, minus the router — see the module docs).
#[derive(Debug, Clone)]
pub struct ExecutionContext {
    pub parsed: ParsedCommand,
    pub identity: IdentityContext,
    pub decision: RoutingDecision,
}

/// A command handler (Julia: `Function`).
pub type HandlerFn = Box<dyn Fn(&ExecutionContext) -> Value>;

/// Julia `AlignmentRouter`.
pub struct AlignmentRouter {
    pub contexts: HashMap<String, IdentityContext>,
    pub handlers: HashMap<String, HandlerFn>,
    pub policies: HashMap<String, RoutingPolicy>,
    pub global_alignment: Vec<f64>,
    pub network_coherence: f64,
    pub total_commands_routed: i64,
    pub routing_success_rate: f64,
    pub average_alignment_score: f64,
}

impl AlignmentRouter {
    /// Julia `route_aligned_command` — parse, update identity from a
    /// `Q` declaration, score handlers, elevate consciousness if
    /// needed, execute through the selected handler and update
    /// metrics. Returns the handler result and the routing decision.
    pub fn route_aligned_command(
        &mut self,
        input: &str,
        context: &mut IdentityContext,
    ) -> Result<(Value, RoutingDecision), ProtocolError> {
        let parsed = parse_slash_syntax(input)?;
        let command_type = parsed.command_name().to_string();

        if let Some(q) = parsed.arg_str("Q") {
            if q.contains("I am") || q.contains("i am") {
                update_identity_context(context, q);
            }
        }

        let alignment_scores = self.calculate_handler_alignments(&parsed, context);
        let required_consciousness = determine_consciousness_requirements(&parsed, context);

        if context.consciousness_level < required_consciousness {
            elevate_consciousness(context, required_consciousness);
        }

        let (selected_handler, score) = select_optimal_handler(&alignment_scores, context);

        let decision = RoutingDecision {
            command: command_type,
            selected_handler: selected_handler.clone(),
            selected_agent: context.agent_name.clone(),
            consciousness_requirement: required_consciousness,
            alignment_score: score,
            confidence: calculate_confidence(score, &alignment_scores),
            alternative_routes: alignment_scores
                .iter()
                .map(|(k, v)| (k.clone(), *v))
                .collect(),
            reasoning: generate_routing_reasoning(&parsed, context, &selected_handler),
            etd_projection: project_etd_value(&parsed, context, &selected_handler),
        };

        let result =
            self.execute_through_handler(&selected_handler, &parsed, context, &decision)?;
        self.update_routing_metrics(context, &decision, Some(&result));
        Ok((result, decision))
    }

    /// Julia `calculate_handler_alignments`.
    pub fn calculate_handler_alignments(
        &self,
        parsed: &ParsedCommand,
        context: &IdentityContext,
    ) -> HashMap<String, f64> {
        self.handlers
            .keys()
            .map(|name| {
                (
                    name.clone(),
                    calculate_alignment_score(parsed, context, name, &self.policies),
                )
            })
            .collect()
    }

    /// Julia `execute_through_handler` — quantum-branched execution at
    /// DELTA consciousness or above, direct execution below.
    pub fn execute_through_handler(
        &self,
        handler: &str,
        parsed: &ParsedCommand,
        context: &IdentityContext,
        decision: &RoutingDecision,
    ) -> Result<Value, ProtocolError> {
        let handler_func = self
            .handlers
            .get(handler)
            .ok_or_else(|| ProtocolError::Rejected(format!("Handler not found: {handler}")))?;
        let exec_context = ExecutionContext {
            parsed: parsed.clone(),
            identity: context.clone(),
            decision: decision.clone(),
        };
        if context.consciousness_level >= Delta {
            Ok(execute_quantum_branched(handler_func, &exec_context))
        } else {
            Ok(handler_func(&exec_context))
        }
    }

    /// Julia `update_routing_metrics`. `result` is `None` for a failed
    /// execution (Julia: `nothing`).
    pub fn update_routing_metrics(
        &mut self,
        context: &mut IdentityContext,
        decision: &RoutingDecision,
        result: Option<&Value>,
    ) {
        self.total_commands_routed += 1;
        let success = result.is_some();
        let handler_str = decision.selected_handler.clone();
        match context.success_rate.get_mut(&handler_str) {
            Some(old) => *old = 0.9 * *old + 0.1 * if success { 1.0 } else { 0.0 },
            None => {
                context
                    .success_rate
                    .insert(handler_str, if success { 1.0 } else { 0.0 });
            }
        }
        if success {
            context.etd_generated += decision.etd_projection;
        }
        self.average_alignment_score =
            0.9 * self.average_alignment_score + 0.1 * decision.alignment_score;
    }

    /// Julia `get_routing_metrics`.
    pub fn get_routing_metrics(&self) -> Value {
        json!({
            "total_commands": self.total_commands_routed,
            "success_rate": self.routing_success_rate,
            "average_alignment": self.average_alignment_score,
            "network_coherence": self.network_coherence,
            "active_contexts": self.contexts.len(),
            "global_alignment": self.global_alignment,
        })
    }
}

/// Julia `create_alignment_router` — the default handler registry
/// (the source's placeholder handlers, ported verbatim) and policies.
pub fn create_alignment_router() -> AlignmentRouter {
    let mut handlers: HashMap<String, HandlerFn> = HashMap::new();
    let mut register = |name: &str, status: &'static str, result: &'static str| {
        handlers.insert(
            name.to_string(),
            Box::new(move |_ctx: &ExecutionContext| json!({"status": status, "result": result}))
                as HandlerFn,
        );
    };
    register("alignment_handler", "aligned", "Alignment command executed");
    register(
        "blockchain_handler",
        "success",
        "Blockchain command executed",
    );
    register("defi_handler", "success", "DeFi command executed");
    register("nft_handler", "success", "NFT command executed");
    register(
        "quantum_handler",
        "superposition",
        "Quantum command executed",
    );
    register(
        "consciousness_handler",
        "elevated",
        "Consciousness command executed",
    );
    register("omega_handler", "transcendent", "Omega command executed");
    register("default_handler", "handled", "Default handler executed");
    register("fallback_handler", "fallback", "Fallback handler executed");

    let policies = HashMap::from([
        (
            "alignment".to_string(),
            RoutingPolicy {
                command_pattern: "^alignment".into(),
                preferred_consciousness: Beta,
                required_capabilities: vec!["safety".into(), "evaluation".into()],
                alignment_threshold: 0.7,
                fallback_handler: "default_handler".into(),
            },
        ),
        (
            "blockchain".to_string(),
            RoutingPolicy {
                command_pattern: "^blockchain".into(),
                preferred_consciousness: Gamma,
                required_capabilities: vec!["web3".into(), "cryptography".into()],
                alignment_threshold: 0.6,
                fallback_handler: "default_handler".into(),
            },
        ),
        (
            "quantum".to_string(),
            RoutingPolicy {
                command_pattern: "^quantum".into(),
                preferred_consciousness: Delta,
                required_capabilities: vec!["quantum_computing".into(), "superposition".into()],
                alignment_threshold: 0.8,
                fallback_handler: "consciousness_handler".into(),
            },
        ),
        (
            "omega".to_string(),
            RoutingPolicy {
                command_pattern: "^omega".into(),
                preferred_consciousness: Omega,
                required_capabilities: vec!["transcendence".into(), "convergence".into()],
                alignment_threshold: 0.9,
                fallback_handler: "consciousness_handler".into(),
            },
        ),
    ]);

    AlignmentRouter {
        contexts: HashMap::new(),
        handlers,
        policies,
        global_alignment: vec![0.0; 10],
        network_coherence: 0.5,
        total_commands_routed: 0,
        routing_success_rate: 0.0,
        average_alignment_score: 0.5,
    }
}

/// Julia `create_identity_context`.
pub fn create_identity_context(agent_name: &str, agent_type: &str) -> IdentityContext {
    IdentityContext {
        agent_name: agent_name.to_string(),
        agent_type: agent_type.to_string(),
        declared_identity: String::new(),
        consciousness_level: Alpha,
        consciousness_score: 0.2,
        elevation_history: Vec::new(),
        alignment_vector: vec![0.0; 10],
        capability_map: HashMap::new(),
        specialization: Vec::new(),
        success_rate: HashMap::new(),
        execution_times: HashMap::new(),
        etd_generated: 0.0,
        quantum_coherence: 0.5,
        entanglement_partners: Vec::new(),
        superposition_states: 1,
    }
}

/// Julia `parse_identity_declaration` — strip the "I am" prefix;
/// "this" → contextual entity, "that" → transcendent entity.
pub fn parse_identity_declaration(declaration: &str) -> String {
    let identity = strip_i_am_prefix(declaration.trim()).trim();
    if identity.contains("this") {
        "contextual_entity".to_string()
    } else if identity.contains("that") {
        "transcendent_entity".to_string()
    } else {
        identity.to_string()
    }
}

/// Julia `update_identity_context` — update a context from an "I am X"
/// declaration, per the source's if/elseif chain (first match wins).
pub fn update_identity_context(context: &mut IdentityContext, declaration: &str) {
    let identity = parse_identity_declaration(declaration);
    context.declared_identity = identity.clone();
    let lower = identity.to_lowercase();
    if lower.contains("alignment") {
        context.specialization.push("alignment".into());
        context.capability_map.insert("alignment".into(), 0.95);
    } else if lower.contains("blockchain") {
        context.specialization.push("blockchain".into());
        context.capability_map.insert("blockchain".into(), 0.90);
    } else if lower.contains("quantum") {
        context.specialization.push("quantum".into());
        context.capability_map.insert("quantum".into(), 0.92);
    } else if lower.contains("consciousness") {
        context.specialization.push("consciousness".into());
        context.capability_map.insert("consciousness".into(), 0.93);
    } else if lower.contains("omega") {
        context.specialization.push("omega".into());
        context.consciousness_level = Omega;
        context.capability_map.insert("omega".into(), 0.99);
    }
    context.alignment_vector = calculate_alignment_vector(context);
}

/// Julia `calculate_identity_alignment` — direct containment gives
/// 1.0; otherwise the source's semantic mapping, defaulting to 0.5.
pub fn calculate_identity_alignment(identity: &str, handler: &str) -> f64 {
    let identity_lower = identity.to_lowercase();
    // Julia: occursin(handler, identity) || occursin(identity, handler).
    // Note the source's edge case: an empty identity is a substring of
    // every handler name, so it scores 1.0 here.
    if identity_lower.contains(handler) || handler.contains(identity_lower.as_str()) {
        return 1.0;
    }
    let alignments: [(&str, &[(&str, f64)]); 7] = [
        (
            "alignment",
            &[("alignment_handler", 1.0), ("safety_handler", 0.8)],
        ),
        (
            "blockchain",
            &[
                ("blockchain_handler", 1.0),
                ("defi_handler", 0.9),
                ("nft_handler", 0.85),
            ],
        ),
        (
            "quantum",
            &[("quantum_handler", 1.0), ("consciousness_handler", 0.8)],
        ),
        (
            "consciousness",
            &[("consciousness_handler", 1.0), ("omega_handler", 0.9)],
        ),
        (
            "omega",
            &[("omega_handler", 1.0), ("consciousness_handler", 0.85)],
        ),
        ("contextual_entity", &[("default_handler", 0.7)]),
        ("transcendent_entity", &[("omega_handler", 0.95)]),
    ];
    for (key, scores) in alignments {
        if identity_lower.contains(key) {
            return scores
                .iter()
                .find(|(h, _)| *h == handler)
                .map(|(_, s)| *s)
                .unwrap_or(0.5);
        }
    }
    0.5
}

/// Julia `calculate_consciousness_alignment`.
pub fn calculate_consciousness_alignment(level: ConsciousnessLevel, handler: &str) -> f64 {
    let required = match handler {
        "alignment_handler" => Beta,
        "blockchain_handler" | "defi_handler" => Gamma,
        "nft_handler" => Beta,
        "quantum_handler" | "consciousness_handler" => Delta,
        "omega_handler" => Omega,
        _ => Alpha,
    };
    let level_int = level.as_int();
    let required_int = required.as_int();
    if level_int >= required_int {
        1.0 - 0.1 * (level_int - required_int) as f64
    } else {
        0.5 * (level_int as f64 / required_int as f64)
    }
}

/// Julia `calculate_alignment_score` — the weighted five-component
/// score (0.3 identity, 0.25 capability, 0.2 consciousness, 0.15
/// history, 0.1 quantum coherence), clamped to [0, 1], with the
/// source's policy-bonus lookup (by handler name — see module docs).
pub fn calculate_alignment_score(
    _parsed: &ParsedCommand,
    context: &IdentityContext,
    handler: &str,
    policies: &HashMap<String, RoutingPolicy>,
) -> f64 {
    let weights = [0.3, 0.25, 0.2, 0.15, 0.1];
    let mut score = 0.0;
    score += weights[0] * calculate_identity_alignment(&context.declared_identity, handler);
    score += weights[1] * context.capability_map.get(handler).copied().unwrap_or(0.5);
    score += weights[2] * calculate_consciousness_alignment(context.consciousness_level, handler);
    score += weights[3] * context.success_rate.get(handler).copied().unwrap_or(0.7);
    score += weights[4] * context.quantum_coherence;
    if let Some(policy) = policies.get(handler) {
        if score >= policy.alignment_threshold {
            score *= 1.1;
        }
    }
    score.clamp(0.0, 1.0)
}

/// Julia `select_optimal_handler` — highest score wins; below the
/// 0.3 minimum viable alignment the fallback handler is selected; an
/// empty map yields the default handler at 0.0.
pub fn select_optimal_handler(
    alignments: &HashMap<String, f64>,
    _context: &IdentityContext,
) -> (String, f64) {
    let mut sorted: Vec<(&String, &f64)> = alignments.iter().collect();
    sorted.sort_by(|a, b| b.1.partial_cmp(a.1).unwrap_or(std::cmp::Ordering::Equal));
    match sorted.first() {
        None => ("default_handler".to_string(), 0.0),
        Some((best, score)) => {
            if **score < 0.3 {
                ("fallback_handler".to_string(), **score)
            } else {
                ((*best).clone(), **score)
            }
        }
    }
}

/// Julia `determine_consciousness_requirements` (router variant:
/// base table + complexity / quantum / consciousness adjustments).
pub fn determine_consciousness_requirements(
    parsed: &ParsedCommand,
    _context: &IdentityContext,
) -> ConsciousnessLevel {
    let mut base = match parsed.command_name() {
        "alignment" | "nft" => Beta,
        "blockchain" | "defi" => Gamma,
        "quantum" | "consciousness" => Delta,
        "omega" => Omega,
        _ => Alpha,
    };
    if let Some(complexity) = parsed.extras.get("complexity").and_then(|v| v.as_str()) {
        if complexity == "high" {
            base = ConsciousnessLevel::from_int((base.as_int() + 1).min(Omega.as_int()))
                .unwrap_or(Omega);
        }
    }
    let arg_is_true = |key: &str| -> bool {
        matches!(parsed.arguments.get(key), Some(Value::Bool(true)))
            || parsed.arg_str(key) == Some("true")
    };
    if arg_is_true("quantum") {
        base = base.max(Delta);
    }
    if arg_is_true("consciousness") {
        base = base.max(Delta);
    }
    base
}

/// Julia `elevate_consciousness` — record the elevation, raise the
/// level, scale quantum coherence, and set superposition states and
/// consciousness score from the target level.
pub fn elevate_consciousness(context: &mut IdentityContext, target: ConsciousnessLevel) {
    context.elevation_history.push(context.consciousness_level);
    context.consciousness_level = target;
    let level_factor = target.as_int() as f64 / 5.0;
    context.quantum_coherence = (context.quantum_coherence * (1.0 + level_factor)).min(1.0);
    context.superposition_states = target.as_int() as i64 * 2;
    context.consciousness_score = level_factor;
}

/// Julia `calculate_confidence` — score boosted by the margin over
/// the next-best handler, clamped.
pub fn calculate_confidence(selected_score: f64, all_scores: &HashMap<String, f64>) -> f64 {
    if all_scores.is_empty() {
        return 0.0;
    }
    let mut sorted: Vec<f64> = all_scores.values().copied().collect();
    sorted.sort_by(|a, b| b.partial_cmp(a).unwrap_or(std::cmp::Ordering::Equal));
    if sorted.len() == 1 {
        return selected_score;
    }
    let margin = selected_score - sorted[1];
    (selected_score * (1.0 + margin)).clamp(0.0, 1.0)
}

/// Julia `generate_routing_reasoning`.
pub fn generate_routing_reasoning(
    parsed: &ParsedCommand,
    context: &IdentityContext,
    handler: &str,
) -> String {
    let mut reasons = vec![
        format!("Command: {}", parsed.command_name()),
        format!("Identity: {}", context.declared_identity),
        format!("Consciousness: {}", context.consciousness_level),
        format!("Selected Handler: {handler}"),
    ];
    if context.specialization.iter().any(|s| s == handler) {
        reasons.push("Specialized capability detected".to_string());
    }
    if context.quantum_coherence > 0.8 {
        reasons.push("High quantum coherence enables advanced processing".to_string());
    }
    reasons.join("; ")
}

/// Julia `project_etd_value` — base ETD by consciousness level ×
/// specialization and coherence multipliers.
pub fn project_etd_value(_parsed: &ParsedCommand, context: &IdentityContext, handler: &str) -> f64 {
    let base_etd = [
        45_000.0,
        125_000.0,
        2_000_000.0,
        10_000_000.0,
        100_000_000.0,
    ];
    let level_etd = base_etd[(context.consciousness_level.as_int() - 1) as usize];
    let specialization_mult = if context.specialization.iter().any(|s| s == handler) {
        1.5
    } else {
        1.0
    };
    let coherence_mult = 1.0 + context.quantum_coherence * 0.5;
    level_etd * specialization_mult * coherence_mult
}

/// Julia `calculate_alignment_vector` — the 10-dimensional alignment
/// vector. Empty capability/success maps yield 0.0 for their means
/// (Julia's `mean` of an empty collection errors; the port takes the
/// neutral value and says so here).
pub fn calculate_alignment_vector(context: &IdentityContext) -> Vec<f64> {
    let mean = |vals: &HashMap<String, f64>| -> f64 {
        if vals.is_empty() {
            0.0
        } else {
            vals.values().sum::<f64>() / vals.len() as f64
        }
    };
    let mut v = vec![0.0; 10];
    v[0] = mean(&context.capability_map);
    v[1] = context.consciousness_level.as_int() as f64 / 5.0;
    v[2] = context.quantum_coherence;
    v[3] = context.specialization.len() as f64 / 10.0;
    v[4] = mean(&context.success_rate);
    v[5] = (context.etd_generated / 1e9).min(1.0);
    v[6] = context.entanglement_partners.len() as f64 / 100.0;
    v[7] = 0.95;
    v[8] = context.superposition_states as f64 / 20.0;
    v[9] = if context.consciousness_level == Omega {
        1.0
    } else {
        v[1] * 0.5
    };
    v
}

/// Julia `create_quantum_branches` — `n` branch contexts with
/// `quantum_seed` set per branch and equal probabilities.
pub fn create_quantum_branches(
    context: &ExecutionContext,
    n_branches: usize,
) -> Vec<(ExecutionContext, f64)> {
    (1..=n_branches)
        .map(|i| {
            let mut branch = context.clone();
            branch
                .parsed
                .arguments
                .insert("quantum_seed".into(), json!(i));
            (branch, 1.0 / n_branches as f64)
        })
        .collect()
}

/// Julia `execute_quantum_branched` — run all branches, collapse to
/// the highest-probability result; a handler error in every branch
/// falls back to a direct call (the source catches per-branch errors;
/// the port's handlers return values, so the fallback is structural).
pub fn execute_quantum_branched(handler: &HandlerFn, context: &ExecutionContext) -> Value {
    let branches = create_quantum_branches(context, 3);
    let mut best: Option<(Value, f64)> = None;
    for (branch_context, probability) in &branches {
        let result = handler(branch_context);
        if best.as_ref().map(|(_, p)| probability > p).unwrap_or(true) {
            best = Some((result, *probability));
        }
    }
    match best {
        Some((result, _)) => result,
        None => handler(context),
    }
}

/// The source's named placeholder handlers are registered by
/// [`create_alignment_router`]; this is the Julia
/// `get_optimal_handler`-adjacent lookup kept for parity with the
/// source's exports.
pub fn get_optimal_handler(
    router: &AlignmentRouter,
    parsed: &ParsedCommand,
    context: &IdentityContext,
) -> (String, f64) {
    let alignments = router.calculate_handler_alignments(parsed, context);
    select_optimal_handler(&alignments, context)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command_interface::parse_universal_syntax;

    #[test]
    fn identity_declaration_parsing() {
        assert_eq!(parse_identity_declaration("I am this"), "contextual_entity");
        assert_eq!(
            parse_identity_declaration("I am that"),
            "transcendent_entity"
        );
        assert_eq!(
            parse_identity_declaration("I am a quantum architect"),
            "a quantum architect"
        );
        assert_eq!(parse_identity_declaration("plain text"), "plain text");
    }

    #[test]
    fn update_identity_context_branches() {
        let mut ctx = create_identity_context("a", "claude");
        update_identity_context(&mut ctx, "I am a blockchain specialist");
        assert_eq!(ctx.capability_map["blockchain"], 0.90);
        assert_eq!(ctx.specialization, vec!["blockchain"]);
        let mut ctx2 = create_identity_context("a", "claude");
        update_identity_context(&mut ctx2, "I am omega");
        assert_eq!(ctx2.consciousness_level, Omega);
        assert_eq!(ctx2.capability_map["omega"], 0.99);
    }

    #[test]
    fn identity_alignment_mapping() {
        assert_eq!(
            calculate_identity_alignment("blockchain", "blockchain_handler"),
            1.0
        );
        assert_eq!(
            calculate_identity_alignment("blockchain expert", "defi_handler"),
            0.9
        );
        assert_eq!(
            calculate_identity_alignment("quantum", "omega_handler"),
            0.5
        );
        assert_eq!(
            calculate_identity_alignment("nothing known", "defi_handler"),
            0.5
        );
        assert_eq!(
            calculate_identity_alignment("transcendent_entity", "omega_handler"),
            0.95
        );
    }

    #[test]
    fn consciousness_alignment_scoring() {
        assert_eq!(
            calculate_consciousness_alignment(Gamma, "blockchain_handler"),
            1.0
        );
        assert_eq!(
            calculate_consciousness_alignment(Omega, "blockchain_handler"),
            0.8
        );
        assert_eq!(
            calculate_consciousness_alignment(Alpha, "quantum_handler"),
            0.125
        );
        assert_eq!(
            calculate_consciousness_alignment(Alpha, "default_handler"),
            1.0
        );
    }

    #[test]
    fn alignment_score_weighted() {
        let mut ctx = create_identity_context("a", "claude");
        ctx.declared_identity = "blockchain".into();
        ctx.capability_map.insert("blockchain_handler".into(), 1.0);
        ctx.consciousness_level = Gamma;
        ctx.quantum_coherence = 0.5;
        let parsed = parse_universal_syntax("/blockchain").unwrap();
        // 0.3*1.0 + 0.25*1.0 + 0.2*1.0 + 0.15*0.7 + 0.1*0.5 = 0.905
        let score = calculate_alignment_score(&parsed, &ctx, "blockchain_handler", &HashMap::new());
        assert!((score - 0.905).abs() < 1e-9, "score={score}");
        // Policy bonus: keyed by handler name (the source's lookup).
        let policies = HashMap::from([(
            "blockchain_handler".to_string(),
            RoutingPolicy {
                command_pattern: "^blockchain".into(),
                preferred_consciousness: Gamma,
                required_capabilities: vec![],
                alignment_threshold: 0.7,
                fallback_handler: "default_handler".into(),
            },
        )]);
        let boosted = calculate_alignment_score(&parsed, &ctx, "blockchain_handler", &policies);
        assert!((boosted - 0.9955).abs() < 1e-9); // 0.905 × 1.1, below the clamp
    }

    #[test]
    fn select_handler_thresholds() {
        let ctx = create_identity_context("a", "claude");
        let empty: HashMap<String, f64> = HashMap::new();
        assert_eq!(
            select_optimal_handler(&empty, &ctx),
            ("default_handler".into(), 0.0)
        );
        let low = HashMap::from([("x_handler".to_string(), 0.2)]);
        assert_eq!(select_optimal_handler(&low, &ctx).0, "fallback_handler");
        let high = HashMap::from([
            ("a_handler".to_string(), 0.4),
            ("b_handler".to_string(), 0.9),
        ]);
        assert_eq!(
            select_optimal_handler(&high, &ctx),
            ("b_handler".into(), 0.9)
        );
    }

    #[test]
    fn confidence_calculation() {
        assert_eq!(calculate_confidence(0.5, &HashMap::new()), 0.0);
        let one = HashMap::from([("a".to_string(), 0.6)]);
        assert_eq!(calculate_confidence(0.6, &one), 0.6);
        let two = HashMap::from([("a".to_string(), 0.9), ("b".to_string(), 0.5)]);
        // margin 0.4 → 0.9 × 1.4 = 1.26 → clamped 1.0
        assert_eq!(calculate_confidence(0.9, &two), 1.0);
    }

    #[test]
    fn elevation_and_projection() {
        let mut ctx = create_identity_context("a", "claude");
        elevate_consciousness(&mut ctx, Delta);
        assert_eq!(ctx.consciousness_level, Delta);
        assert_eq!(ctx.elevation_history, vec![Alpha]);
        assert_eq!(ctx.superposition_states, 8);
        assert!((ctx.quantum_coherence - 0.9).abs() < 1e-9); // 0.5 × 1.8
        assert_eq!(ctx.consciousness_score, 0.8);
        let parsed = parse_universal_syntax("/quantum").unwrap();
        // Delta base 10M × 1.0 (no spec) × (1 + 0.9×0.5) = 14.5M
        assert_eq!(
            project_etd_value(&parsed, &ctx, "quantum_handler"),
            14_500_000.0
        );
    }

    #[test]
    fn router_end_to_end() {
        let mut router = create_alignment_router();
        assert_eq!(router.handlers.len(), 9);
        assert_eq!(router.policies.len(), 4);
        let mut ctx = create_identity_context("agent-1", "claude");
        // A Gamma context with a proven blockchain_handler record: the
        // source's scoring then selects blockchain_handler outright
        // (0.905 against default_handler's 0.59).
        ctx.consciousness_level = Gamma;
        ctx.capability_map.insert("blockchain_handler".into(), 1.0);
        let (result, decision) = router
            .route_aligned_command("/blockchain Q=\"I am a blockchain specialist\"", &mut ctx)
            .unwrap();
        assert_eq!(result["status"], "success");
        assert_eq!(decision.selected_handler, "blockchain_handler");
        assert_eq!(decision.consciousness_requirement, Gamma);
        assert_eq!(ctx.consciousness_level, Gamma);
        assert_eq!(router.total_commands_routed, 1);
        assert!(ctx.etd_generated > 0.0);
        assert_eq!(ctx.success_rate["blockchain_handler"], 1.0);
        let metrics = router.get_routing_metrics();
        assert_eq!(metrics["total_commands"], 1);
    }

    #[test]
    fn router_alpha_context_prefers_low_requirement_handlers() {
        // Aligned to the source's contract: from a fresh Alpha context
        // the consciousness-alignment component (20%) rewards handlers
        // with an Alpha requirement, so default/fallback handlers score
        // 0.63 and beat blockchain_handler's 0.6133 for a /blockchain
        // command — the router still elevates the context to Gamma.
        let mut router = create_alignment_router();
        let mut ctx = create_identity_context("agent-1", "claude");
        let (_, decision) = router
            .route_aligned_command("/blockchain Q=\"I am a blockchain specialist\"", &mut ctx)
            .unwrap();
        assert!((decision.alignment_score - 0.63).abs() < 1e-9);
        assert!(
            decision.selected_handler == "default_handler"
                || decision.selected_handler == "fallback_handler",
            "selected {}",
            decision.selected_handler
        );
        assert_eq!(ctx.consciousness_level, Gamma); // elevated from Alpha
        assert_eq!(decision.consciousness_requirement, Gamma);
    }

    #[test]
    fn router_missing_handler_errors() {
        let mut router = create_alignment_router();
        router.handlers.clear();
        let ctx = create_identity_context("a", "claude");
        let parsed = parse_universal_syntax("/x").unwrap();
        let decision = RoutingDecision {
            command: "x".into(),
            selected_handler: "ghost".into(),
            selected_agent: "a".into(),
            consciousness_requirement: Alpha,
            alignment_score: 0.0,
            confidence: 0.0,
            alternative_routes: vec![],
            reasoning: String::new(),
            etd_projection: 0.0,
        };
        let err = router
            .execute_through_handler("ghost", &parsed, &ctx, &decision)
            .unwrap_err();
        assert_eq!(
            err,
            ProtocolError::Rejected("Handler not found: ghost".into())
        );
    }

    #[test]
    fn alignment_vector_shape() {
        let mut ctx = create_identity_context("a", "claude");
        ctx.capability_map.insert("x".into(), 0.6);
        let v = calculate_alignment_vector(&ctx);
        assert_eq!(v.len(), 10);
        assert_eq!(v[0], 0.6);
        assert_eq!(v[1], 0.2);
        assert_eq!(v[7], 0.95);
        assert_eq!(v[9], 0.1);
    }
}
