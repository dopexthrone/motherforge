//! Structural validator — checks basic schema completeness.

use crate::domain::{Severity, ValidationFinding};
use crate::ir::AgentSystemIR;
use crate::validators::Validator;

pub struct StructuralValidator;

impl Validator for StructuralValidator {
    fn name(&self) -> &'static str {
        "structural"
    }

    fn validate(&self, ir: &AgentSystemIR) -> Vec<ValidationFinding> {
        let mut findings = Vec::new();

        // 1. System must have agents
        if ir.agents.is_empty() {
            findings.push(ValidationFinding {
                path: "system.agents".into(),
                problem: "No agents defined in the system".into(),
                severity: Severity::Critical,
                remediation: "Define at least one agent in the agents list".into(),
            });
        }

        // 2. System must have verification rules
        if ir.verification_rules.is_empty() {
            findings.push(ValidationFinding {
                path: "system.verification_rules".into(),
                problem: "No verification rules defined".into(),
                severity: Severity::Error,
                remediation: "Add verification rules to ensure quality gates".into(),
            });
        }

        // 3. System must have governance rules
        if ir.governance_rules.is_empty() {
            findings.push(ValidationFinding {
                path: "system.governance_rules".into(),
                problem: "No governance rules defined".into(),
                severity: Severity::Error,
                remediation: "Add governance rules for compliance and safety".into(),
            });
        }

        // 4. System must have tool policies
        if ir.tool_policies.is_empty() {
            findings.push(ValidationFinding {
                path: "system.tool_policies".into(),
                problem: "No tool policies defined".into(),
                severity: Severity::Error,
                remediation: "Define tool policies to control tool access".into(),
            });
        }

        // 5. Must have target_engines
        if ir.system.target_engines.is_empty() {
            findings.push(ValidationFinding {
                path: "system.target_engines".into(),
                problem: "No target engines specified".into(),
                severity: Severity::Critical,
                remediation:
                    "Specify at least one target engine (codex, claude, kimi, cursor, generic)"
                        .into(),
            });
        }

        // 6. Each agent must have forbidden_actions
        for agent in &ir.agents {
            if agent.forbidden_actions.is_empty() {
                findings.push(ValidationFinding {
                    path: format!("agents.{}.forbidden_actions", agent.name),
                    problem: format!("Agent '{}' has no forbidden_actions defined", agent.name),
                    severity: Severity::Error,
                    remediation:
                        "Add forbidden_actions to enforce the principle of least privilege".into(),
                });
            }
        }

        // 7. If an agent system is executable, it needs at least one
        // testbench so completion is proven by external checks, not self-report.
        if ir.testbenches.is_empty() {
            findings.push(ValidationFinding {
                path: "system.testbenches".into(),
                problem: "No testbench defined".into(),
                severity: Severity::Error,
                remediation:
                    "Add testbench.yaml with fixtures, replay cases, gates, and proof contract"
                        .into(),
            });
        }

        if ir.semantic_intents.is_empty() {
            findings.push(ValidationFinding {
                path: "system.semantic_intents".into(),
                problem: "No semantic intent defined".into(),
                severity: Severity::Error,
                remediation:
                    "Add intent.yaml with semantic_intents, excavated_meanings, and action_graphs"
                        .into(),
            });
        }

        if ir.action_graphs.is_empty() {
            findings.push(ValidationFinding {
                path: "system.action_graphs".into(),
                problem: "No action graph defined".into(),
                severity: Severity::Error,
                remediation:
                    "Add an action graph that routes excavated meaning into validated work".into(),
            });
        }

        findings
    }
}
