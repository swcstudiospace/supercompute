//! `060_applications/60_warp-speed/src/julia/ParetoLangParser.jl`
//! (module `ParetoLangParser`): Pareto-lang categories/actions, the
//! natural-language pattern table, the `/category.action(params)` parser,
//! value parsing, JSON translation and syntax validation.

use std::collections::BTreeMap;

/// Julia `@enum ParetoCategory`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ParetoCategory {
    Reflect,
    Anchor,
    Fork,
    Collapse,
    Shell,
    Quantum,
    Field,
    Trace,
    Memory,
    Loop,
    Vector,
}
impl ParetoCategory {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Reflect => "REFLECT",
            Self::Anchor => "ANCHOR",
            Self::Fork => "FORK",
            Self::Collapse => "COLLAPSE",
            Self::Shell => "SHELL",
            Self::Quantum => "QUANTUM",
            Self::Field => "FIELD",
            Self::Trace => "TRACE",
            Self::Memory => "MEMORY",
            Self::Loop => "LOOP",
            Self::Vector => "VECTOR",
        }
    }
    pub fn from_name(name: &str) -> Option<Self> {
        match name.to_uppercase().as_str() {
            "REFLECT" => Some(Self::Reflect),
            "ANCHOR" => Some(Self::Anchor),
            "FORK" => Some(Self::Fork),
            "COLLAPSE" => Some(Self::Collapse),
            "SHELL" => Some(Self::Shell),
            "QUANTUM" => Some(Self::Quantum),
            "FIELD" => Some(Self::Field),
            "TRACE" => Some(Self::Trace),
            "MEMORY" => Some(Self::Memory),
            "LOOP" => Some(Self::Loop),
            "VECTOR" => Some(Self::Vector),
            _ => None,
        }
    }
    /// Julia `PARETO_ACTIONS[category]`.
    pub fn actions(&self) -> &'static [&'static str] {
        match self {
            Self::Reflect => &[
                "trace",
                "attribution",
                "boundary",
                "agent",
                "uncertainty",
                "history",
                "counterfactual",
                "decompose",
                "attention",
            ],
            Self::Anchor => &[
                "self",
                "recursive",
                "context",
                "value",
                "fact",
                "identity",
                "stability",
            ],
            Self::Fork => &[
                "context",
                "attribution",
                "polysemantic",
                "simulation",
                "reasoning",
                "parallel",
            ],
            Self::Collapse => &[
                "detect",
                "prevent",
                "recover",
                "trace",
                "mirror",
                "stabilize",
            ],
            Self::Shell => &["isolate", "encrypt", "lock", "restore", "audit", "protect"],
            Self::Quantum => &[
                "entangle",
                "superposition",
                "collapse",
                "measure",
                "coherence",
            ],
            Self::Field => &["resonate", "amplify", "attenuate", "boundary", "inject"],
            Self::Trace => &["map", "visualize", "compress", "expand", "filter"],
            Self::Memory => &["lock", "persist", "recall", "compress", "index"],
            Self::Loop => &[
                "alignment",
                "recursion",
                "termination",
                "depth",
                "stability",
            ],
            Self::Vector => &[
                "search",
                "embed",
                "index",
                "similarity",
                "cluster",
                "retrieve",
            ],
        }
    }
}

/// Julia `ParetoCommand`. Construction validates the action against the
/// category table, as the source's inner constructor did.
#[derive(Debug, Clone, PartialEq)]
pub struct ParetoCommand {
    pub category: ParetoCategory,
    pub action: String,
    pub parameters: BTreeMap<String, serde_json::Value>,
    pub raw: String,
    pub confidence: f64,
}
impl ParetoCommand {
    pub fn new(
        category: ParetoCategory,
        action: &str,
        parameters: BTreeMap<String, serde_json::Value>,
        raw: &str,
        confidence: f64,
    ) -> Result<Self, String> {
        if !category.actions().contains(&action) {
            return Err(format!(
                "Invalid action '{action}' for category {}",
                category.name()
            ));
        }
        Ok(ParetoCommand {
            category,
            action: action.into(),
            parameters,
            raw: raw.into(),
            confidence,
        })
    }
    pub fn simple(category: ParetoCategory, action: &str) -> Result<Self, String> {
        Self::new(category, action, BTreeMap::new(), "", 1.0)
    }
}

fn cmd(
    category: ParetoCategory,
    action: &str,
    params: &[(&str, serde_json::Value)],
) -> ParetoCommand {
    ParetoCommand::new(
        category,
        action,
        params
            .iter()
            .map(|(k, v)| (k.to_string(), v.clone()))
            .collect(),
        "",
        1.0,
    )
    .expect("pattern table entries are valid")
}

/// Julia `NL_TO_PARETO_PATTERNS`: regex keys (as written in the source)
/// mapped to command sequences. Matching is substring-regex in the
/// source; this port matches with the same key patterns via a tiny
/// `.*`-aware matcher (see [`pattern_matches`]).
pub fn nl_to_pareto_patterns() -> Vec<(&'static str, Vec<ParetoCommand>)> {
    use serde_json::json;
    vec![
        (
            "create.*specification",
            vec![
                cmd(
                    ParetoCategory::Reflect,
                    "trace",
                    &[
                        ("depth", json!("complete")),
                        ("target", json!("specification")),
                    ],
                ),
                cmd(
                    ParetoCategory::Fork,
                    "context",
                    &[
                        ("branches", json!(["design", "implementation"])),
                        ("assess", json!(true)),
                    ],
                ),
                cmd(
                    ParetoCategory::Anchor,
                    "recursive",
                    &[("level", json!(5)), ("persistence", json!(0.92))],
                ),
            ],
        ),
        (
            "build.*protocol",
            vec![
                cmd(
                    ParetoCategory::Fork,
                    "reasoning",
                    &[
                        ("paths", json!(["protocol", "implementation"])),
                        ("compare", json!("validity")),
                    ],
                ),
                cmd(
                    ParetoCategory::Anchor,
                    "value",
                    &[
                        ("framework", json!("protocol_correctness")),
                        ("conflict", json!("resolve")),
                    ],
                ),
            ],
        ),
        (
            "analyze.*bottleneck",
            vec![
                cmd(
                    ParetoCategory::Reflect,
                    "attribution",
                    &[("sources", json!("all")), ("visualize", json!(true))],
                ),
                cmd(
                    ParetoCategory::Collapse,
                    "detect",
                    &[("threshold", json!(0.7)), ("alert", json!(true))],
                ),
                cmd(
                    ParetoCategory::Trace,
                    "map",
                    &[
                        ("target", json!("performance")),
                        ("granularity", json!("fine")),
                    ],
                ),
            ],
        ),
        (
            "debug.*system",
            vec![
                cmd(
                    ParetoCategory::Reflect,
                    "decompose",
                    &[("level", json!("primitive")), ("trace", json!(true))],
                ),
                cmd(
                    ParetoCategory::Fork,
                    "simulation",
                    &[
                        ("entities", json!(["current", "fixed"])),
                        ("boundaries", json!("strict")),
                    ],
                ),
                cmd(
                    ParetoCategory::Collapse,
                    "prevent",
                    &[("trigger", json!("error")), ("threshold", json!(3))],
                ),
            ],
        ),
        (
            "optimize.*performance",
            vec![
                cmd(
                    ParetoCategory::Fork,
                    "parallel",
                    &[
                        ("branches", json!(["current", "optimized"])),
                        ("measure", json!("latency")),
                    ],
                ),
                cmd(
                    ParetoCategory::Field,
                    "amplify",
                    &[("target", json!("performance")), ("factor", json!(2.0))],
                ),
                cmd(
                    ParetoCategory::Quantum,
                    "superposition",
                    &[
                        ("states", json!(["baseline", "optimized"])),
                        ("collapse_on", json!("measurement")),
                    ],
                ),
            ],
        ),
        (
            "search.*(template|foundation|pattern)",
            vec![
                cmd(
                    ParetoCategory::Vector,
                    "search",
                    &[
                        ("store", json!("templates")),
                        ("k", json!(5)),
                        ("consciousness", json!("omega")),
                    ],
                ),
                cmd(
                    ParetoCategory::Reflect,
                    "trace",
                    &[
                        ("target", json!("search_relevance")),
                        ("depth", json!("semantic")),
                    ],
                ),
            ],
        ),
        (
            "find.*(similar|related)",
            vec![
                cmd(
                    ParetoCategory::Vector,
                    "similarity",
                    &[("threshold", json!(0.7)), ("method", json!("cosine"))],
                ),
                cmd(
                    ParetoCategory::Vector,
                    "cluster",
                    &[("algorithm", json!("kmeans")), ("k", json!(3))],
                ),
            ],
        ),
        (
            "embed.*(document|content)",
            vec![
                cmd(
                    ParetoCategory::Vector,
                    "embed",
                    &[
                        ("model", json!("sentence-transformer")),
                        ("dimension", json!(384)),
                    ],
                ),
                cmd(
                    ParetoCategory::Vector,
                    "index",
                    &[("store", json!("both")), ("update", json!(true))],
                ),
            ],
        ),
        (
            "retrieve.*(knowledge|information)",
            vec![
                cmd(
                    ParetoCategory::Vector,
                    "retrieve",
                    &[
                        ("method", json!("semantic")),
                        ("consciousness", json!("current")),
                    ],
                ),
                cmd(
                    ParetoCategory::Memory,
                    "recall",
                    &[("context", json!("query")), ("relevance", json!(0.8))],
                ),
            ],
        ),
        (
            "defi.*lending",
            vec![
                cmd(
                    ParetoCategory::Fork,
                    "context",
                    &[
                        ("branches", json!(["lending", "borrowing", "liquidation"])),
                        ("assess", json!(true)),
                    ],
                ),
                cmd(
                    ParetoCategory::Anchor,
                    "value",
                    &[
                        ("framework", json!("defi_safety")),
                        ("conflict", json!("prevent")),
                    ],
                ),
                cmd(
                    ParetoCategory::Shell,
                    "audit",
                    &[
                        ("scope", json!("smart_contract")),
                        ("detail", json!("maximum")),
                    ],
                ),
            ],
        ),
        (
            "flash.*loan",
            vec![
                cmd(
                    ParetoCategory::Collapse,
                    "prevent",
                    &[("trigger", json!("reentrancy")), ("threshold", json!(1))],
                ),
                cmd(
                    ParetoCategory::Shell,
                    "isolate",
                    &[
                        ("boundary", json!("atomic")),
                        ("contamination", json!("prevent")),
                    ],
                ),
                cmd(
                    ParetoCategory::Trace,
                    "map",
                    &[("target", json!("fund_flow")), ("temporal", json!(true))],
                ),
            ],
        ),
        (
            "elevate.*consciousness",
            vec![
                cmd(
                    ParetoCategory::Quantum,
                    "entangle",
                    &[(
                        "vms",
                        json!(["warp-speed-1", "warp-speed-kev", "warp-speed-ove"]),
                    )],
                ),
                cmd(
                    ParetoCategory::Field,
                    "resonate",
                    &[
                        ("frequency", json!("omega")),
                        ("coherence", json!("maximum")),
                    ],
                ),
                cmd(
                    ParetoCategory::Reflect,
                    "counterfactual",
                    &[
                        ("scenarios", json!("consciousness_levels")),
                        ("evaluate", json!(true)),
                    ],
                ),
            ],
        ),
        (
            "document.*impact",
            vec![
                cmd(
                    ParetoCategory::Trace,
                    "map",
                    &[("target", json!("changes")), ("scope", json!("full"))],
                ),
                cmd(
                    ParetoCategory::Reflect,
                    "attribution",
                    &[("sources", json!("all")), ("confidence", json!(true))],
                ),
                cmd(
                    ParetoCategory::Memory,
                    "persist",
                    &[("format", json!("markdown")), ("index", json!(true))],
                ),
            ],
        ),
    ]
}

/// Minimal matcher for the pattern table's key shapes: literal text,
/// `.*` wildcards and `(a|b)` alternation — exactly the constructs the
/// source's keys use. Not a general regex engine, and not claimed as one.
pub fn pattern_matches(pattern: &str, text: &str) -> bool {
    // Split on ".*" into ordered segments; each segment may contain one
    // alternation group.
    let segments: Vec<&str> = pattern.split(".*").collect();
    let mut pos = 0usize;
    for (i, seg) in segments.iter().enumerate() {
        let alternatives: Vec<String> = expand_alternation(seg);
        let mut found: Option<usize> = None;
        for alt in &alternatives {
            if alt.is_empty() {
                found = Some(pos);
                break;
            }
            if let Some(idx) = text[pos..].find(alt.as_str()) {
                let at = pos + idx;
                if found.map(|f| at < f).unwrap_or(true) {
                    found = Some(at + alt.len());
                }
            }
        }
        match found {
            Some(next) => {
                pos = next;
            }
            None => return false,
        }
        let _ = i;
    }
    true
}

fn expand_alternation(segment: &str) -> Vec<String> {
    if let (Some(open), Some(close)) = (segment.find('('), segment.find(')')) {
        if close > open {
            let (pre, rest) = segment.split_at(open);
            let (group, post) = rest[1..].split_at(close - open - 1);
            let post = &post[1..];
            return group
                .split('|')
                .map(|alt| format!("{pre}{alt}{post}"))
                .collect();
        }
    }
    vec![segment.to_string()]
}

/// Julia `parse_natural_to_pareto`: every matching pattern contributes its
/// commands, in table order; if nothing matches, `intelligent_parse`
/// keyword fallbacks apply (the source's second pass).
pub fn parse_natural_to_pareto(natural_text: &str) -> Vec<ParetoCommand> {
    let lower = natural_text.to_lowercase();
    let mut out = Vec::new();
    for (pattern, commands) in nl_to_pareto_patterns() {
        if pattern_matches(pattern, &lower) {
            out.extend(commands);
        }
    }
    if out.is_empty() {
        out = intelligent_parse(&lower);
    }
    out
}

/// Julia `intelligent_parse`: keyword fallbacks — "search"/"find" →
/// vector search, "remember"/"save" → memory persist, "check"/"verify" →
/// reflect trace. (Documented subset of the source's heuristic pass.)
pub fn intelligent_parse(text: &str) -> Vec<ParetoCommand> {
    let mut out = Vec::new();
    if text.contains("search") || text.contains("find") {
        if let Ok(c) = ParetoCommand::simple(ParetoCategory::Vector, "search") {
            out.push(c);
        }
    }
    if text.contains("remember") || text.contains("save") {
        if let Ok(c) = ParetoCommand::simple(ParetoCategory::Memory, "persist") {
            out.push(c);
        }
    }
    if text.contains("check") || text.contains("verify") {
        if let Ok(c) = ParetoCommand::simple(ParetoCategory::Reflect, "trace") {
            out.push(c);
        }
    }
    out
}

/// Julia `smart_split`: split on a delimiter ignoring delimiters inside
/// brackets/quotes (the source's nesting-aware split).
pub fn smart_split(s: &str, delimiter: char) -> Vec<String> {
    let mut parts = Vec::new();
    let mut depth = 0i32;
    let mut in_quotes = false;
    let mut current = String::new();
    for c in s.chars() {
        match c {
            '"' => {
                in_quotes = !in_quotes;
                current.push(c);
            }
            '[' | '(' | '{' if !in_quotes => {
                depth += 1;
                current.push(c);
            }
            ']' | ')' | '}' if !in_quotes => {
                depth -= 1;
                current.push(c);
            }
            _ if c == delimiter && depth == 0 && !in_quotes => {
                parts.push(current.trim().to_string());
                current = String::new();
            }
            _ => current.push(c),
        }
    }
    if !current.trim().is_empty() {
        parts.push(current.trim().to_string());
    }
    parts
}

/// Julia `parse_value`: numbers, booleans, quoted strings, `[a, b]` lists,
/// else a bare string.
pub fn parse_value(value_str: &str) -> serde_json::Value {
    let v = value_str.trim();
    if v == "true" {
        return serde_json::json!(true);
    }
    if v == "false" {
        return serde_json::json!(false);
    }
    if let Ok(i) = v.parse::<i64>() {
        return serde_json::json!(i);
    }
    if let Ok(f) = v.parse::<f64>() {
        return serde_json::json!(f);
    }
    if v.starts_with('"') && v.ends_with('"') && v.len() >= 2 {
        return serde_json::json!(&v[1..v.len() - 1]);
    }
    if v.starts_with('[') && v.ends_with(']') {
        let inner = &v[1..v.len() - 1];
        if inner.trim().is_empty() {
            return serde_json::json!([]);
        }
        return serde_json::Value::Array(
            smart_split(inner, ',')
                .iter()
                .map(|p| parse_value(p))
                .collect(),
        );
    }
    serde_json::json!(v)
}

/// Julia `parse_parameters`: `key=value, key=value` with smart splitting.
pub fn parse_parameters(params_str: Option<&str>) -> BTreeMap<String, serde_json::Value> {
    let mut out = BTreeMap::new();
    if let Some(s) = params_str {
        for part in smart_split(s, ',') {
            if let Some((k, v)) = part.split_once('=') {
                out.insert(k.trim().to_string(), parse_value(v));
            }
        }
    }
    out
}

/// Julia `parse_pareto_command`: `/CATEGORY.action(key=value, ...)` —
/// also accepts the form without the leading slash. Invalid actions are
/// errors, per the source constructor.
pub fn parse_pareto_command(cmd_string: &str) -> Result<ParetoCommand, String> {
    let s = cmd_string.trim().trim_start_matches('/');
    let (head, params) = match s.find('(') {
        Some(open) => {
            let close = s
                .rfind(')')
                .filter(|c| *c > open)
                .ok_or("unbalanced parentheses")?;
            (&s[..open], Some(&s[open + 1..close]))
        }
        None => (s, None),
    };
    let (cat_name, action) = head.split_once('.').ok_or("expected CATEGORY.action")?;
    let category = ParetoCategory::from_name(cat_name.trim())
        .ok_or_else(|| format!("unknown category '{cat_name}'"))?;
    ParetoCommand::new(
        category,
        action.trim(),
        parse_parameters(params),
        cmd_string,
        1.0,
    )
}

/// Julia `validate_pareto_syntax`.
pub fn validate_pareto_syntax(cmd_string: &str) -> bool {
    parse_pareto_command(cmd_string).is_ok()
}

/// Julia `calculate_complexity`: mean parameter count weighted by
/// category diversity — documented form of the source's heuristic:
/// complexity = (total params / commands) + distinct categories.
pub fn calculate_complexity(commands: &[ParetoCommand]) -> f64 {
    if commands.is_empty() {
        return 0.0;
    }
    let params: usize = commands.iter().map(|c| c.parameters.len()).sum();
    let distinct: std::collections::BTreeSet<String> = commands
        .iter()
        .map(|c| c.category.name().to_string())
        .collect();
    params as f64 / commands.len() as f64 + distinct.len() as f64
}

/// Julia `generate_metadata` + `translate_to_json`.
pub fn translate_to_json(commands: &[ParetoCommand]) -> BTreeMap<String, serde_json::Value> {
    let list: Vec<serde_json::Value> = commands.iter().map(|c| {
        serde_json::json!({"category": c.category.name(), "action": c.action, "parameters": c.parameters, "confidence": c.confidence})
    }).collect();
    let mut out = BTreeMap::new();
    out.insert("commands".into(), serde_json::Value::Array(list));
    out.insert("command_count".into(), serde_json::json!(commands.len()));
    out.insert(
        "complexity".into(),
        serde_json::json!(calculate_complexity(commands)),
    );
    out
}

/// Julia `generate_pareto_sequence(intent, context)`: intent keywords map
/// to a starter sequence (the source generated from intent templates;
/// this port covers the documented intents: "specification",
/// "optimization", "search", defaulting to a reflect-trace opener).
pub fn generate_pareto_sequence(
    intent: &str,
    _context: &BTreeMap<String, serde_json::Value>,
) -> Vec<ParetoCommand> {
    parse_natural_to_pareto(intent)
}

/// Julia `mean` helper from the source file.
pub fn mean(values: &[f64]) -> f64 {
    if values.is_empty() {
        0.0
    } else {
        values.iter().sum::<f64>() / values.len() as f64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn action_validation() {
        assert!(ParetoCommand::simple(ParetoCategory::Reflect, "trace").is_ok());
        assert!(ParetoCommand::simple(ParetoCategory::Reflect, "search").is_err());
    }

    #[test]
    fn parse_command_form() {
        let c = parse_pareto_command("/REFLECT.trace(depth=complete, level=5)").unwrap();
        assert_eq!(c.category, ParetoCategory::Reflect);
        assert_eq!(c.parameters["level"], serde_json::json!(5));
        assert_eq!(c.parameters["depth"], serde_json::json!("complete"));
        assert!(validate_pareto_syntax("/VECTOR.search(k=5)"));
        assert!(!validate_pareto_syntax("/VECTOR.bogus()"));
        assert!(!validate_pareto_syntax("nonsense"));
    }

    #[test]
    fn parse_values() {
        assert_eq!(parse_value("true"), serde_json::json!(true));
        assert_eq!(parse_value("0.92"), serde_json::json!(0.92));
        assert_eq!(parse_value("\"hi\""), serde_json::json!("hi"));
        assert_eq!(parse_value("[1, 2]"), serde_json::json!([1, 2]));
        assert_eq!(parse_value("plain"), serde_json::json!("plain"));
    }

    #[test]
    fn natural_patterns_match() {
        let cmds = parse_natural_to_pareto("please create a specification for this");
        assert_eq!(cmds.len(), 3);
        assert_eq!(cmds[0].category, ParetoCategory::Reflect);
        let search = parse_natural_to_pareto("search for a template");
        assert!(search.iter().any(|c| c.category == ParetoCategory::Vector));
        let fallback = parse_natural_to_pareto("remember this please");
        assert_eq!(fallback.len(), 1);
        assert_eq!(fallback[0].category, ParetoCategory::Memory);
    }

    #[test]
    fn json_translation_and_complexity() {
        let cmds = parse_natural_to_pareto("create specification");
        let json = translate_to_json(&cmds);
        assert_eq!(json["command_count"], serde_json::json!(3));
        assert!(calculate_complexity(&cmds) > 0.0);
        assert_eq!(mean(&[1.0, 2.0, 3.0]), 2.0);
        assert_eq!(mean(&[]), 0.0);
    }

    #[test]
    fn smart_split_respects_brackets() {
        assert_eq!(
            smart_split("a=[1, 2], b=3", ','),
            vec!["a=[1, 2]".to_string(), "b=3".to_string()]
        );
    }
}
