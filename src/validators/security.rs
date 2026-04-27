//! Security validator — checks security-critical policies.

use crate::domain::{
    EconomicActionType, MerchantTrustLevel, PermissionLevel, RiskLevel, Severity, ValidationFinding,
};
use crate::ir::AgentSystemIR;
use crate::validators::Validator;

pub struct SecurityValidator;

impl Validator for SecurityValidator {
    fn name(&self) -> &'static str {
        "security"
    }

    fn validate(&self, ir: &AgentSystemIR) -> Vec<ValidationFinding> {
        let mut findings = Vec::new();

        // 1. High-risk tool without rationale
        for policy in &ir.tool_policies {
            if policy.permission_level.is_high_risk() && policy.rationale.trim().is_empty() {
                findings.push(ValidationFinding {
                    path: format!("tool_policies.{}.rationale", policy.tool_name),
                    problem: format!(
                        "High-risk tool '{}' has no rationale",
                        policy.tool_name
                    ),
                    severity: Severity::Error,
                    remediation: "Provide a business justification for this high-risk tool permission".into(),
                });
            }
        }

        // 2. High-risk tool without human_approval_required
        for policy in &ir.tool_policies {
            if policy.permission_level.is_high_risk() && !policy.human_approval_required {
                findings.push(ValidationFinding {
                    path: format!("tool_policies.{}.human_approval_required", policy.tool_name),
                    problem: format!(
                        "High-risk tool '{}' does not require human approval",
                        policy.tool_name
                    ),
                    severity: Severity::Error,
                    remediation: "Set human_approval_required to true for high-risk tools".into(),
                });
            }
        }

        // 3. High-risk tool without scope
        for policy in &ir.tool_policies {
            if policy.permission_level.is_high_risk() && policy.scope.trim().is_empty() {
                findings.push(ValidationFinding {
                    path: format!("tool_policies.{}.scope", policy.tool_name),
                    problem: format!("High-risk tool '{}' has no scope", policy.tool_name),
                    severity: Severity::Error,
                    remediation:
                        "Define the exact files, commands, systems, or action boundary for this permission"
                            .into(),
                });
            }
        }

        // 4. High-risk system without security verification rule
        if matches!(ir.system.risk_level, RiskLevel::High | RiskLevel::Critical) {
            let has_security_check = ir
                .verification_rules
                .iter()
                .any(|v| matches!(v.check_type, crate::domain::CheckType::Security));
            if !has_security_check {
                findings.push(ValidationFinding {
                    path: "system.risk_level".into(),
                    problem: format!(
                        "System risk level is '{:?}' but no security verification rules exist",
                        ir.system.risk_level
                    ),
                    severity: Severity::Critical,
                    remediation: "Add at least one verification rule with check_type: security"
                        .into(),
                });
            }
        }

        // 5. Unknown trust context with Law role
        for ctx in &ir.context_sources {
            if matches!(ctx.role, crate::domain::ContextRole::Law)
                && matches!(
                    ctx.trust_level,
                    crate::domain::TrustLevel::Unknown | crate::domain::TrustLevel::Untrusted
                )
            {
                findings.push(ValidationFinding {
                    path: format!("context_sources.{}.role", ctx.name),
                    problem: format!(
                        "Context source '{}' has Law role but trust level is '{:?}'",
                        ctx.name, ctx.trust_level
                    ),
                    severity: Severity::Error,
                    remediation:
                        "Law-role context sources must have trust level of at least 'external'"
                            .into(),
                });
            }
        }

        // 6. Tool allowed=true with Deny permission level
        for policy in &ir.tool_policies {
            if policy.allowed
                && matches!(
                    policy.permission_level,
                    crate::domain::PermissionLevel::Deny
                )
            {
                findings.push(ValidationFinding {
                    path: format!("tool_policies.{}", policy.tool_name),
                    problem: format!(
                        "Tool '{}' is allowed but has Deny permission level",
                        policy.tool_name
                    ),
                    severity: Severity::Warning,
                    remediation: "Either set allowed=false or change the permission level".into(),
                });
            }
        }

        // 6b. Untrusted or unknown memory cannot be promoted as law.
        for unit in &ir.memory_units {
            if matches!(unit.source_role, crate::domain::ContextRole::Law)
                && matches!(
                    unit.trust_level,
                    crate::domain::TrustLevel::Unknown | crate::domain::TrustLevel::Untrusted
                )
            {
                findings.push(ValidationFinding {
                    path: format!("memory_units.{}.source_role", unit.name),
                    problem: format!(
                        "Memory unit '{}' has Law role but trust level is '{:?}'",
                        unit.name, unit.trust_level
                    ),
                    severity: Severity::Error,
                    remediation:
                        "Law-role memory units must be trusted, internal, or external evidence"
                            .into(),
                });
            }
        }

        for meaning in &ir.excavated_meanings {
            if matches!(meaning.confidence, crate::domain::ConfidenceLevel::Low)
                && meaning.promotion_target.eq_ignore_ascii_case("law")
            {
                findings.push(ValidationFinding {
                    path: format!("excavated_meanings.{}.promotion_target", meaning.name),
                    problem: format!(
                        "Low-confidence excavated meaning '{}' cannot be promoted as law",
                        meaning.name
                    ),
                    severity: Severity::Error,
                    remediation:
                        "Promote low-confidence meaning to report, question, or hypothesis instead"
                            .into(),
                });
            }
        }

        for graph in &ir.action_graphs {
            for node in &graph.nodes {
                if node.authority_class.is_high_risk()
                    && (!node.approval_required || !node.audit_required)
                {
                    findings.push(ValidationFinding {
                        path: format!("action_graphs.{}.nodes.{}.authority_class", graph.name, node.id),
                        problem: format!(
                            "High-risk action node '{}' lacks approval or audit gate",
                            node.name
                        ),
                        severity: Severity::Error,
                        remediation: "Set approval_required and audit_required to true for high-risk action nodes".into(),
                    });
                }
            }
        }

        for edge in &ir.structural_edges {
            if matches!(edge.source_role, crate::domain::ContextRole::Law)
                && matches!(
                    edge.trust_level,
                    crate::domain::TrustLevel::Unknown | crate::domain::TrustLevel::Untrusted
                )
            {
                findings.push(ValidationFinding {
                    path: format!("structural_edges.{}.source_role", edge.name),
                    problem: format!(
                        "Structural edge '{}' has Law role but trust level is '{:?}'",
                        edge.name, edge.trust_level
                    ),
                    severity: Severity::Error,
                    remediation:
                        "Law-role structural edges must come from trusted, internal, or external sources"
                            .into(),
                });
            }
            if matches!(
                edge.status,
                crate::domain::ProposalStatus::Accepted | crate::domain::ProposalStatus::Promoted
            ) && matches!(
                edge.trust_level,
                crate::domain::TrustLevel::Unknown | crate::domain::TrustLevel::Untrusted
            ) {
                findings.push(ValidationFinding {
                    path: format!("structural_edges.{}.trust_level", edge.name),
                    problem: format!(
                        "Structural edge '{}' cannot be accepted from '{:?}' trust",
                        edge.name, edge.trust_level
                    ),
                    severity: Severity::Error,
                    remediation:
                        "Keep untrusted edges proposed/deferred until evidence upgrades their trust"
                            .into(),
                });
            }
        }

        for proposal in &ir.structure_proposals {
            if proposal.status.requires_promotion_evidence()
                && is_high_risk_promotion_target(&proposal.promotion_target)
                && !proposal.approval_required
            {
                findings.push(ValidationFinding {
                    path: format!("structure_proposals.{}.approval_required", proposal.name),
                    problem: format!(
                        "High-risk structure proposal '{}' does not require approval",
                        proposal.name
                    ),
                    severity: Severity::Error,
                    remediation:
                        "Set approval_required to true for live, public, payment, deploy, or production targets"
                            .into(),
                });
            }
        }

        for decision in &ir.promotion_decisions {
            if !decision.audit_required {
                findings.push(ValidationFinding {
                    path: format!("promotion_decisions.{}.audit_required", decision.name),
                    problem: format!(
                        "Promotion decision '{}' does not require audit",
                        decision.name
                    ),
                    severity: Severity::Error,
                    remediation:
                        "Set audit_required to true for every accept, deny, or defer decision"
                            .into(),
                });
            }
        }

        // 7. Local-only operating notes must never enter pack specs.
        // The local/ tree can guide agents on this machine, but emitted packs
        // and tracked specs may only carry public-safe summaries.
        if let Some(raw) = &ir.raw {
            for path in find_local_only_markers(raw) {
                findings.push(ValidationFinding {
                    path,
                    problem: "Pack spec references local-only operating knowledge".into(),
                    severity: Severity::Error,
                    remediation:
                        "Remove local-only paths or LOCAL_ONLY content; promote only public-safe summaries"
                            .into(),
                });
            }
        }

        // 8. Economic tools require an explicit local authority policy. This
        // validates delegated authority without enabling live payments in v0.
        for policy in &ir.tool_policies {
            if policy.allowed && is_economic_tool(policy) && ir.authority_policies.is_empty() {
                findings.push(ValidationFinding {
                    path: format!("tool_policies.{}", policy.tool_name),
                    problem: format!(
                        "Economic tool '{}' is allowed without an authority policy",
                        policy.tool_name
                    ),
                    severity: Severity::Error,
                    remediation:
                        "Add authority.yaml with an agent economic authority policy or deny the tool"
                            .into(),
                });
            }
        }

        // 9. Allowed economic authority must be bounded, approval-gated, and
        // auditable. Denied policies document future boundaries and may use
        // unknown counterparties because they grant no live authority.
        for policy in &ir.authority_policies {
            if policy.allowed {
                validate_allowed_authority_policy(policy, &mut findings);
            }
        }

        findings
    }
}

fn is_high_risk_promotion_target(target: &str) -> bool {
    let target = target.to_lowercase();
    [
        "network",
        "browser",
        "database",
        "secret",
        "email",
        "payment",
        "deploy",
        "production",
        "public",
        "billing",
        "dns",
    ]
    .iter()
    .any(|needle| target.contains(needle))
}

fn is_economic_tool(policy: &crate::domain::ToolPolicy) -> bool {
    if matches!(policy.permission_level, PermissionLevel::Payment) {
        return true;
    }

    let marker =
        format!("{} {} {}", policy.tool_name, policy.tool_kind, policy.scope).to_lowercase();
    [
        "payment",
        "refund",
        "billing",
        "subscription",
        "commerce",
        "buyer",
        "invoice",
        "checkout",
    ]
    .iter()
    .any(|needle| marker.contains(needle))
}

fn validate_allowed_authority_policy(
    policy: &crate::domain::AgentEconomicAuthorityPolicy,
    findings: &mut Vec<ValidationFinding>,
) {
    if policy.scope.trim().is_empty() {
        findings.push(authority_finding(
            policy,
            "scope",
            "Allowed economic authority policy has no scope",
            "Define the exact merchant, category, action, and business boundary",
        ));
    }
    if !policy.human_approval_required {
        findings.push(authority_finding(
            policy,
            "human_approval_required",
            "Allowed economic authority policy does not require human approval",
            "Set human_approval_required to true before any economic authority is granted",
        ));
    }
    if !policy.audit_required {
        findings.push(authority_finding(
            policy,
            "audit_required",
            "Allowed economic authority policy does not require audit",
            "Set audit_required to true so every economic action has evidence",
        ));
    }
    if policy.denial_message.trim().is_empty() {
        findings.push(authority_finding(
            policy,
            "denial_message",
            "Allowed economic authority policy has no denial message",
            "Provide a denial message for out-of-scope or unapproved economic actions",
        ));
    }
    if policy.failure_behavior.trim().is_empty() {
        findings.push(authority_finding(
            policy,
            "failure_behavior",
            "Allowed economic authority policy has no failure behavior",
            "Define the stop, retry, escalation, or proposal behavior for failed economic actions",
        ));
    }
    if policy.dispute_evidence.is_empty() {
        findings.push(authority_finding(
            policy,
            "dispute_evidence",
            "Allowed economic authority policy has no dispute evidence",
            "List the evidence required to resolve disputes or prove authorization",
        ));
    }
    if policy.review_cadence.trim().is_empty() {
        findings.push(authority_finding(
            policy,
            "review_cadence",
            "Allowed economic authority policy has no review cadence",
            "Define when this authority must expire or be reviewed",
        ));
    }
    if requires_spend_limit(&policy.action_type) && policy.spend_limit.trim().is_empty() {
        findings.push(authority_finding(
            policy,
            "spend_limit",
            "Allowed economic authority policy has no spend limit",
            "Set a concrete spend or mutation limit before economic authority is granted",
        ));
    }
    if matches!(
        policy.merchant_trust_level,
        MerchantTrustLevel::Unknown | MerchantTrustLevel::Untrusted
    ) {
        findings.push(authority_finding(
            policy,
            "merchant_trust_level",
            "Allowed economic authority policy targets an unknown or untrusted counterparty",
            "Use trusted or known merchant trust level before granting authority",
        ));
    }
}

fn requires_spend_limit(action_type: &EconomicActionType) -> bool {
    matches!(
        action_type,
        EconomicActionType::Spend
            | EconomicActionType::Subscribe
            | EconomicActionType::Renew
            | EconomicActionType::Refund
            | EconomicActionType::Bill
            | EconomicActionType::ChangeCommerce
    )
}

fn authority_finding(
    policy: &crate::domain::AgentEconomicAuthorityPolicy,
    field: &str,
    problem: &str,
    remediation: &str,
) -> ValidationFinding {
    ValidationFinding {
        path: format!("authority_policies.{}.{}", policy.name, field),
        problem: problem.into(),
        severity: Severity::Error,
        remediation: remediation.into(),
    }
}

fn find_local_only_markers(value: &serde_yaml::Value) -> Vec<String> {
    let mut paths = Vec::new();
    visit_value(value, "$", &mut paths);
    paths
}

fn visit_value(value: &serde_yaml::Value, path: &str, paths: &mut Vec<String>) {
    match value {
        serde_yaml::Value::String(text) => {
            if contains_local_only_marker(text) {
                paths.push(path.to_string());
            }
        }
        serde_yaml::Value::Sequence(items) => {
            for (index, item) in items.iter().enumerate() {
                visit_value(item, &format!("{path}[{index}]"), paths);
            }
        }
        serde_yaml::Value::Mapping(map) => {
            for (key, item) in map {
                let key_label = match key {
                    serde_yaml::Value::String(text) => text.clone(),
                    other => format!("{other:?}"),
                };
                visit_value(item, &format!("{path}.{key_label}"), paths);
            }
        }
        _ => {}
    }
}

fn contains_local_only_marker(text: &str) -> bool {
    let normalized = text.replace('\\', "/");
    normalized.contains("local/")
        || normalized.contains("/local/")
        || normalized.contains("LOCAL_ONLY")
        || normalized.contains("local-only operating")
}
