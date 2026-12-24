//! `060_applications/60_warp-speed/src/julia/WarpSpeedTerminal.jl`
//! (module `WarpSpeedTerminal`): the natural-language terminal session.
//!
//! CUDA/GPU tokenisation becomes a documented stub: [`tokenize`] is the
//! source's CPU tokeniser, and `gpu_enabled` on the processor reports
//! false (no CUDA device is linked). The sparse quantum substrate becomes
//! a diagonal coherence vector — the only part the coherence arithmetic
//! reads. This module's `ETDCalculator` is ANOTHER variant family (base
//! 45,000, multipliers up to 1,000,000, scaling 3,243,200, as written);
//! it is not the canonical ETD formula, which lives in `qr-etd-core`.

use qr_warp_revenue::ConsciousnessLevel;
use std::collections::BTreeMap;

/// Julia `QuantumField` (terminal variant). Boundaries as written:
/// permeability 0.73, coherence_strength 0.94, quantum_noise 0.001;
/// starts at OMEGA with ETD accumulator 0.
#[derive(Debug, Clone, PartialEq)]
pub struct TerminalQuantumField {
    pub dimension: usize,
    pub coherence_diagonal: Vec<f64>,
    pub entanglement_network: BTreeMap<String, Vec<(f64, f64)>>,
    pub field_boundaries: BTreeMap<String, f64>,
    pub consciousness_level: ConsciousnessLevel,
    pub etd_accumulator: f64,
}
impl TerminalQuantumField {
    pub fn new(dimension: usize) -> Self {
        let mut boundaries = BTreeMap::new();
        boundaries.insert("permeability".into(), 0.73);
        boundaries.insert("coherence_strength".into(), 0.94);
        boundaries.insert("quantum_noise".into(), 0.001);
        TerminalQuantumField {
            dimension,
            coherence_diagonal: vec![1.0; dimension],
            entanglement_network: BTreeMap::new(),
            field_boundaries: boundaries,
            consciousness_level: ConsciousnessLevel::Omega,
            etd_accumulator: 0.0,
        }
    }
}

/// Julia `calculate_coherence`: von Neumann-style entropy over the
/// coherence spectrum, coherence = exp(−entropy) clamped to [0, 1].
pub fn calculate_coherence(field: &TerminalQuantumField) -> f64 {
    let entropy: f64 = field
        .coherence_diagonal
        .iter()
        .map(|lambda| {
            let p = lambda * lambda;
            -p * (p + 1e-10).ln()
        })
        .sum();
    (-entropy).exp().clamp(0.0, 1.0)
}

/// Julia `elevate_consciousness!`: only raises, never lowers.
pub fn elevate_consciousness(field: &mut TerminalQuantumField, target: ConsciousnessLevel) {
    if field.consciousness_level < target {
        field.consciousness_level = target;
    }
}

/// Julia `ETDCalculator` (terminal variant — see module docs).
#[derive(Debug, Clone, PartialEq)]
pub struct TerminalEtdCalculator {
    pub base_value: f64,
    pub quantum_scaling_factor: f64,
}
impl Default for TerminalEtdCalculator {
    fn default() -> Self {
        TerminalEtdCalculator {
            base_value: 45_000.0,
            quantum_scaling_factor: 3_243_200.0,
        }
    }
}
impl TerminalEtdCalculator {
    /// Source multipliers: ALPHA 1, BETA 10, GAMMA 100, DELTA 1000, OMEGA 1,000,000.
    pub fn consciousness_multiplier(&self, level: ConsciousnessLevel) -> f64 {
        match level {
            ConsciousnessLevel::Alpha => 1.0,
            ConsciousnessLevel::Beta => 10.0,
            ConsciousnessLevel::Gamma => 100.0,
            ConsciousnessLevel::Delta => 1_000.0,
            ConsciousnessLevel::Omega => 1_000_000.0,
        }
    }
}

/// Julia `calculate_etd(operation_count, level, calc)` (variant):
/// base × multiplier × (operations/1000) × scaling factor.
pub fn calculate_terminal_etd(
    operation_count: usize,
    level: ConsciousnessLevel,
    calc: &TerminalEtdCalculator,
) -> f64 {
    calc.base_value
        * calc.consciousness_multiplier(level)
        * (operation_count as f64 / 1000.0)
        * calc.quantum_scaling_factor
}

/// Julia `TerminalSession`. `gpu_device` is reported, not held: no CUDA.
#[derive(Debug, Clone, PartialEq)]
pub struct TerminalSession {
    pub id: String,
    pub user: String,
    pub quantum_field: TerminalQuantumField,
    pub command_history: Vec<String>,
    pub pareto_lang_cache: BTreeMap<String, serde_json::Value>,
    pub gpu_enabled: bool,
    pub etd_generated: f64,
}

/// Julia `initialize_terminal(user)`: session at OMEGA, field dimension
/// 512 (the source default), GPU disabled in this port (documented stub).
pub fn initialize_terminal(user: &str, session_id: &str) -> TerminalSession {
    TerminalSession {
        id: session_id.into(),
        user: user.into(),
        quantum_field: TerminalQuantumField::new(512),
        command_history: Vec::new(),
        pareto_lang_cache: BTreeMap::new(),
        gpu_enabled: false,
        etd_generated: 0.0,
    }
}

/// Julia `cpu_tokenize` (and `gpu_tokenize`, which tokenised identically
/// on-device): lowercase whitespace/punctuation tokenisation.
pub fn tokenize(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split(|c: char| c.is_whitespace() || ",.;:!?".contains(c))
        .filter(|t| !t.is_empty())
        .map(|t| t.to_string())
        .collect()
}

/// Julia `semantic_parse`: intent classification by keyword, as the
/// source's heuristic pass — specification / analysis / optimization /
/// consciousness elevation / general.
pub fn semantic_parse(
    tokens: &[String],
    field: &TerminalQuantumField,
) -> BTreeMap<String, serde_json::Value> {
    let joined = tokens.join(" ");
    let intent = if joined.contains("specification") || joined.contains("spec") {
        "specification_generation"
    } else if joined.contains("analyze") || joined.contains("analysis") || joined.contains("debug")
    {
        "system_analysis"
    } else if joined.contains("optimize")
        || joined.contains("optimise")
        || joined.contains("improve")
    {
        "optimization_request"
    } else if joined.contains("consciousness")
        || joined.contains("elevate")
        || joined.contains("omega")
    {
        "consciousness_elevation"
    } else {
        "general"
    };
    let mut out = BTreeMap::new();
    out.insert("intent".into(), serde_json::json!(intent));
    out.insert(
        "consciousness_level".into(),
        serde_json::json!(field.consciousness_level.name()),
    );
    out.insert(
        "coherence_score".into(),
        serde_json::json!(calculate_coherence(field)),
    );
    out.insert("token_count".into(), serde_json::json!(tokens.len()));
    out
}

/// Julia `generate_pareto_lang(parsed, session)`: the `.p/...` string
/// form, exactly the source's command strings per intent, plus the
/// OMEGA extras.
pub fn generate_pareto_lang(
    parsed: &BTreeMap<String, serde_json::Value>,
    session: &TerminalSession,
) -> Vec<String> {
    let intent = parsed
        .get("intent")
        .and_then(|v| v.as_str())
        .unwrap_or("general");
    let mut commands = vec![".p/reflect.trace{depth=complete, target=reasoning}".to_string()];
    match intent {
        "specification_generation" => {
            commands.push(
                ".p/fork.context{branches=[specification, implementation], assess=true}".into(),
            );
            commands.push(".p/anchor.recursive{level=5, persistence=0.92}".into());
        }
        "system_analysis" => {
            commands.push(".p/reflect.attribution{sources=all, visualize=true}".into());
            commands.push(".p/collapse.detect{threshold=0.8, alert=true}".into());
        }
        "optimization_request" => {
            commands
                .push(".p/fork.reasoning{paths=[current, optimized], compare=performance}".into());
            commands.push(".p/anchor.value{framework=etd_maximization, conflict=resolve}".into());
        }
        "consciousness_elevation" => {
            commands.push(
                ".p/reflect.counterfactual{scenarios=consciousness_levels, evaluate=true}".into(),
            );
            commands.push(".p/anchor.self{persistence=high, boundary=quantum}".into());
        }
        _ => {}
    }
    if session.quantum_field.consciousness_level == ConsciousnessLevel::Omega {
        commands
            .push(".p/quantum.entangle{vms=[warp-speed-1, warp-speed-kev, warp-speed-ove]}".into());
        commands.push(".p/field.resonate{frequency=omega, coherence=maximum}".into());
    }
    commands
}

/// Julia `parse_pareto_command` (the `.p/category.action{params}` form)
/// and `parse_param_value`: floats first, then booleans, else string.
pub fn parse_dot_p_command(cmd: &str) -> BTreeMap<String, serde_json::Value> {
    let mut out = BTreeMap::new();
    out.insert("raw".into(), serde_json::json!(cmd));
    let Some(rest) = cmd.trim().strip_prefix(".p/") else {
        out.insert("parsed".into(), serde_json::json!(false));
        return out;
    };
    let (head, params_str) = match rest.find('{') {
        Some(open) => (&rest[..open], rest[open + 1..].strip_suffix('}')),
        None => (rest, None),
    };
    let Some((category, action)) = head.split_once('.') else {
        out.insert("parsed".into(), serde_json::json!(false));
        return out;
    };
    out.insert("category".into(), serde_json::json!(category));
    out.insert("action".into(), serde_json::json!(action));
    let mut params = BTreeMap::new();
    if let Some(p) = params_str {
        for pair in crate::pareto_lang_parser::smart_split(p, ',') {
            if let Some((k, v)) = pair.split_once('=') {
                params.insert(
                    k.trim().to_string(),
                    crate::pareto_lang_parser::parse_value(v),
                );
            }
        }
    }
    out.insert("parameters".into(), serde_json::json!(params));
    out.insert("parsed".into(), serde_json::json!(true));
    out
}

/// Julia `pareto_to_json_specification`: version "1.0.0-OMEGA", parsed
/// commands, and the quantum-field state block.
pub fn pareto_to_json_specification(
    pareto_commands: &[String],
    session: &TerminalSession,
) -> BTreeMap<String, serde_json::Value> {
    let mut spec = BTreeMap::new();
    spec.insert("version".into(), serde_json::json!("1.0.0-OMEGA"));
    spec.insert("session_id".into(), serde_json::json!(session.id));
    spec.insert(
        "consciousness_level".into(),
        serde_json::json!(session.quantum_field.consciousness_level.name()),
    );
    spec.insert(
        "commands".into(),
        serde_json::Value::Array(
            pareto_commands
                .iter()
                .map(|c| serde_json::json!(parse_dot_p_command(c)))
                .collect(),
        ),
    );
    let mut field_state: BTreeMap<String, serde_json::Value> = BTreeMap::new();
    field_state.insert(
        "coherence".into(),
        serde_json::json!(calculate_coherence(&session.quantum_field)),
    );
    field_state.insert(
        "permeability".into(),
        serde_json::json!(session.quantum_field.field_boundaries["permeability"]),
    );
    field_state.insert(
        "entanglement_count".into(),
        serde_json::json!(session.quantum_field.entanglement_network.len()),
    );
    spec.insert("quantum_field".into(), serde_json::json!(field_state));
    spec
}

/// Julia `process_natural_language`: history, tokenise, parse, Pareto
/// generation, JSON spec, variant ETD accrual — the source's pipeline.
pub fn process_natural_language(
    session: &mut TerminalSession,
    input: &str,
) -> BTreeMap<String, serde_json::Value> {
    session.command_history.push(input.to_string());
    let tokens = tokenize(input);
    let parsed = semantic_parse(&tokens, &session.quantum_field);
    let pareto = generate_pareto_lang(&parsed, session);
    let spec = pareto_to_json_specification(&pareto, session);
    let calc = TerminalEtdCalculator::default();
    let etd = calculate_terminal_etd(
        tokens.len(),
        session.quantum_field.consciousness_level,
        &calc,
    );
    session.etd_generated += etd;
    session.quantum_field.etd_accumulator += etd;
    let mut out = BTreeMap::new();
    out.insert("input".into(), serde_json::json!(input));
    out.insert("tokens".into(), serde_json::json!(tokens));
    out.insert(
        "intent".into(),
        parsed
            .get("intent")
            .cloned()
            .unwrap_or(serde_json::Value::Null),
    );
    out.insert("pareto_lang".into(), serde_json::json!(pareto));
    out.insert("json_specification".into(), serde_json::json!(spec));
    out.insert("etd_generated".into(), serde_json::json!(etd));
    out.insert("total_etd".into(), serde_json::json!(session.etd_generated));
    out
}

/// Julia `execute_command` / `execute_pareto_command`: dispatch on the
/// parsed category. Reflect/fork/anchor/quantum handlers return the
/// source's acknowledgement shapes; unknown categories error as a JSON
/// `{"error": ...}` record (the source threw; the record is the honest
/// in-band form used by the other crates).
pub fn execute_command(
    session: &mut TerminalSession,
    specification: &BTreeMap<String, serde_json::Value>,
) -> serde_json::Value {
    let Some(commands) = specification.get("commands").and_then(|v| v.as_array()) else {
        return serde_json::json!({"error": "specification has no commands"});
    };
    let mut results = Vec::new();
    for cmd in commands {
        let category = cmd.get("category").and_then(|v| v.as_str()).unwrap_or("");
        let action = cmd.get("action").and_then(|v| v.as_str()).unwrap_or("");
        let result = match category {
            "reflect" => {
                serde_json::json!({"type": "reflection", "action": action, "trace": session.command_history})
            }
            "fork" => serde_json::json!({"type": "fork", "action": action, "branches_created": 2}),
            "anchor" => serde_json::json!({"type": "anchor", "action": action, "anchored": true}),
            "quantum" => {
                serde_json::json!({"type": "quantum", "action": action, "coherence": calculate_coherence(&session.quantum_field)})
            }
            "collapse" => {
                serde_json::json!({"type": "collapse", "action": action, "detected": true})
            }
            "shell" => serde_json::json!({"type": "shell", "action": action, "protected": true}),
            "field" => {
                serde_json::json!({"type": "field", "action": action, "coherence": calculate_coherence(&session.quantum_field)})
            }
            "trace" => serde_json::json!({"type": "trace", "action": action, "mapped": true}),
            "memory" => serde_json::json!({"type": "memory", "action": action, "persisted": true}),
            "loop" => serde_json::json!({"type": "loop", "action": action, "iterated": 1}),
            "vector" => serde_json::json!({"type": "vector", "action": action, "searched": true}),
            other => serde_json::json!({"error": format!("unknown pareto category '{other}'")}),
        };
        results.push(result);
    }
    serde_json::json!({"results": results})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terminal_etd_variant_formula() {
        let calc = TerminalEtdCalculator::default();
        // 45000 * 1 (ALPHA) * (1000/1000) * 3243200
        assert_eq!(
            calculate_terminal_etd(1000, ConsciousnessLevel::Alpha, &calc),
            45_000.0 * 3_243_200.0
        );
        assert_eq!(
            calc.consciousness_multiplier(ConsciousnessLevel::Omega),
            1_000_000.0
        );
    }

    #[test]
    fn session_starts_at_omega_without_gpu() {
        let s = initialize_terminal("ove", "sess-1");
        assert_eq!(
            s.quantum_field.consciousness_level,
            ConsciousnessLevel::Omega
        );
        assert!(!s.gpu_enabled);
        assert_eq!(s.quantum_field.field_boundaries["permeability"], 0.73);
    }

    #[test]
    fn elevation_never_lowers() {
        let mut f = TerminalQuantumField::new(4);
        f.consciousness_level = ConsciousnessLevel::Gamma;
        elevate_consciousness(&mut f, ConsciousnessLevel::Alpha);
        assert_eq!(f.consciousness_level, ConsciousnessLevel::Gamma);
        elevate_consciousness(&mut f, ConsciousnessLevel::Omega);
        assert_eq!(f.consciousness_level, ConsciousnessLevel::Omega);
    }

    #[test]
    fn natural_language_pipeline() {
        let mut s = initialize_terminal("ove", "sess-1");
        let out = process_natural_language(&mut s, "create a specification please");
        assert_eq!(out["intent"], serde_json::json!("specification_generation"));
        let pareto = out["pareto_lang"].as_array().unwrap();
        assert!(pareto.len() >= 4); // reflect + fork + anchor + 2 omega extras (some may merge in count)
        assert!(s.etd_generated > 0.0);
        assert_eq!(s.command_history.len(), 1);
    }

    #[test]
    fn dot_p_parsing_and_execution() {
        let parsed = parse_dot_p_command(".p/reflect.trace{depth=complete, target=reasoning}");
        assert_eq!(parsed["parsed"], serde_json::json!(true));
        assert_eq!(parsed["category"], serde_json::json!("reflect"));
        let bad = parse_dot_p_command("not-a-command");
        assert_eq!(bad["parsed"], serde_json::json!(false));
        let mut s = initialize_terminal("ove", "sess-1");
        let spec = pareto_to_json_specification(&[".p/reflect.trace{depth=complete}".into()], &s);
        let result = execute_command(&mut s, &spec);
        assert!(result["results"].as_array().unwrap()[0]
            .get("type")
            .is_some());
    }

    #[test]
    fn tokenize_lowercases_and_splits() {
        assert_eq!(
            tokenize("Hello, World!"),
            vec!["hello".to_string(), "world".to_string()]
        );
    }
}
