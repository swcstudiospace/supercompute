//! Port of `010_function-patterns/commands/shared/enterprise_utils.jl`
//! (module `EnterpriseUtils`).
//!
//! Logging/audit, security context validation, input sanitisation,
//! compliance validation and performance monitoring for the SDLC
//! command system.
//!
//! Substitutions and source notes:
//! - The source's log/alert destinations are mocks (they `@info` the
//!   event); the port records flushed batches in-memory on the
//!   [`Logger`] / counts on the [`PerformanceMonitor`] rather than
//!   logging.
//! - `encrypt_audit_event` is the identity in the source ("In
//!   production, encrypt sensitive fields"); ported as the identity,
//!   labelled. [`encrypt_sensitive_data`] is the source's real XOR
//!   scheme, ported exactly (it is not production cryptography, as the
//!   source itself notes).
//! - The SOX / HIPAA / PCI-DSS / general validators are fixed-result
//!   mocks in the source and are ported as defined; the GDPR validator
//!   is the source's real rule set.
//! - `monitor_performance`'s sampling draw uses a seeded RNG carried
//!   by the monitor (the source used the global `rand()`).
//! - The source exports `validate_permissions` and `generate_alerts`
//!   without defining them; they are not ported.
//! - The compliance cache is interior-mutable (`RefCell`) because the
//!   source's validator is immutable-by-default in Julia yet mutates
//!   its cache Dict.

use std::cell::RefCell;
use std::collections::HashMap;

use serde_json::{json, Value};

use qr_etd_core::rng::{now_epoch_secs, Rng};
use qr_etd_core::sha256::sha256_hex;

use crate::sdlc_types::ComplianceCheck;

/// Julia `AuditEvent`.
#[derive(Debug, Clone, PartialEq)]
pub struct AuditEvent {
    pub event_id: String,
    /// Epoch seconds (Julia: `DateTime`).
    pub timestamp: i64,
    pub event_type: String,
    pub user_id: String,
    pub team_id: String,
    pub resource: String,
    pub action: String,
    pub result: String,
    pub ip_address: String,
    pub user_agent: String,
    pub session_id: String,
    pub compliance_tags: Vec<String>,
    pub sensitivity_level: String,
    pub data_classification: Vec<String>,
    pub retention_period: i64,
    pub metadata: HashMap<String, Value>,
}

/// Required fields for [`Logger::log_audit_event`].
#[derive(Debug, Clone, Copy)]
pub struct AuditRecord<'a> {
    pub event_type: &'a str,
    pub user_id: &'a str,
    pub team_id: &'a str,
    pub resource: &'a str,
    pub action: &'a str,
    pub result: &'a str,
}

/// Optional fields for [`Logger::log_audit_event`] (Julia: kwargs).
#[derive(Debug, Clone, Default)]
pub struct AuditEventOptions {
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub session_id: Option<String>,
    pub compliance_tags: Vec<String>,
    pub sensitivity_level: Option<String>,
    pub data_classification: Vec<String>,
    pub metadata: HashMap<String, Value>,
}

/// Julia `Logger` — enterprise audit logging with batching.
/// `flushed_batches` stands in for the source's destination sends
/// (which only log).
#[derive(Debug)]
pub struct Logger {
    pub logger_id: String,
    pub log_level: String,
    pub output_destinations: Vec<String>,
    pub audit_mode: bool,
    pub encryption_enabled: bool,
    pub retention_days: i64,
    pub batch_size: usize,
    pub flush_interval_seconds: i64,
    pub current_batch: Vec<AuditEvent>,
    pub last_flush: i64,
    /// Batches flushed so far (destination-send stand-in).
    pub flushed_batches: Vec<Vec<AuditEvent>>,
    rng: Rng,
}

impl Logger {
    /// Julia `Logger(logger_id="default"; log_level="info",
    /// audit_mode=true, encryption_enabled=true, retention_days=2555)`.
    pub fn new(logger_id: &str) -> Self {
        Logger {
            logger_id: logger_id.to_string(),
            log_level: "info".into(),
            output_destinations: vec!["console".into(), "file".into()],
            audit_mode: true,
            encryption_enabled: true,
            retention_days: 2555,
            batch_size: 100,
            flush_interval_seconds: 30,
            current_batch: Vec::new(),
            last_flush: now_epoch_secs(),
            flushed_batches: Vec::new(),
            rng: Rng::from_time(),
        }
    }

    /// Julia `log_audit_event` — build the event, batch it, flush when
    /// the batch is full or the flush interval has passed, and return
    /// the event id.
    pub fn log_audit_event(
        &mut self,
        record: AuditRecord<'_>,
        options: AuditEventOptions,
    ) -> String {
        let event_id = format!("audit_{}", self.rng.rand_string(12));
        let sensitivity_level = options
            .sensitivity_level
            .clone()
            .unwrap_or_else(|| "internal".to_string());
        let retention_period =
            calculate_retention_period(&sensitivity_level, &options.compliance_tags);
        let event = AuditEvent {
            event_id: event_id.clone(),
            timestamp: now_epoch_secs(),
            event_type: record.event_type.to_string(),
            user_id: record.user_id.to_string(),
            team_id: record.team_id.to_string(),
            resource: record.resource.to_string(),
            action: record.action.to_string(),
            result: record.result.to_string(),
            ip_address: options.ip_address.unwrap_or_else(|| "127.0.0.1".into()),
            user_agent: options.user_agent.unwrap_or_else(|| "System".into()),
            session_id: options
                .session_id
                .unwrap_or_else(|| "system_session".into()),
            compliance_tags: options.compliance_tags,
            sensitivity_level,
            data_classification: options.data_classification,
            retention_period,
            metadata: options.metadata,
        };
        self.current_batch.push(event);
        if self.current_batch.len() >= self.batch_size
            || now_epoch_secs() - self.last_flush > self.flush_interval_seconds
        {
            self.flush_audit_batch();
        }
        event_id
    }

    /// Julia `flush_audit_batch` — process (encrypt, per the source's
    /// identity mock) and dispatch the batch, then clear it.
    pub fn flush_audit_batch(&mut self) {
        if self.current_batch.is_empty() {
            return;
        }
        let processed: Vec<AuditEvent> = self
            .current_batch
            .drain(..)
            .map(|e| {
                if self.encryption_enabled {
                    encrypt_audit_event(e)
                } else {
                    e
                }
            })
            .collect();
        self.flushed_batches.push(processed);
        self.last_flush = now_epoch_secs();
    }
}

/// Julia `encrypt_audit_event` — the source's mock returns the event
/// unchanged; ported as defined.
pub fn encrypt_audit_event(event: AuditEvent) -> AuditEvent {
    event
}

/// Julia `SecurityContext`.
#[derive(Debug, Clone, PartialEq)]
pub struct SecurityContext {
    pub user_id: String,
    pub session_id: String,
    pub roles: Vec<String>,
    pub permissions: Vec<String>,
    pub security_clearance: String,
    pub mfa_verified: bool,
    pub ip_address: String,
    /// Epoch seconds.
    pub session_expires_at: i64,
    pub last_activity: i64,
    pub failed_attempts: i64,
    pub account_locked: bool,
    pub compliance_attributes: HashMap<String, String>,
}

/// Clearance ordering (Julia: the `clearance_levels` Dict; unknown
/// levels default per the call sites below).
pub fn clearance_level(level: &str) -> i64 {
    match level {
        "public" => 0,
        "internal" => 1,
        "confidential" => 2,
        "secret" => 3,
        _ => -1,
    }
}

/// Julia `validate_security_context` — locked account, expired
/// session, MFA for confidential/secret resources, permission
/// membership and clearance ordering, in the source's order.
pub fn validate_security_context(
    context: &SecurityContext,
    required_permission: &str,
    resource_sensitivity: &str,
) -> bool {
    if context.account_locked {
        return false;
    }
    if context.session_expires_at < now_epoch_secs() {
        return false;
    }
    if (resource_sensitivity == "confidential" || resource_sensitivity == "secret")
        && !context.mfa_verified
    {
        return false;
    }
    if !context.permissions.iter().any(|p| p == required_permission) {
        return false;
    }
    // Source defaults: user level defaults to 0, required to 1.
    let user_level = match clearance_level(&context.security_clearance) {
        -1 => 0,
        v => v,
    };
    let required_level = match clearance_level(resource_sensitivity) {
        -1 => 1,
        v => v,
    };
    user_level >= required_level
}

fn remove_all_case_insensitive(haystack: &str, needle: &str) -> String {
    let lower_h = haystack.to_lowercase();
    let lower_n = needle.to_lowercase();
    let mut out = String::with_capacity(haystack.len());
    let hchars: Vec<char> = haystack.chars().collect();
    let lchars: Vec<char> = lower_h.chars().collect();
    let nchars: Vec<char> = lower_n.chars().collect();
    let mut i = 0;
    while i < hchars.len() {
        if i + nchars.len() <= lchars.len() && lchars[i..i + nchars.len()] == nchars[..] {
            i += nchars.len();
        } else {
            out.push(hchars[i]);
            i += 1;
        }
    }
    out
}

fn remove_html_tags(s: &str) -> String {
    // Julia: replace(r"<[^>]*>", "").
    let mut out = String::with_capacity(s.len());
    let mut in_tag = false;
    for c in s.chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ => {
                if !in_tag {
                    out.push(c)
                }
            }
        }
    }
    out
}

fn remove_event_handlers(s: &str) -> String {
    // Julia: replace(r"on\w+=", "").
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == 'o' && i + 1 < chars.len() && chars[i + 1] == 'n' {
            let mut j = i + 2;
            while j < chars.len() && (chars[j].is_alphanumeric() || chars[j] == '_') {
                j += 1;
            }
            if j > i + 2 && j < chars.len() && chars[j] == '=' {
                i = j + 1;
                continue;
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

/// Julia `sanitize_input` — per-type injection prevention plus the
/// general cleanup (strip, control-character removal, length cap).
/// The source's regex replacements are hand-implemented with the same
/// match semantics.
pub fn sanitize_input(input: &str, input_type: &str) -> String {
    let mut sanitized = input.to_string();
    match input_type {
        "sql" => {
            sanitized = sanitized
                .chars()
                .filter(|c| !matches!(c, '\'' | '"' | '\\' | ';'))
                .collect();
            for kw in [
                "union", "select", "insert", "update", "delete", "drop", "exec", "script",
            ] {
                sanitized = remove_all_case_insensitive(&sanitized, kw);
            }
        }
        "html" => {
            sanitized = remove_html_tags(&sanitized);
            sanitized = sanitized.replace("javascript:", "");
            sanitized = remove_event_handlers(&sanitized);
        }
        "command" => {
            sanitized = sanitized
                .chars()
                .filter(|c| !matches!(c, ';' | '&' | '|' | '`' | '$' | '(' | ')'))
                .collect();
            for kw in ["rm", "del", "format", "fdisk"] {
                sanitized = remove_all_case_insensitive(&sanitized, kw);
            }
        }
        "path" => {
            sanitized = sanitized.replace("..", "");
            sanitized = sanitized
                .chars()
                .filter(|c| !matches!(c, '<' | '>' | ':' | '"' | '|' | '?' | '*'))
                .collect();
        }
        _ => {}
    }
    sanitized = sanitized.trim().to_string();
    sanitized = sanitized
        .chars()
        .filter(|c| !('\u{0}'..='\u{1f}').contains(c) && *c != '\u{7f}')
        .collect();
    let max_length = match input_type {
        "sql" => 500,
        "html" => 2000,
        "command" => 200,
        "path" => 260,
        _ => 1000,
    };
    sanitized.chars().take(max_length).collect()
}

/// Julia `ComplianceValidator`. The source's `validation_rules`
/// (regulation → rule functions) is never populated or read by
/// `check_compliance`, which dispatches on the regulation name; rule
/// names are stored here for parity.
#[derive(Debug)]
pub struct ComplianceValidator {
    pub validator_id: String,
    pub supported_regulations: Vec<String>,
    pub validation_rules: HashMap<String, Vec<String>>,
    pub compliance_cache: RefCell<HashMap<String, (bool, i64)>>,
    pub cache_ttl_hours: i64,
}

impl ComplianceValidator {
    /// Julia `ComplianceValidator(validator_id="default")`.
    pub fn new(validator_id: &str) -> Self {
        ComplianceValidator {
            validator_id: validator_id.to_string(),
            supported_regulations: ["GDPR", "SOX", "HIPAA", "PCI-DSS", "SOC2", "ISO27001"]
                .iter()
                .map(|s| s.to_string())
                .collect(),
            validation_rules: HashMap::new(),
            compliance_cache: RefCell::new(HashMap::new()),
            cache_ttl_hours: 24,
        }
    }

    /// Julia `check_compliance` — cache-first (24h TTL), then the
    /// per-regulation validator.
    pub fn check_compliance(
        &self,
        regulation: &str,
        data: &HashMap<String, Value>,
        context: &SecurityContext,
    ) -> ComplianceCheck {
        let cache_key = format!(
            "{regulation}_{}",
            sha256_hex(
                &Value::Object(
                    data.iter()
                        .map(|(k, v)| (k.clone(), v.clone()))
                        .collect::<serde_json::Map<String, Value>>()
                )
                .to_string()
            )
        );
        if let Some((cached_result, cached_time)) =
            self.compliance_cache.borrow().get(&cache_key).cloned()
        {
            if now_epoch_secs() - cached_time < self.cache_ttl_hours * 3600 {
                return create_cached_compliance_check(regulation, cached_result, cached_time);
            }
        }
        let result = match regulation {
            "GDPR" => validate_gdpr_compliance(data, context),
            "SOX" => validate_sox_compliance(data, context),
            "HIPAA" => validate_hipaa_compliance(data, context),
            "PCI-DSS" => validate_pci_compliance(data, context),
            _ => validate_general_compliance(regulation, data, context),
        };
        self.compliance_cache
            .borrow_mut()
            .insert(cache_key, (result.status == "compliant", now_epoch_secs()));
        result
    }
}

fn audit_entry(status: &str, validator: &str) -> Value {
    json!({"timestamp": now_epoch_secs(), "status": status, "validator": validator})
}

/// Julia `validate_gdpr_compliance` — the source's real GDPR rule set.
pub fn validate_gdpr_compliance(
    data: &HashMap<String, Value>,
    _context: &SecurityContext,
) -> ComplianceCheck {
    let mut violations: Vec<String> = Vec::new();
    let mut evidence: Vec<String> = Vec::new();
    let is_true = |k: &str| data.get(k).and_then(|v| v.as_bool()).unwrap_or(false);

    if is_true("personal_data") {
        if !data.contains_key("legal_basis") {
            violations.push("No legal basis specified for personal data processing".into());
        }
        if !is_true("data_subject_consent") {
            violations.push("No valid consent from data subject".into());
        }
        if !data.contains_key("purpose_limitation") {
            violations.push("Purpose limitation not specified".into());
        }
        evidence.push("Personal data processing detected".into());
    }

    match data.get("retention_period").and_then(|v| v.as_f64()) {
        Some(days) if days > 2555.0 => {
            violations.push("Data retention period exceeds reasonable limits".into())
        }
        _ => evidence.push("Data retention within acceptable limits".into()),
    }

    if let Some(level) = data.get("sensitivity_level").and_then(|v| v.as_str()) {
        if level == "confidential" || level == "secret" {
            if !is_true("encrypted") {
                violations.push("Sensitive personal data not encrypted".into());
            } else {
                evidence.push("Sensitive data properly encrypted".into());
            }
        }
    }

    let status = if violations.is_empty() {
        "compliant"
    } else {
        "non_compliant"
    };
    let remediation_actions = if !violations.is_empty() {
        [
            "Obtain proper consent",
            "Implement encryption",
            "Define legal basis",
            "Set retention limits",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect()
    } else {
        Vec::new()
    };
    let due_date = data.get("compliance_deadline").and_then(|v| v.as_i64());
    ComplianceCheck {
        regulation: "GDPR".into(),
        requirement: "General Data Protection Regulation".into(),
        status: status.into(),
        evidence,
        remediation_actions,
        severity: if violations.is_empty() { "low" } else { "high" }.into(),
        due_date,
        responsible_team: data
            .get("responsible_team")
            .and_then(|v| v.as_str())
            .unwrap_or("Data Protection Team")
            .to_string(),
        audit_trail: vec![audit_entry(status, "EnterpriseUtils")],
    }
}

/// Julia `create_cached_compliance_check`.
pub fn create_cached_compliance_check(
    regulation: &str,
    compliant: bool,
    timestamp: i64,
) -> ComplianceCheck {
    let status = if compliant {
        "compliant"
    } else {
        "non_compliant"
    };
    ComplianceCheck {
        regulation: regulation.to_string(),
        requirement: "Cached compliance result".into(),
        status: status.into(),
        evidence: vec![format!("Cached result from {timestamp}")],
        remediation_actions: vec![],
        severity: "low".into(),
        due_date: None,
        responsible_team: "Compliance Team".into(),
        audit_trail: vec![json!({"timestamp": timestamp, "status": status, "source": "cache"})],
    }
}

/// Julia `validate_sox_compliance` — the source's fixed-result mock,
/// ported as defined.
pub fn validate_sox_compliance(
    _data: &HashMap<String, Value>,
    _ctx: &SecurityContext,
) -> ComplianceCheck {
    ComplianceCheck {
        regulation: "SOX".into(),
        requirement: "Sarbanes-Oxley Act".into(),
        status: "compliant".into(),
        evidence: vec!["Financial controls verified".into()],
        remediation_actions: vec![],
        severity: "low".into(),
        due_date: None,
        responsible_team: "Finance Team".into(),
        audit_trail: vec![json!({"timestamp": now_epoch_secs(), "status": "compliant"})],
    }
}

/// Julia `validate_hipaa_compliance` — the source's fixed-result
/// mock, ported as defined.
pub fn validate_hipaa_compliance(
    _data: &HashMap<String, Value>,
    _ctx: &SecurityContext,
) -> ComplianceCheck {
    ComplianceCheck {
        regulation: "HIPAA".into(),
        requirement: "Health Insurance Portability and Accountability Act".into(),
        status: "compliant".into(),
        evidence: vec!["PHI protection verified".into()],
        remediation_actions: vec![],
        severity: "low".into(),
        due_date: None,
        responsible_team: "Healthcare IT".into(),
        audit_trail: vec![json!({"timestamp": now_epoch_secs(), "status": "compliant"})],
    }
}

/// Julia `validate_pci_compliance` — the source's fixed-result mock,
/// ported as defined.
pub fn validate_pci_compliance(
    _data: &HashMap<String, Value>,
    _ctx: &SecurityContext,
) -> ComplianceCheck {
    ComplianceCheck {
        regulation: "PCI-DSS".into(),
        requirement: "Payment Card Industry Data Security Standard".into(),
        status: "compliant".into(),
        evidence: vec!["Payment data security verified".into()],
        remediation_actions: vec![],
        severity: "low".into(),
        due_date: None,
        responsible_team: "Security Team".into(),
        audit_trail: vec![json!({"timestamp": now_epoch_secs(), "status": "compliant"})],
    }
}

/// Julia `validate_general_compliance` — the source's fixed-result
/// mock, ported as defined.
pub fn validate_general_compliance(
    regulation: &str,
    _data: &HashMap<String, Value>,
    _ctx: &SecurityContext,
) -> ComplianceCheck {
    ComplianceCheck {
        regulation: regulation.to_string(),
        requirement: "General compliance check".into(),
        status: "compliant".into(),
        evidence: vec!["Basic compliance requirements met".into()],
        remediation_actions: vec![],
        severity: "low".into(),
        due_date: None,
        responsible_team: "Compliance Team".into(),
        audit_trail: vec![json!({"timestamp": now_epoch_secs(), "status": "compliant"})],
    }
}

/// One buffered performance metric (Julia: the metric Dicts).
#[derive(Debug, Clone, PartialEq)]
pub struct PerformanceMetric {
    pub timestamp: i64,
    pub command_name: String,
    pub execution_time: f64,
    pub success: bool,
    pub error_rate: f64,
    pub metadata: HashMap<String, Value>,
}

/// A generated SLA alert (Julia: `generate_sla_alert` builds and
/// "sends" the message; the port returns it).
#[derive(Debug, Clone, PartialEq)]
pub struct SlaAlert {
    pub alert_id: String,
    pub command_name: String,
    pub violations: Vec<String>,
    pub message: String,
}

/// Julia `PerformanceMonitor`.
#[derive(Debug)]
pub struct PerformanceMonitor {
    pub monitor_id: String,
    pub metrics_buffer: Vec<PerformanceMetric>,
    pub sla_thresholds: HashMap<String, f64>,
    pub alert_channels: Vec<String>,
    pub sampling_rate: f64,
    pub buffer_size: usize,
    pub flush_interval_seconds: i64,
    pub last_flush: i64,
    pub performance_baselines: HashMap<String, f64>,
    /// Alerts generated so far (the source sends them to channels).
    pub alerts: Vec<SlaAlert>,
    rng: Rng,
}

impl PerformanceMonitor {
    /// Julia `PerformanceMonitor(monitor_id="default")`.
    pub fn new(monitor_id: &str) -> Self {
        PerformanceMonitor {
            monitor_id: monitor_id.to_string(),
            metrics_buffer: Vec::new(),
            sla_thresholds: HashMap::from([
                ("response_time_p95".into(), 2.0),
                ("error_rate".into(), 0.01),
                ("availability".into(), 0.999),
            ]),
            alert_channels: ["slack", "email", "pagerduty"]
                .iter()
                .map(|s| s.to_string())
                .collect(),
            sampling_rate: 0.1,
            buffer_size: 1000,
            flush_interval_seconds: 60,
            last_flush: now_epoch_secs(),
            performance_baselines: HashMap::new(),
            alerts: Vec::new(),
            rng: Rng::from_time(),
        }
    }

    /// Julia `monitor_performance` — sample, buffer, check SLA
    /// violations, flush when needed. Returns the source's status
    /// strings: `"skipped_sampling"`, `"no_violations"`, or an alert
    /// id.
    pub fn monitor_performance(
        &mut self,
        command_name: &str,
        execution_time: f64,
        success: bool,
        metadata: HashMap<String, Value>,
    ) -> String {
        if self.rng.next_f64() > self.sampling_rate {
            return "skipped_sampling".to_string();
        }
        let metric = PerformanceMetric {
            timestamp: now_epoch_secs(),
            command_name: command_name.to_string(),
            execution_time,
            success,
            error_rate: if success { 0.0 } else { 1.0 },
            metadata,
        };
        self.metrics_buffer.push(metric.clone());
        let alert_id = self.check_sla_violations(&metric);
        if self.metrics_buffer.len() >= self.buffer_size
            || now_epoch_secs() - self.last_flush > self.flush_interval_seconds
        {
            self.flush_performance_metrics();
        }
        alert_id
    }

    /// Julia `check_sla_violations`.
    pub fn check_sla_violations(&mut self, metric: &PerformanceMetric) -> String {
        let mut violations = Vec::new();
        let rt_threshold = self
            .sla_thresholds
            .get("response_time_p95")
            .copied()
            .unwrap_or(2.0);
        if metric.execution_time > rt_threshold {
            violations.push(format!(
                "Response time SLA violation: {}s > {}s",
                metric.execution_time, rt_threshold
            ));
        }
        if !metric.success {
            let error_rate = self.calculate_recent_error_rate(&metric.command_name);
            let er_threshold = self
                .sla_thresholds
                .get("error_rate")
                .copied()
                .unwrap_or(0.01);
            if error_rate > er_threshold {
                violations.push(format!(
                    "Error rate SLA violation: {:.2}% > {}%",
                    error_rate * 100.0,
                    er_threshold * 100.0
                ));
            }
        }
        if !violations.is_empty() {
            return self.generate_sla_alert(&metric.command_name, violations);
        }
        "no_violations".to_string()
    }

    /// Julia `generate_sla_alert`.
    pub fn generate_sla_alert(&mut self, command_name: &str, violations: Vec<String>) -> String {
        let alert_id = format!("alert_{}", self.rng.rand_string(8));
        let message = format!(
            "SLA VIOLATION ALERT\n==================\nCommand: {command_name}\nAlert ID: {alert_id}\nTimestamp: {}\n\nViolations:\n{}\n\nPlease investigate immediately.\n",
            now_epoch_secs(),
            violations.join("\n")
        );
        self.alerts.push(SlaAlert {
            alert_id: alert_id.clone(),
            command_name: command_name.to_string(),
            violations,
            message,
        });
        alert_id
    }

    /// Julia `calculate_recent_error_rate` — over the last 100 buffer
    /// entries (the source slices the buffer's tail, then filters by
    /// command).
    pub fn calculate_recent_error_rate(&self, command_name: &str) -> f64 {
        let start = self.metrics_buffer.len().saturating_sub(100);
        let command_metrics: Vec<&PerformanceMetric> = self.metrics_buffer[start..]
            .iter()
            .filter(|m| m.command_name == command_name)
            .collect();
        if command_metrics.is_empty() {
            return 0.0;
        }
        let error_count = command_metrics.iter().filter(|m| !m.success).count();
        error_count as f64 / command_metrics.len() as f64
    }

    /// Julia `flush_performance_metrics` — the source clears the
    /// buffer after "sending" it; the port returns the flushed count.
    pub fn flush_performance_metrics(&mut self) -> usize {
        let count = self.metrics_buffer.len();
        self.metrics_buffer.clear();
        self.last_flush = now_epoch_secs();
        count
    }

    /// Julia `calculate_sla_metrics` — windowed SLA aggregates. The
    /// source's `quantile` is linear interpolation over the sorted
    /// sample (Statistics.jl's default).
    pub fn calculate_sla_metrics(&self, time_window_hours: i64) -> HashMap<String, f64> {
        let cutoff = now_epoch_secs() - time_window_hours * 3600;
        let recent: Vec<&PerformanceMetric> = self
            .metrics_buffer
            .iter()
            .filter(|m| m.timestamp >= cutoff)
            .collect();
        if recent.is_empty() {
            return HashMap::new();
        }
        let mut response_times: Vec<f64> = recent.iter().map(|m| m.execution_time).collect();
        let success_count = recent.iter().filter(|m| m.success).count() as f64;
        let total_count = recent.len() as f64;
        let avg = response_times.iter().sum::<f64>() / total_count;
        response_times.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        HashMap::from([
            ("avg_response_time".into(), avg),
            (
                "p95_response_time".into(),
                quantile_sorted(&response_times, 0.95),
            ),
            (
                "p99_response_time".into(),
                quantile_sorted(&response_times, 0.99),
            ),
            ("success_rate".into(), success_count / total_count),
            (
                "error_rate".into(),
                (total_count - success_count) / total_count,
            ),
            ("availability".into(), success_count / total_count),
            ("throughput".into(), total_count / time_window_hours as f64),
            ("total_requests".into(), total_count),
        ])
    }
}

/// Linear-interpolation quantile over a sorted sample
/// (Statistics.jl's default method).
pub fn quantile_sorted(sorted: &[f64], q: f64) -> f64 {
    if sorted.is_empty() {
        return f64::NAN;
    }
    if sorted.len() == 1 {
        return sorted[0];
    }
    let pos = q * (sorted.len() - 1) as f64;
    let lo = pos.floor() as usize;
    let hi = (lo + 1).min(sorted.len() - 1);
    let frac = pos - lo as f64;
    sorted[lo] * (1.0 - frac) + sorted[hi] * frac
}

/// Julia `encrypt_sensitive_data` — the source's XOR scheme rendered
/// as hex (its own comment: "use proper encryption in production").
pub fn encrypt_sensitive_data(data: &str, key: &str) -> String {
    let key_bytes = key.as_bytes();
    data.bytes()
        .enumerate()
        .map(|(i, b)| format!("{:02x}", b ^ key_bytes[i % key_bytes.len()]))
        .collect()
}

/// Julia `calculate_retention_period` — base retention by sensitivity,
/// extended by compliance tags.
pub fn calculate_retention_period(sensitivity_level: &str, compliance_tags: &[String]) -> i64 {
    let mut base_days = match sensitivity_level {
        "public" => 365,
        "internal" => 1095,
        "confidential" => 2555,
        "restricted" => 3650,
        _ => 1095,
    };
    for tag in compliance_tags {
        match tag.as_str() {
            "SOX" | "SEC" => base_days = base_days.max(2555),
            "HIPAA" | "FDA" => base_days = base_days.max(2190),
            "GDPR" => base_days = base_days.max(1095),
            _ => {}
        }
    }
    base_days
}

#[cfg(test)]
mod tests {
    use super::*;

    fn context() -> SecurityContext {
        SecurityContext {
            user_id: "u1".into(),
            session_id: "s1".into(),
            roles: vec!["admin".into()],
            permissions: vec!["read".into(), "write".into()],
            security_clearance: "confidential".into(),
            mfa_verified: true,
            ip_address: "127.0.0.1".into(),
            session_expires_at: now_epoch_secs() + 3600,
            last_activity: now_epoch_secs(),
            failed_attempts: 0,
            account_locked: false,
            compliance_attributes: HashMap::new(),
        }
    }

    #[test]
    fn security_context_validation_paths() {
        let ctx = context();
        assert!(validate_security_context(&ctx, "read", "internal"));
        assert!(validate_security_context(&ctx, "read", "confidential"));
        // Missing permission.
        assert!(!validate_security_context(&ctx, "delete", "internal"));
        // Secret exceeds confidential clearance.
        assert!(!validate_security_context(&ctx, "read", "secret"));
        let mut locked = context();
        locked.account_locked = true;
        assert!(!validate_security_context(&locked, "read", "public"));
        let mut expired = context();
        expired.session_expires_at = now_epoch_secs() - 1;
        assert!(!validate_security_context(&expired, "read", "public"));
        let mut no_mfa = context();
        no_mfa.mfa_verified = false;
        assert!(!validate_security_context(&no_mfa, "read", "confidential"));
        assert!(validate_security_context(&no_mfa, "read", "internal"));
    }

    #[test]
    fn sanitize_sql() {
        let out = sanitize_input("name'; DROP TABLE users; --", "sql");
        assert!(!out.contains('\''));
        assert!(!out.contains(';'));
        assert!(!out.to_lowercase().contains("drop"));
        // Keyword removal is case-insensitive and substring-based.
        assert_eq!(sanitize_input("SeLeCt * from t", "sql"), "* from t");
    }

    #[test]
    fn sanitize_html_command_path() {
        assert_eq!(sanitize_input("<b onclick=\"x()\">hi</b>", "html"), "hi");
        // ';' stripped, then the "rm" keyword removed (case-insensitive).
        assert_eq!(sanitize_input("ls; rm -rf /", "command"), "ls  -rf /");
        let cmd = sanitize_input("echo $(whoami) && ls", "command");
        assert!(!cmd.contains('$') && !cmd.contains('(') && !cmd.contains('&'));
        // ".." sequences and <> stripped from paths.
        assert_eq!(
            sanitize_input("..\\..\\etc<passwd>", "path"),
            "\\\\etcpasswd"
        );
    }

    #[test]
    fn sanitize_general_limits_and_control_chars() {
        let long = "a".repeat(1500);
        assert_eq!(sanitize_input(&long, "general").len(), 1000);
        assert_eq!(sanitize_input("a\u{1}b\u{7f}c", "general"), "abc");
        assert_eq!(sanitize_input("  padded  ", "general"), "padded");
    }

    #[test]
    fn retention_period_rules() {
        assert_eq!(calculate_retention_period("public", &[]), 365);
        assert_eq!(calculate_retention_period("internal", &[]), 1095);
        assert_eq!(calculate_retention_period("restricted", &[]), 3650);
        assert_eq!(calculate_retention_period("public", &["SOX".into()]), 2555);
        assert_eq!(
            calculate_retention_period("public", &["HIPAA".into()]),
            2190
        );
        assert_eq!(
            calculate_retention_period("confidential", &["GDPR".into()]),
            2555
        );
        assert_eq!(calculate_retention_period("unknown", &[]), 1095);
    }

    #[test]
    fn xor_encryption_roundtrip_shape() {
        let enc = encrypt_sensitive_data("hello", "key");
        assert_eq!(enc.len(), 10); // 5 bytes × 2 hex chars
                                   // XOR with the same key restores the bytes.
        let bytes: Vec<u8> = (0..enc.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&enc[i..i + 2], 16).unwrap())
            .collect();
        let key = b"key";
        let back: Vec<u8> = bytes
            .iter()
            .enumerate()
            .map(|(i, b)| b ^ key[i % key.len()])
            .collect();
        assert_eq!(String::from_utf8(back).unwrap(), "hello");
        assert_eq!(encrypt_sensitive_data("", "k"), "");
    }

    #[test]
    fn logger_batching_and_flush() {
        let mut logger = Logger::new("test");
        logger.batch_size = 2;
        logger.flush_interval_seconds = 3600;
        let id1 = logger.log_audit_event(
            AuditRecord {
                event_type: "command_execution",
                user_id: "u1",
                team_id: "t1",
                resource: "res",
                action: "read",
                result: "success",
            },
            AuditEventOptions::default(),
        );
        assert!(id1.starts_with("audit_"));
        assert_eq!(logger.current_batch.len(), 1);
        assert_eq!(logger.current_batch[0].retention_period, 1095); // internal default
        assert_eq!(logger.current_batch[0].ip_address, "127.0.0.1");
        logger.log_audit_event(
            AuditRecord {
                event_type: "data_access",
                user_id: "u1",
                team_id: "t1",
                resource: "res",
                action: "read",
                result: "success",
            },
            AuditEventOptions {
                sensitivity_level: Some("restricted".into()),
                compliance_tags: vec!["SOX".into()],
                ..Default::default()
            },
        );
        // Batch full → flushed.
        assert!(logger.current_batch.is_empty());
        assert_eq!(logger.flushed_batches.len(), 1);
        assert_eq!(logger.flushed_batches[0].len(), 2);
        assert_eq!(logger.flushed_batches[0][1].retention_period, 3650);
    }

    #[test]
    fn gdpr_validation_rules() {
        let ctx = context();
        let mut data: HashMap<String, Value> = HashMap::from([
            ("personal_data".into(), json!(true)),
            ("legal_basis".into(), json!("consent")),
            ("data_subject_consent".into(), json!(true)),
            ("purpose_limitation".into(), json!("analytics")),
        ]);
        let ok = validate_gdpr_compliance(&data, &ctx);
        assert_eq!(ok.status, "compliant");
        assert_eq!(ok.severity, "low");
        data.remove("legal_basis");
        data.remove("data_subject_consent");
        let bad = validate_gdpr_compliance(&data, &ctx);
        assert_eq!(bad.status, "non_compliant");
        assert_eq!(bad.severity, "high");
        assert_eq!(bad.remediation_actions.len(), 4);
        assert!(bad
            .evidence
            .iter()
            .any(|e| e.contains("Personal data processing")));
        // Unencrypted sensitive data is a violation.
        data.insert("sensitivity_level".into(), json!("confidential"));
        let bad2 = validate_gdpr_compliance(&data, &ctx);
        assert_eq!(bad2.status, "non_compliant");
        data.insert("encrypted".into(), json!(true));
        data.insert("legal_basis".into(), json!("contract"));
        data.insert("data_subject_consent".into(), json!(true));
        let ok2 = validate_gdpr_compliance(&data, &ctx);
        assert_eq!(ok2.status, "compliant");
    }

    #[test]
    fn compliance_cache_and_mock_validators() {
        let v = ComplianceValidator::new("test");
        let ctx = context();
        let data: HashMap<String, Value> = HashMap::new();
        let first = v.check_compliance("SOX", &data, &ctx);
        assert_eq!(first.status, "compliant");
        assert_eq!(first.requirement, "Sarbanes-Oxley Act");
        // Second identical call is served from cache.
        let second = v.check_compliance("SOX", &data, &ctx);
        assert_eq!(second.requirement, "Cached compliance result");
        let general = v.check_compliance("SOC2", &data, &ctx);
        assert_eq!(general.requirement, "General compliance check");
    }

    #[test]
    fn performance_monitor_sla_flow() {
        let mut mon = PerformanceMonitor::new("test");
        mon.sampling_rate = 1.0; // always sample
        let r = mon.monitor_performance("deploy", 1.0, true, HashMap::new());
        assert_eq!(r, "no_violations");
        let r2 = mon.monitor_performance("deploy", 5.0, true, HashMap::new());
        assert!(r2.starts_with("alert_"), "got {r2}");
        assert_eq!(mon.alerts.len(), 1);
        assert!(mon.alerts[0]
            .message
            .contains("Response time SLA violation"));
        let metrics = mon.calculate_sla_metrics(24);
        assert_eq!(metrics["total_requests"], 2.0);
        assert_eq!(metrics["avg_response_time"], 3.0);
        assert_eq!(metrics["success_rate"], 1.0);
        assert_eq!(mon.calculate_recent_error_rate("deploy"), 0.0);
        mon.monitor_performance("deploy", 0.5, false, HashMap::new());
        assert!((mon.calculate_recent_error_rate("deploy") - 1.0 / 3.0).abs() < 1e-9);
    }

    #[test]
    fn quantile_interpolation() {
        let sorted = vec![1.0, 2.0, 3.0, 4.0];
        assert_eq!(quantile_sorted(&sorted, 0.5), 2.5);
        assert_eq!(quantile_sorted(&sorted, 0.0), 1.0);
        assert_eq!(quantile_sorted(&sorted, 1.0), 4.0);
        assert_eq!(quantile_sorted(&[7.0], 0.95), 7.0);
    }
}
