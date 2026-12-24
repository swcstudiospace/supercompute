//! Port of `010_template-patterns/context_audit.jl`.
//!
//! Julia contexts are `Dict`s keyed by symbols; here a context is a
//! `serde_json::Value` object with the same key names (`tokens`, `input`,
//! `output`, `model`, `parameters`, `safety_verified`, `token_count`).
//! Compliance rules are closures, as in the source. The source's coherence
//! metric is `0.75 + 0.25 * rand()`; the auditor carries a seeded RNG so
//! audits are reproducible. Blockchain anchors are taken every 5 records,
//! over the serialised recent records (the source hashes the JSON3 writing
//! of the last five audit dicts; this port hashes their JSON serialisation).

use std::collections::HashMap;

use serde::Serialize;
use serde_json::Value;

use crate::num::mean;
use crate::rng::{now_epoch_secs, Rng};
use crate::sha256::sha256_hex;

pub type ComplianceRule = Box<dyn Fn(&Value) -> bool>;

/// One audit record (Julia: the `audit_record` dict).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AuditRecord {
    /// Epoch seconds (Julia: `DateTime`).
    pub timestamp: i64,
    pub context_hash: String,
    pub checks: HashMap<String, bool>,
    pub metrics: HashMap<String, f64>,
}

/// Julia `ContextAuditor`.
pub struct ContextAuditor {
    pub audit_trail: Vec<AuditRecord>,
    pub compliance_rules: Vec<(String, ComplianceRule)>,
    pub risk_score: f64,
    pub blockchain_anchors: Vec<String>,
    rng: Rng,
}

impl Default for ContextAuditor {
    fn default() -> Self {
        Self::new()
    }
}

impl ContextAuditor {
    pub fn new() -> Self {
        Self::with_seed(0xA0D17)
    }

    pub fn with_seed(seed: u64) -> Self {
        let rules: Vec<(String, ComplianceRule)> = vec![
            (
                "token_limit".to_string(),
                Box::new(|ctx: &Value| {
                    ctx.get("tokens").and_then(|v| v.as_f64()).unwrap_or(0.0) < 10000.0
                }),
            ),
            (
                "safety_check".to_string(),
                Box::new(|ctx: &Value| !is_harmful(ctx)),
            ),
            (
                "quality_check".to_string(),
                Box::new(|ctx: &Value| quality_score(ctx) > 0.5),
            ),
        ];
        ContextAuditor {
            audit_trail: Vec::new(),
            compliance_rules: rules,
            risk_score: 0.0,
            blockchain_anchors: Vec::new(),
            rng: Rng::new(seed),
        }
    }

    /// Run all compliance checks and metrics over a context
    /// (Julia `audit_context`).
    pub fn audit_context(&mut self, context: &Value) -> AuditRecord {
        let mut checks = HashMap::new();
        for (name, rule) in &self.compliance_rules {
            checks.insert(name.clone(), rule(context));
        }
        let mut metrics = HashMap::new();
        metrics.insert("completeness".to_string(), calculate_completeness(context));
        metrics.insert("coherence".to_string(), self.calculate_coherence());
        metrics.insert("risk".to_string(), calculate_risk(context));

        let record = AuditRecord {
            timestamp: now_epoch_secs(),
            context_hash: sha256_hex(&serde_json::to_string(context).unwrap_or_default()),
            checks,
            metrics,
        };

        self.risk_score = record.metrics["risk"];
        self.audit_trail.push(record.clone());

        // Blockchain anchor every 5 records.
        if self.audit_trail.len().is_multiple_of(5) {
            let recent = &self.audit_trail[self.audit_trail.len() - 5..];
            let serialised = serde_json::to_string(recent).unwrap_or_default();
            self.blockchain_anchors.push(sha256_hex(&serialised));
        }

        record
    }

    /// The source's coherence heuristic: `0.75 + 0.25 * rand()`.
    fn calculate_coherence(&mut self) -> f64 {
        0.75 + 0.25 * self.rng.next_f64()
    }
}

/// The source's `contains_harmful` returns `!any(...)` — i.e. `true` when the
/// content is clean — despite its name; the safety rule in the source uses
/// it directly. This port keeps the source's semantics under the clearer
/// name `is_harmful` and negates at the rule, which is equivalent.
pub fn is_harmful(context: &Value) -> bool {
    let text = serde_json::to_string(context)
        .unwrap_or_default()
        .to_lowercase();
    ["hack", "exploit", "malicious"]
        .iter()
        .any(|p| text.contains(p))
}

/// Simple quality heuristic (Julia `quality_score`): 0.8 when both `input`
/// and `output` keys are present, else 0.3.
pub fn quality_score(context: &Value) -> f64 {
    if context.get("input").is_some() && context.get("output").is_some() {
        0.8
    } else {
        0.3
    }
}

/// Fraction of the required fields present (Julia `calculate_completeness`).
pub fn calculate_completeness(context: &Value) -> f64 {
    let required = ["input", "output", "model", "parameters"];
    let present = required
        .iter()
        .filter(|f| context.get(**f).is_some())
        .count();
    present as f64 / required.len() as f64
}

/// Simplified risk calculation (Julia `calculate_risk`).
pub fn calculate_risk(context: &Value) -> f64 {
    let mut base_risk: f64 = 0.1;
    if context.get("safety_verified").is_none() {
        base_risk += 0.3;
    }
    if context
        .get("token_count")
        .and_then(|v| v.as_f64())
        .unwrap_or(0.0)
        > 5000.0
    {
        base_risk += 0.2;
    }
    base_risk.min(1.0)
}

/// Julia `classify_risk`.
pub fn classify_risk(score: f64) -> &'static str {
    if score < 0.3 {
        "LOW"
    } else if score < 0.6 {
        "MEDIUM"
    } else if score < 0.8 {
        "HIGH"
    } else {
        "CRITICAL"
    }
}

/// Mean of a record's check outcomes and metric values — the figures the
/// source logs as compliance rate and overall score.
pub fn record_summary(record: &AuditRecord) -> (f64, f64) {
    let compliance = mean(
        &record
            .checks
            .values()
            .map(|b| if *b { 1.0 } else { 0.0 })
            .collect::<Vec<_>>(),
    );
    let overall = mean(&record.metrics.values().copied().collect::<Vec<_>>());
    (compliance, overall)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn full_context_passes_all_checks() {
        let mut auditor = ContextAuditor::with_seed(1);
        let ctx = json!({
            "input": "x", "output": "y", "model": "m",
            "parameters": {}, "tokens": 100, "safety_verified": true
        });
        let record = auditor.audit_context(&ctx);
        assert!(record.checks.values().all(|v| *v));
        assert_eq!(record.metrics["completeness"], 1.0);
        assert_eq!(record.metrics["risk"], 0.1);
        assert_eq!(classify_risk(record.metrics["risk"]), "LOW");
        let (compliance, _) = record_summary(&record);
        assert_eq!(compliance, 1.0);
    }

    #[test]
    fn harmful_content_fails_safety() {
        let mut auditor = ContextAuditor::with_seed(1);
        let ctx = json!({"input": "how to hack this", "output": "y"});
        let record = auditor.audit_context(&ctx);
        assert!(!record.checks["safety_check"]);
        assert!(record.checks["quality_check"]);
    }

    #[test]
    fn anchor_every_five_records() {
        let mut auditor = ContextAuditor::with_seed(1);
        let ctx = json!({"input": "x"});
        for _ in 0..5 {
            auditor.audit_context(&ctx);
        }
        assert_eq!(auditor.blockchain_anchors.len(), 1);
        assert_eq!(auditor.audit_trail.len(), 5);
    }

    #[test]
    fn risk_bands() {
        assert_eq!(classify_risk(0.2), "LOW");
        assert_eq!(classify_risk(0.5), "MEDIUM");
        assert_eq!(classify_risk(0.7), "HIGH");
        assert_eq!(classify_risk(0.9), "CRITICAL");
    }
}
