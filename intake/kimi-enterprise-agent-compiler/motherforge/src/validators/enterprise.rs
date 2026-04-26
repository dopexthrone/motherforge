//! Enterprise validator — organizational compliance checks.

use crate::domain::{RiskLevel, Severity, ValidationFinding};
use crate::ir::AgentSystemIR;
use crate::validators::Validator;

pub struct EnterpriseValidator;

impl Validator for EnterpriseValidator {
    fn name(&self) -> &'static str {
        "enterprise"
    }

    fn validate(&self, ir: &AgentSystemIR) -> Vec<ValidationFinding> {
        let mut findings = Vec::new();

        // 1. High/Critical risk systems must have governance rules
        if matches!(ir.system.risk_level, RiskLevel::High | RiskLevel::Critical)
            && ir.governance_rules.is_empty()
        {
            findings.push(ValidationFinding {
                path: "system.governance_rules".into(),
                problem: format!(
                    "System risk level is '{:?}' but no governance rules are defined",
                    ir.system.risk_level
                ),
                severity: Severity::Error,
                remediation: "Add governance rules for high-risk systems".into(),
            });
        }

        // 2. Must have operators defined
        if ir.system.operators.is_empty() {
            findings.push(ValidationFinding {
                path: "system.operators".into(),
                problem: "No operators defined for the system".into(),
                severity: Severity::Warning,
                remediation: "Add operator contact emails for operational support".into(),
            });
        }

        // 3. Must have success_criteria
        if ir.system.success_criteria.is_empty() {
            findings.push(ValidationFinding {
                path: "system.success_criteria".into(),
                problem: "No success criteria defined".into(),
                severity: Severity::Warning,
                remediation: "Define measurable success criteria for the system".into(),
            });
        }

        // 4. Each agent must have an isolation_policy that is not "none"
        for agent in &ir.agents {
            if agent.isolation_policy.to_lowercase() == "none"
                || agent.isolation_policy.trim().is_empty()
            {
                findings.push(ValidationFinding {
                    path: format!("agents.{}.isolation_policy", agent.name),
                    problem: format!("Agent '{}' has no isolation policy", agent.name),
                    severity: Severity::Warning,
                    remediation: "Define an isolation policy (e.g., 'container', 'sandbox', 'vm')"
                        .into(),
                });
            }
        }

        // 5. Must have authority_boundary
        if ir.system.authority_boundary.trim().is_empty() {
            findings.push(ValidationFinding {
                path: "system.authority_boundary".into(),
                problem: "System has no authority_boundary defined".into(),
                severity: Severity::Error,
                remediation: "Define the authority boundary to limit agent scope".into(),
            });
        }

        // 6. Critical risk must have at least 2 escalation rules per agent
        if ir.system.risk_level == RiskLevel::Critical {
            for agent in &ir.agents {
                if agent.escalation_rules.len() < 2 {
                    findings.push(ValidationFinding {
                        path: format!("agents.{}.escalation_rules", agent.name),
                        problem: format!(
                            "Critical-risk agent '{}' has fewer than 2 escalation rules",
                            agent.name
                        ),
                        severity: Severity::Error,
                        remediation: "Add at least 2 escalation rules for critical-risk agents"
                            .into(),
                    });
                }
            }
        }

        // 7. Tool policies should have audit_required for high-risk
        for policy in &ir.tool_policies {
            if policy.permission_level.is_high_risk() && !policy.audit_required {
                findings.push(ValidationFinding {
                    path: format!("tool_policies.{}.audit_required", policy.tool_name),
                    problem: format!(
                        "High-risk tool '{}' does not require audit logging",
                        policy.tool_name
                    ),
                    severity: Severity::Warning,
                    remediation: "Set audit_required to true for high-risk tools".into(),
                });
            }
        }

        findings
    }
}
