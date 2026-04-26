//! Security validator — checks security-critical policies.

use crate::domain::{RiskLevel, Severity, ValidationFinding};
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

        // 3. High-risk system without security verification rule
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

        // 4. Unknown trust context with Law role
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

        // 5. Tool allowed=true with Deny permission level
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

        findings
    }
}
