//! Completeness validator — ensures all referenced entities exist.

use crate::domain::{Severity, ValidationFinding};
use crate::ir::AgentSystemIR;
use crate::validators::Validator;
use std::collections::HashSet;

pub struct CompletenessValidator;

impl Validator for CompletenessValidator {
    fn name(&self) -> &'static str {
        "completeness"
    }

    fn validate(&self, ir: &AgentSystemIR) -> Vec<ValidationFinding> {
        let mut findings = Vec::new();

        // 1. Skill without trigger
        for skill in &ir.skills {
            if skill.trigger.trim().is_empty() {
                findings.push(ValidationFinding {
                    path: format!("skills.{}.trigger", skill.name),
                    problem: format!("Skill '{}' has no trigger defined", skill.name),
                    severity: Severity::Error,
                    remediation: "Define a trigger condition for this skill".into(),
                });
            }
        }

        // 2. Skill without expected_outputs
        for skill in &ir.skills {
            if skill.expected_outputs.is_empty() {
                findings.push(ValidationFinding {
                    path: format!("skills.{}.expected_outputs", skill.name),
                    problem: format!("Skill '{}' has no expected_outputs defined", skill.name),
                    severity: Severity::Error,
                    remediation: "Define expected outputs so the skill's behavior can be verified"
                        .into(),
                });
            }
        }

        // 3. Verification rule without remediation
        for rule in &ir.verification_rules {
            if rule.remediation.trim().is_empty() {
                findings.push(ValidationFinding {
                    path: format!("verification_rules.{}.remediation", rule.name),
                    problem: format!(
                        "Verification rule '{}' has no remediation defined",
                        rule.name
                    ),
                    severity: Severity::Error,
                    remediation: "Add a remediation field describing how to fix failures".into(),
                });
            }
        }

        // 4. Agent references non-existent tool
        let tool_names: HashSet<&str> = ir
            .tool_policies
            .iter()
            .map(|t| t.tool_name.as_str())
            .collect();
        for agent in &ir.agents {
            for tool in &agent.allowed_tools {
                if !tool_names.contains(tool.as_str()) {
                    findings.push(ValidationFinding {
                        path: format!("agents.{}.allowed_tools", agent.name),
                        problem: format!(
                            "Agent '{}' references tool '{}' not found in tool_policies",
                            agent.name, tool
                        ),
                        severity: Severity::Warning,
                        remediation: "Ensure all tools referenced by agents are defined in tools.yaml".into(),
                    });
                }
            }
        }

        // 5. Governance rule without escalation path
        for rule in &ir.governance_rules {
            if rule.escalation.trim().is_empty() {
                findings.push(ValidationFinding {
                    path: format!("governance_rules.{}.escalation", rule.name),
                    problem: format!("Governance rule '{}' has no escalation defined", rule.name),
                    severity: Severity::Warning,
                    remediation: "Define an escalation contact or process".into(),
                });
            }
        }

        // 6. Agent without verification_requirements
        for agent in &ir.agents {
            if agent.verification_requirements.is_empty() {
                findings.push(ValidationFinding {
                    path: format!("agents.{}.verification_requirements", agent.name),
                    problem: format!("Agent '{}' has no verification_requirements", agent.name),
                    severity: Severity::Info,
                    remediation: "Add verification requirements for quality assurance".into(),
                });
            }
        }

        // 7. Testbenches must include both success and failure pressure.
        for testbench in &ir.testbenches {
            if testbench.positive_fixtures.is_empty() {
                findings.push(ValidationFinding {
                    path: format!("testbenches.{}.positive_fixtures", testbench.name),
                    problem: format!("Testbench '{}' has no positive fixtures", testbench.name),
                    severity: Severity::Error,
                    remediation: "Add at least one positive fixture that should pass".into(),
                });
            }
            if testbench.negative_fixtures.is_empty() {
                findings.push(ValidationFinding {
                    path: format!("testbenches.{}.negative_fixtures", testbench.name),
                    problem: format!("Testbench '{}' has no negative fixtures", testbench.name),
                    severity: Severity::Error,
                    remediation: "Add at least one negative fixture that must fail or be rejected"
                        .into(),
                });
            }
            if testbench.proof_contract.trim().is_empty() {
                findings.push(ValidationFinding {
                    path: format!("testbenches.{}.proof_contract", testbench.name),
                    problem: format!("Testbench '{}' has no proof contract", testbench.name),
                    severity: Severity::Error,
                    remediation: "Define the machine-checkable output shape required for success"
                        .into(),
                });
            }
            if !testbench.external_check_required {
                findings.push(ValidationFinding {
                    path: format!("testbenches.{}.external_check_required", testbench.name),
                    problem: format!("Testbench '{}' allows self-judged success", testbench.name),
                    severity: Severity::Error,
                    remediation:
                        "Set external_check_required to true so agents cannot self-report success"
                            .into(),
                });
            }
        }

        // 8. Memory units must be recallable, forgettable, and promotable.
        for unit in &ir.memory_units {
            if unit.recall_trigger.trim().is_empty() {
                findings.push(ValidationFinding {
                    path: format!("memory_units.{}.recall_trigger", unit.name),
                    problem: format!("Memory unit '{}' has no recall trigger", unit.name),
                    severity: Severity::Error,
                    remediation: "Define when this memory should be retrieved".into(),
                });
            }
            if unit.forget_policy.trim().is_empty() {
                findings.push(ValidationFinding {
                    path: format!("memory_units.{}.forget_policy", unit.name),
                    problem: format!("Memory unit '{}' has no forget policy", unit.name),
                    severity: Severity::Error,
                    remediation:
                        "Define how this memory is demoted, archived, superseded, or rejected"
                            .into(),
                });
            }
            if unit.promotion_target.trim().is_empty() {
                findings.push(ValidationFinding {
                    path: format!("memory_units.{}.promotion_target", unit.name),
                    problem: format!("Memory unit '{}' has no promotion target", unit.name),
                    severity: Severity::Error,
                    remediation: "Define whether this promotes to law, recipe, skill, validator, report, or remains evidence".into(),
                });
            }
        }

        findings
    }
}
