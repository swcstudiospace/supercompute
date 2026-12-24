//! Port of `010_function-patterns/commands/shared/team_protocols.jl`
//! (module `TeamProtocols`).
//!
//! Team structure, workflows, notifications, collaboration sessions
//! and review processes for the SDLC command system.
//!
//! Substitutions: Julia `Date` fields are epoch days (`i64`) and
//! `DateTime` fields epoch seconds; `randstring` ids come from
//! `qr-etd-core`'s seeded RNG seeded from the clock. Notification
//! delivery is the source's mock (it logs and returns success); the
//! port records the routing decisions in the return value of
//! [`notify_team`] instead of logging.

use std::collections::HashMap;

use serde_json::{json, Value};

use qr_etd_core::rng::{now_epoch_secs, Rng};

use crate::sdlc_types::{QualityGate, TeamRole};

fn rand_id(prefix: &str, n: usize) -> String {
    let mut rng = Rng::from_time();
    format!("{prefix}{}", rng.rand_string(n))
}

/// Current day as epoch days (Julia: `today()`).
pub fn today_epoch_days() -> i64 {
    now_epoch_secs().div_euclid(86_400)
}

/// Julia `TeamMember`.
#[derive(Debug, Clone, PartialEq)]
pub struct TeamMember {
    pub user_id: String,
    pub name: String,
    pub email: String,
    pub role: TeamRole,
    pub skills: Vec<String>,
    pub experience_level: String,
    pub availability: f64,
    pub timezone: String,
    pub preferred_communication: Vec<String>,
    pub current_workload: f64,
    pub performance_rating: f64,
    pub certifications: Vec<String>,
    /// Epoch days (Julia: `Date`).
    pub joined_date: i64,
    /// Epoch seconds (Julia: `DateTime`).
    pub last_active: i64,
}

/// Julia `CommunicationChannel`.
#[derive(Debug, Clone, PartialEq)]
pub struct CommunicationChannel {
    pub channel_id: String,
    pub name: String,
    pub channel_type: String,
    pub purpose: String,
    pub members: Vec<String>,
    pub notification_settings: HashMap<String, bool>,
    pub integration_webhooks: Vec<String>,
    pub created_date: i64,
    pub archived: bool,
}

/// Julia `WorkflowStep`.
#[derive(Debug, Clone, PartialEq)]
pub struct WorkflowStep {
    pub step_id: String,
    pub name: String,
    pub description: String,
    pub step_type: String,
    pub required_role: Option<TeamRole>,
    pub estimated_duration: f64,
    pub dependencies: Vec<String>,
    pub automation_script: Option<String>,
    pub quality_gates: Vec<QualityGate>,
    pub success_criteria: Vec<String>,
    pub failure_actions: Vec<String>,
    pub timeout_hours: f64,
    pub retry_count: i64,
}

/// Julia `Workflow`.
#[derive(Debug, Clone, PartialEq)]
pub struct Workflow {
    pub workflow_id: String,
    pub name: String,
    pub description: String,
    pub workflow_type: String,
    pub trigger_conditions: Vec<String>,
    pub steps: Vec<WorkflowStep>,
    pub parallel_execution: bool,
    pub approval_required: bool,
    pub notification_points: Vec<String>,
    pub sla_hours: f64,
    pub owner: String,
    pub version: String,
    pub created_date: i64,
    pub last_modified: i64,
    pub active: bool,
}

/// Julia `WorkflowInstance`.
#[derive(Debug, Clone, PartialEq)]
pub struct WorkflowInstance {
    pub instance_id: String,
    pub workflow_id: String,
    pub triggered_by: String,
    pub trigger_data: HashMap<String, Value>,
    pub current_step: Option<String>,
    pub completed_steps: Vec<String>,
    pub failed_steps: Vec<String>,
    pub started_at: i64,
    pub estimated_completion: i64,
    pub actual_completion: Option<i64>,
    pub status: String,
    pub step_data: HashMap<String, Value>,
    pub notifications_sent: Vec<String>,
    pub blocking_issues: Vec<String>,
}

/// Julia `Notification`.
#[derive(Debug, Clone, PartialEq)]
pub struct Notification {
    pub notification_id: String,
    pub title: String,
    pub message: String,
    pub priority: String,
    pub category: String,
    pub sender: String,
    pub recipients: Vec<String>,
    pub channels: Vec<String>,
    pub delivery_method: Vec<String>,
    pub scheduled_time: Option<i64>,
    pub sent_time: Option<i64>,
    pub read_receipts: HashMap<String, i64>,
    pub action_required: bool,
    pub action_url: Option<String>,
    pub expires_at: Option<i64>,
    pub metadata: HashMap<String, Value>,
}

/// Julia `CollaborationSession`.
#[derive(Debug, Clone, PartialEq)]
pub struct CollaborationSession {
    pub session_id: String,
    pub session_type: String,
    pub title: String,
    pub description: String,
    pub host: String,
    pub participants: Vec<String>,
    pub invited: Vec<String>,
    pub started_at: i64,
    pub estimated_duration: f64,
    pub actual_duration: Option<f64>,
    pub status: String,
    pub artifacts: Vec<String>,
    pub decisions_made: Vec<String>,
    pub action_items: Vec<Value>,
    pub recording_url: Option<String>,
    pub transcript: Option<String>,
    pub tools_used: Vec<String>,
}

/// Julia `ReviewProcess`.
#[derive(Debug, Clone, PartialEq)]
pub struct ReviewProcess {
    pub review_id: String,
    pub review_type: String,
    pub title: String,
    pub description: String,
    pub author: String,
    pub reviewers: Vec<String>,
    pub required_reviewers: i64,
    pub artifacts: Vec<String>,
    pub review_criteria: Vec<String>,
    pub comments: Vec<Value>,
    pub approvals: Vec<String>,
    pub rejections: Vec<String>,
    pub status: String,
    pub created_at: i64,
    pub due_date: Option<i64>,
    pub completed_at: Option<i64>,
    pub merge_commit: Option<String>,
    pub quality_score: Option<f64>,
}

/// Julia `Team`.
#[derive(Debug, Clone, PartialEq)]
pub struct Team {
    pub team_id: String,
    pub name: String,
    pub description: String,
    pub team_type: String,
    pub members: Vec<TeamMember>,
    pub team_lead: String,
    pub scrum_master: Option<String>,
    pub product_owner: Option<String>,
    pub sprint_length: i64,
    pub capacity: f64,
    pub velocity: Vec<f64>,
    pub communication_channels: Vec<CommunicationChannel>,
    pub workflows: Vec<Workflow>,
    /// Epoch days.
    pub created_date: i64,
    pub status: String,
}

/// Julia `create_team` — capacity from member availability (40 h/week
/// pro-rated over the sprint), Scrum Master / Product Owner discovered
/// from member roles, and the source's two default Slack channels.
pub fn create_team(
    name: &str,
    team_type: &str,
    members: Vec<TeamMember>,
    team_lead: &str,
    sprint_length: i64,
) -> Team {
    let team_id = rand_id("team_", 8);
    let total_capacity: f64 = members.iter().map(|m| m.availability * 40.0).sum();
    let sprint_capacity = total_capacity * sprint_length as f64 / 7.0;
    let mut scrum_master = None;
    let mut product_owner = None;
    for member in &members {
        match member.role {
            TeamRole::ScrumMaster => scrum_master = Some(member.user_id.clone()),
            TeamRole::ProductOwner => product_owner = Some(member.user_id.clone()),
            _ => {}
        }
    }
    let now = now_epoch_secs();
    let all_ids: Vec<String> = members.iter().map(|m| m.user_id.clone()).collect();
    let dev_ids: Vec<String> = members
        .iter()
        .filter(|m| {
            matches!(
                m.role,
                TeamRole::Developer | TeamRole::SeniorDeveloper | TeamRole::Architect
            )
        })
        .map(|m| m.user_id.clone())
        .collect();
    let channels = vec![
        CommunicationChannel {
            channel_id: format!("{team_id}_general"),
            name: "General Discussion".into(),
            channel_type: "slack".into(),
            purpose: "general".into(),
            members: all_ids,
            notification_settings: HashMap::from([
                ("mentions".into(), true),
                ("workflow_updates".into(), true),
            ]),
            integration_webhooks: vec![],
            created_date: now,
            archived: false,
        },
        CommunicationChannel {
            channel_id: format!("{team_id}_dev"),
            name: "Development Updates".into(),
            channel_type: "slack".into(),
            purpose: "development".into(),
            members: dev_ids,
            notification_settings: HashMap::from([
                ("code_reviews".into(), true),
                ("build_status".into(), true),
            ]),
            integration_webhooks: vec![],
            created_date: now,
            archived: false,
        },
    ];
    Team {
        team_id,
        name: name.to_string(),
        description: "Agile development team".into(),
        team_type: team_type.to_string(),
        members,
        team_lead: team_lead.to_string(),
        scrum_master,
        product_owner,
        sprint_length,
        capacity: sprint_capacity,
        velocity: vec![],
        communication_channels: channels,
        workflows: vec![],
        created_date: today_epoch_days(),
        status: "active".into(),
    }
}

/// Julia `assign_workflow` — create a running workflow instance; the
/// initial notification is constructed exactly as in the source (and,
/// as there, not retained beyond its construction — delivery is
/// [`notify_team`]'s job).
pub fn assign_workflow(
    team: &Team,
    workflow: &Workflow,
    trigger_data: HashMap<String, Value>,
    triggered_by: &str,
) -> WorkflowInstance {
    let instance_id = rand_id("wf_", 10);
    let total_duration: f64 = workflow.steps.iter().map(|s| s.estimated_duration).sum();
    let now = now_epoch_secs();
    let estimated_completion = now + (total_duration.ceil() as i64) * 3600;
    let first_step = workflow
        .steps
        .iter()
        .find(|s| s.dependencies.is_empty())
        .map(|s| s.step_id.clone());
    let _initial_notification = Notification {
        notification_id: rand_id("notif_", 8),
        title: format!("Workflow Started: {}", workflow.name),
        message: format!(
            "Workflow {} has been assigned to team {} and is now running.",
            workflow.name, team.name
        ),
        priority: "normal".into(),
        category: "workflow".into(),
        sender: triggered_by.to_string(),
        recipients: team.members.iter().map(|m| m.user_id.clone()).collect(),
        channels: team
            .communication_channels
            .iter()
            .filter(|c| c.purpose == "general")
            .map(|c| c.channel_id.clone())
            .collect(),
        delivery_method: vec!["push".into()],
        scheduled_time: None,
        sent_time: Some(now),
        read_receipts: HashMap::new(),
        action_required: false,
        action_url: None,
        expires_at: None,
        metadata: HashMap::new(),
    };
    WorkflowInstance {
        instance_id,
        workflow_id: workflow.workflow_id.clone(),
        triggered_by: triggered_by.to_string(),
        trigger_data,
        current_step: first_step,
        completed_steps: vec![],
        failed_steps: vec![],
        started_at: now,
        estimated_completion,
        actual_completion: None,
        status: "running".into(),
        step_data: HashMap::new(),
        notifications_sent: vec![],
        blocking_issues: vec![],
    }
}

/// The routing outcome of [`notify_team`] (the source logs these
/// routes and returns `true`).
#[derive(Debug, Clone, PartialEq)]
pub struct NotifyOutcome {
    pub delivered: bool,
    /// Channel names the notification was routed to.
    pub channel_routes: Vec<String>,
    /// (member name, method) direct notifications for high/urgent
    /// priority.
    pub direct_routes: Vec<(String, String)>,
}

/// Julia `notify_team` — route a notification to its channels, plus
/// direct delivery to recipients for high/urgent priorities.
pub fn notify_team(team: &Team, notification: &Notification) -> NotifyOutcome {
    let mut channel_routes = Vec::new();
    for channel_id in &notification.channels {
        if let Some(channel) = team
            .communication_channels
            .iter()
            .find(|c| &c.channel_id == channel_id)
        {
            channel_routes.push(channel.name.clone());
        }
    }
    let mut direct_routes = Vec::new();
    if notification.priority == "high" || notification.priority == "urgent" {
        for recipient in &notification.recipients {
            if let Some(member) = team.members.iter().find(|m| &m.user_id == recipient) {
                for method in &member.preferred_communication {
                    direct_routes.push((member.name.clone(), method.clone()));
                }
            }
        }
    }
    NotifyOutcome {
        delivered: true,
        channel_routes,
        direct_routes,
    }
}

/// Julia `schedule_review` — build a review process with the source's
/// per-type criteria, a due date of 2 hours per artifact, and a
/// reviewer notification (constructed as in the source).
pub fn schedule_review(
    team: &Team,
    review_type: &str,
    title: &str,
    author: &str,
    reviewers: Vec<String>,
    artifacts: Vec<String>,
) -> ReviewProcess {
    let review_id = rand_id("review_", 8);
    let criteria_list: &[&str] = match review_type {
        "code_review" => &[
            "Code quality",
            "Test coverage",
            "Security",
            "Performance",
            "Documentation",
        ],
        "design_review" => &[
            "Architecture",
            "Scalability",
            "Security",
            "User experience",
            "Technical feasibility",
        ],
        "security_review" => &[
            "Vulnerability assessment",
            "Access control",
            "Data protection",
            "Compliance",
            "Threat modeling",
        ],
        _ => &["Quality", "Completeness", "Compliance"],
    };
    let criteria: Vec<String> = criteria_list.iter().map(|s| s.to_string()).collect();
    let base_hours = artifacts.len() as f64 * 2.0;
    let now = now_epoch_secs();
    let due_date = now + (base_hours.ceil() as i64) * 3600;
    let required_reviewers = (reviewers.len() as i64).min(2);
    let review = ReviewProcess {
        review_id: review_id.clone(),
        review_type: review_type.to_string(),
        title: title.to_string(),
        description: format!("Review request for {title}"),
        author: author.to_string(),
        reviewers: reviewers.clone(),
        required_reviewers,
        artifacts,
        review_criteria: criteria,
        comments: vec![],
        approvals: vec![],
        rejections: vec![],
        status: "ready".into(),
        created_at: now,
        due_date: Some(due_date),
        completed_at: None,
        merge_commit: None,
        quality_score: None,
    };
    if let Some(general) = team.communication_channels.first() {
        let notification = Notification {
            notification_id: rand_id("notif_", 8),
            title: format!("Review Request: {title}"),
            message: format!("You have been assigned to review: {title}. Due date: {due_date}"),
            priority: "high".into(),
            category: "workflow".into(),
            sender: author.to_string(),
            recipients: reviewers,
            channels: vec![general.channel_id.clone()],
            delivery_method: vec!["push".into(), "email".into()],
            scheduled_time: None,
            sent_time: Some(now),
            read_receipts: HashMap::new(),
            action_required: true,
            action_url: Some(format!("/reviews/{review_id}")),
            expires_at: Some(due_date),
            metadata: HashMap::new(),
        };
        let _ = notify_team(team, &notification);
    }
    review
}

/// Julia `track_workflow_progress` — the progress report dictionary,
/// typed. Times are hours.
#[derive(Debug, Clone, PartialEq)]
pub struct WorkflowProgress {
    pub instance_id: String,
    pub workflow_name: String,
    pub status: String,
    pub progress_percentage: f64,
    pub completed_steps: usize,
    pub total_steps: usize,
    pub failed_steps: usize,
    pub elapsed_hours: f64,
    pub remaining_hours: f64,
    pub velocity_steps_per_hour: f64,
    pub bottlenecks: Vec<String>,
    pub on_schedule: bool,
    pub current_step: Option<String>,
}

pub fn track_workflow_progress(
    instance: &WorkflowInstance,
    workflow: &Workflow,
) -> WorkflowProgress {
    let total_steps = workflow.steps.len();
    let completed_steps = instance.completed_steps.len();
    let failed_steps = instance.failed_steps.len();
    let progress_percentage = if total_steps > 0 {
        completed_steps as f64 / total_steps as f64 * 100.0
    } else {
        0.0
    };
    let now = now_epoch_secs();
    let elapsed_time = (now - instance.started_at) as f64 / 3600.0;
    let remaining_time = if instance.status == "completed" {
        0.0
    } else {
        ((instance.estimated_completion - now) as f64 / 3600.0).max(0.0)
    };
    let bottlenecks = if instance.status == "running" {
        instance.blocking_issues.clone()
    } else {
        vec![]
    };
    let velocity = if elapsed_time > 0.0 {
        completed_steps as f64 / elapsed_time
    } else {
        0.0
    };
    WorkflowProgress {
        instance_id: instance.instance_id.clone(),
        workflow_name: workflow.name.clone(),
        status: instance.status.clone(),
        progress_percentage,
        completed_steps,
        total_steps,
        failed_steps,
        elapsed_hours: elapsed_time,
        remaining_hours: remaining_time,
        velocity_steps_per_hour: velocity,
        bottlenecks,
        on_schedule: elapsed_time
            <= (instance.estimated_completion - instance.started_at) as f64 / 3600.0,
        current_step: instance.current_step.clone(),
    }
}

/// Julia `generate_team_report` — the team report dictionary as JSON
/// (member performance keyed by member name, as in the source).
pub fn generate_team_report(team: &Team, period_days: i64) -> Value {
    let avg_velocity = if team.velocity.is_empty() {
        0.0
    } else {
        team.velocity.iter().sum::<f64>() / team.velocity.len() as f64
    };
    let velocity_trend = if team.velocity.len() >= 2 {
        (team.velocity[team.velocity.len() - 1] - team.velocity[0]) / team.velocity[0] * 100.0
    } else {
        0.0
    };
    let mut member_performance = serde_json::Map::new();
    for member in &team.members {
        member_performance.insert(
            member.name.clone(),
            json!({
                "role": member.role.name(),
                "availability": member.availability,
                "workload": member.current_workload,
                "performance_rating": member.performance_rating,
                "experience": member.experience_level,
                "skills_count": member.skills.len(),
            }),
        );
    }
    let active_channels = team
        .communication_channels
        .iter()
        .filter(|c| !c.archived)
        .count();
    json!({
        "team_id": team.team_id,
        "team_name": team.name,
        "report_period_days": period_days,
        "report_generated": now_epoch_secs(),
        "team_size": team.members.len(),
        "team_capacity": team.capacity,
        "average_velocity": avg_velocity,
        "velocity_trend_percent": velocity_trend,
        "sprint_length_days": team.sprint_length,
        "active_communication_channels": active_channels,
        "team_status": team.status,
        "member_performance": member_performance,
        "recommendations": generate_team_recommendations(team),
    })
}

/// Julia `generate_team_recommendations` — the source's rule-based
/// recommendations, verbatim messages.
pub fn generate_team_recommendations(team: &Team) -> Vec<String> {
    let mut recommendations = Vec::new();
    if team.members.len() < 5 {
        recommendations.push(format!(
            "Consider adding team members - current size ({}) is below optimal range (5-9)",
            team.members.len()
        ));
    } else if team.members.len() > 9 {
        recommendations.push(format!(
            "Consider splitting team - current size ({}) is above optimal range (5-9)",
            team.members.len()
        ));
    }
    let mut role_counts: HashMap<TeamRole, i64> = HashMap::new();
    for member in &team.members {
        *role_counts.entry(member.role).or_insert(0) += 1;
    }
    if !role_counts.contains_key(&TeamRole::ScrumMaster) {
        recommendations.push("Assign a Scrum Master to improve team process facilitation".into());
    }
    if !role_counts.contains_key(&TeamRole::ProductOwner) {
        recommendations.push("Assign a Product Owner to improve requirements clarity".into());
    }
    let total_workload: f64 = team.members.iter().map(|m| m.current_workload).sum();
    if team.capacity > 0.0 {
        let utilisation = total_workload / team.capacity;
        if utilisation > 0.95 {
            recommendations.push(format!(
                "Team is over capacity ({:.1}%) - consider reducing sprint commitment",
                utilisation * 100.0
            ));
        } else if utilisation < 0.7 {
            recommendations.push(format!(
                "Team capacity underutilized ({:.1}%) - consider taking on additional work",
                utilisation * 100.0
            ));
        }
    }
    if team.velocity.len() >= 3 {
        let n = team.velocity.len();
        let recent_avg = team.velocity[n - 3..].iter().sum::<f64>() / 3.0;
        let older_avg = team.velocity[..3].iter().sum::<f64>() / 3.0;
        if recent_avg < older_avg * 0.9 {
            recommendations
                .push("Velocity declining - investigate blockers and team impediments".into());
        }
    }
    recommendations
}

#[cfg(test)]
mod tests {
    use super::*;

    fn member(user_id: &str, role: TeamRole, availability: f64) -> TeamMember {
        TeamMember {
            user_id: user_id.into(),
            name: format!("Name {user_id}"),
            email: format!("{user_id}@example.com"),
            role,
            skills: vec!["rust".into()],
            experience_level: "senior".into(),
            availability,
            timezone: "UTC".into(),
            preferred_communication: vec!["slack".into(), "email".into()],
            current_workload: 0.0,
            performance_rating: 0.9,
            certifications: vec![],
            joined_date: today_epoch_days(),
            last_active: now_epoch_secs(),
        }
    }

    fn sample_team() -> Team {
        create_team(
            "Alpha",
            "scrum",
            vec![
                member("lead", TeamRole::Architect, 1.0),
                member("sm", TeamRole::ScrumMaster, 0.5),
                member("po", TeamRole::ProductOwner, 0.5),
                member("dev", TeamRole::Developer, 1.0),
            ],
            "lead",
            14,
        )
    }

    fn step(id: &str, deps: &[&str], hours: f64) -> WorkflowStep {
        WorkflowStep {
            step_id: id.into(),
            name: id.into(),
            description: String::new(),
            step_type: "manual".into(),
            required_role: None,
            estimated_duration: hours,
            dependencies: deps.iter().map(|s| s.to_string()).collect(),
            automation_script: None,
            quality_gates: vec![],
            success_criteria: vec![],
            failure_actions: vec![],
            timeout_hours: 24.0,
            retry_count: 0,
        }
    }

    fn sample_workflow() -> Workflow {
        Workflow {
            workflow_id: "wf-def".into(),
            name: "Feature".into(),
            description: String::new(),
            workflow_type: "feature_development".into(),
            trigger_conditions: vec![],
            steps: vec![step("s1", &[], 2.0), step("s2", &["s1"], 3.0)],
            parallel_execution: false,
            approval_required: false,
            notification_points: vec![],
            sla_hours: 40.0,
            owner: "lead".into(),
            version: "1.0".into(),
            created_date: now_epoch_secs(),
            last_modified: now_epoch_secs(),
            active: true,
        }
    }

    #[test]
    fn create_team_capacity_and_roles() {
        let team = sample_team();
        // (1.0+0.5+0.5+1.0) × 40 h × 14 / 7 = 240.
        assert_eq!(team.capacity, 240.0);
        assert_eq!(team.scrum_master.as_deref(), Some("sm"));
        assert_eq!(team.product_owner.as_deref(), Some("po"));
        assert_eq!(team.communication_channels.len(), 2);
        assert_eq!(team.communication_channels[0].members.len(), 4);
        // Dev channel: architect + developer only.
        assert_eq!(team.communication_channels[1].members.len(), 2);
        assert_eq!(team.status, "active");
    }

    #[test]
    fn assign_workflow_starts_at_first_dependency_free_step() {
        let team = sample_team();
        let wf = sample_workflow();
        let instance = assign_workflow(&team, &wf, HashMap::new(), "lead");
        assert_eq!(instance.current_step.as_deref(), Some("s1"));
        assert_eq!(instance.status, "running");
        // Estimated completion = start + ceil(5h).
        assert_eq!(
            instance.estimated_completion - instance.started_at,
            5 * 3600
        );
    }

    #[test]
    fn track_progress_math() {
        let team = sample_team();
        let wf = sample_workflow();
        let mut instance = assign_workflow(&team, &wf, HashMap::new(), "lead");
        instance.completed_steps = vec!["s1".into()];
        instance.started_at = now_epoch_secs() - 3600; // 1h ago
        let progress = track_workflow_progress(&instance, &wf);
        assert_eq!(progress.progress_percentage, 50.0);
        assert_eq!(progress.completed_steps, 1);
        assert_eq!(progress.total_steps, 2);
        assert!((progress.velocity_steps_per_hour - 1.0).abs() < 0.01);
        assert!(progress.on_schedule);
    }

    #[test]
    fn notify_team_routing() {
        let team = sample_team();
        let general_id = team.communication_channels[0].channel_id.clone();
        let mut n = Notification {
            notification_id: "n1".into(),
            title: "Hi".into(),
            message: "msg".into(),
            priority: "normal".into(),
            category: "workflow".into(),
            sender: "lead".into(),
            recipients: vec!["dev".into()],
            channels: vec![general_id, "missing".into()],
            delivery_method: vec!["push".into()],
            scheduled_time: None,
            sent_time: None,
            read_receipts: HashMap::new(),
            action_required: false,
            action_url: None,
            expires_at: None,
            metadata: HashMap::new(),
        };
        let outcome = notify_team(&team, &n);
        assert!(outcome.delivered);
        assert_eq!(outcome.channel_routes, vec!["General Discussion"]);
        assert!(outcome.direct_routes.is_empty()); // normal priority
        n.priority = "urgent".into();
        let outcome2 = notify_team(&team, &n);
        assert_eq!(outcome2.direct_routes.len(), 2); // slack + email
    }

    #[test]
    fn schedule_review_criteria_and_due_date() {
        let team = sample_team();
        let review = schedule_review(
            &team,
            "code_review",
            "PR 1",
            "dev",
            vec!["lead".into(), "sm".into(), "po".into()],
            vec!["a.rs".into(), "b.rs".into()],
        );
        assert_eq!(review.required_reviewers, 2); // min(3, 2)
        assert_eq!(review.review_criteria.len(), 5);
        assert_eq!(review.status, "ready");
        // 2 artifacts × 2h = 4h.
        assert_eq!(review.due_date.unwrap() - review.created_at, 4 * 3600);
        let other = schedule_review(&team, "unknown_type", "X", "dev", vec![], vec![]);
        assert_eq!(other.review_criteria.len(), 3);
        assert_eq!(other.required_reviewers, 0);
    }

    #[test]
    fn team_report_and_recommendations() {
        let mut team = sample_team();
        team.velocity = vec![10.0, 12.0, 14.0];
        let report = generate_team_report(&team, 30);
        assert_eq!(report["team_size"], 4);
        assert_eq!(report["average_velocity"], 12.0);
        assert!((report["velocity_trend_percent"].as_f64().unwrap() - 40.0).abs() < 1e-9);
        let recs = generate_team_recommendations(&team);
        // 4 members < 5 → size recommendation; SM and PO present.
        assert!(recs.iter().any(|r| r.contains("below optimal range")));
        assert!(!recs.iter().any(|r| r.contains("Scrum Master")));
    }
}
