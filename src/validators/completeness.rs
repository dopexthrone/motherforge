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

        // 9. Semantic authority interface must preserve intent into
        // inspectable meaning and action, not vague residue.
        for intent in &ir.semantic_intents {
            if intent.desired_outcome.trim().is_empty() {
                findings.push(ValidationFinding {
                    path: format!("semantic_intents.{}.desired_outcome", intent.name),
                    problem: format!("Semantic intent '{}' has no desired outcome", intent.name),
                    severity: Severity::Error,
                    remediation: "Define the outcome the compiler must preserve".into(),
                });
            }
            if intent.authority_boundary.trim().is_empty() {
                findings.push(ValidationFinding {
                    path: format!("semantic_intents.{}.authority_boundary", intent.name),
                    problem: format!(
                        "Semantic intent '{}' has no authority boundary",
                        intent.name
                    ),
                    severity: Severity::Error,
                    remediation: "Define what this intent may and may not authorize".into(),
                });
            }
        }

        for meaning in &ir.excavated_meanings {
            if meaning.assumptions.is_empty() {
                findings.push(ValidationFinding {
                    path: format!("excavated_meanings.{}.assumptions", meaning.name),
                    problem: format!("Excavated meaning '{}' has no assumptions", meaning.name),
                    severity: Severity::Error,
                    remediation: "List the assumptions used to expand compressed intent".into(),
                });
            }
            if meaning.non_goals.is_empty() {
                findings.push(ValidationFinding {
                    path: format!("excavated_meanings.{}.non_goals", meaning.name),
                    problem: format!("Excavated meaning '{}' has no non-goals", meaning.name),
                    severity: Severity::Error,
                    remediation: "List what the inferred meaning must not become".into(),
                });
            }
            if meaning.promotion_target.trim().is_empty() {
                findings.push(ValidationFinding {
                    path: format!("excavated_meanings.{}.promotion_target", meaning.name),
                    problem: format!(
                        "Excavated meaning '{}' has no promotion target",
                        meaning.name
                    ),
                    severity: Severity::Error,
                    remediation: "Define whether this becomes action graph, recipe, memory, or report"
                        .into(),
                });
            }
        }

        for graph in &ir.action_graphs {
            if graph.nodes.is_empty() {
                findings.push(ValidationFinding {
                    path: format!("action_graphs.{}.nodes", graph.name),
                    problem: format!("Action graph '{}' has no nodes", graph.name),
                    severity: Severity::Error,
                    remediation: "Add at least one routed action node".into(),
                });
            }
            if graph.stop_condition.trim().is_empty() {
                findings.push(ValidationFinding {
                    path: format!("action_graphs.{}.stop_condition", graph.name),
                    problem: format!("Action graph '{}' has no stop condition", graph.name),
                    severity: Severity::Error,
                    remediation: "Define when execution must stop instead of continuing".into(),
                });
            }
            if graph.report_contract.trim().is_empty() {
                findings.push(ValidationFinding {
                    path: format!("action_graphs.{}.report_contract", graph.name),
                    problem: format!("Action graph '{}' has no report contract", graph.name),
                    severity: Severity::Error,
                    remediation: "Define the evidence report shape returned to semantic authority"
                        .into(),
                });
            }
            for node in &graph.nodes {
                if node.validation_gate.trim().is_empty() {
                    findings.push(ValidationFinding {
                        path: format!(
                            "action_graphs.{}.nodes.{}.validation_gate",
                            graph.name, node.id
                        ),
                        problem: format!("Action node '{}' has no validation gate", node.name),
                        severity: Severity::Error,
                        remediation: "Define a validation gate before this node can be promoted"
                            .into(),
                    });
                }
                if node.required_evidence.is_empty() {
                    findings.push(ValidationFinding {
                        path: format!(
                            "action_graphs.{}.nodes.{}.required_evidence",
                            graph.name, node.id
                        ),
                        problem: format!("Action node '{}' has no required evidence", node.name),
                        severity: Severity::Error,
                        remediation: "Define evidence required to prove this action completed"
                            .into(),
                    });
                }
                if node.promotion_target.trim().is_empty() {
                    findings.push(ValidationFinding {
                        path: format!(
                            "action_graphs.{}.nodes.{}.promotion_target",
                            graph.name, node.id
                        ),
                        problem: format!("Action node '{}' has no promotion target", node.name),
                        severity: Severity::Error,
                        remediation: "Define where successful output is promoted".into(),
                    });
                }
            }
        }

        // 10. Structural proposal engine: every surfaced edge must have
        // evidence, and every accepted structure must have an admission gate.
        for edge in &ir.structural_edges {
            if edge.source_ref.trim().is_empty() {
                findings.push(ValidationFinding {
                    path: format!("structural_edges.{}.source_ref", edge.name),
                    problem: format!("Structural edge '{}' has no source reference", edge.name),
                    severity: Severity::Error,
                    remediation: "Record the source that surfaced this structural edge".into(),
                });
            }
            if edge.observed_pattern.trim().is_empty() {
                findings.push(ValidationFinding {
                    path: format!("structural_edges.{}.observed_pattern", edge.name),
                    problem: format!("Structural edge '{}' has no observed pattern", edge.name),
                    severity: Severity::Error,
                    remediation: "Describe the observed pressure, failure, or implication".into(),
                });
            }
            if edge.proposed_structure.trim().is_empty() {
                findings.push(ValidationFinding {
                    path: format!("structural_edges.{}.proposed_structure", edge.name),
                    problem: format!("Structural edge '{}' has no proposed structure", edge.name),
                    severity: Severity::Error,
                    remediation: "Describe the structure implied by this edge".into(),
                });
            }
            if edge.evidence.is_empty() {
                findings.push(ValidationFinding {
                    path: format!("structural_edges.{}.evidence", edge.name),
                    problem: format!("Structural edge '{}' has no evidence", edge.name),
                    severity: Severity::Error,
                    remediation: "Attach at least one evidence reference".into(),
                });
            }
        }

        for proposal in &ir.structure_proposals {
            if proposal.rationale.trim().is_empty() {
                findings.push(ValidationFinding {
                    path: format!("structure_proposals.{}.rationale", proposal.name),
                    problem: format!("Structure proposal '{}' has no rationale", proposal.name),
                    severity: Severity::Error,
                    remediation: "Explain why this structure should exist".into(),
                });
            }
            if proposal.status.requires_promotion_evidence() {
                if proposal.promotion_target.trim().is_empty() {
                    findings.push(ValidationFinding {
                        path: format!("structure_proposals.{}.promotion_target", proposal.name),
                        problem: format!(
                            "Accepted structure proposal '{}' has no promotion target",
                            proposal.name
                        ),
                        severity: Severity::Error,
                        remediation: "Define the artifact class this proposal promotes into".into(),
                    });
                }
                if proposal.validation_gate.trim().is_empty() {
                    findings.push(ValidationFinding {
                        path: format!("structure_proposals.{}.validation_gate", proposal.name),
                        problem: format!(
                            "Accepted structure proposal '{}' has no validation gate",
                            proposal.name
                        ),
                        severity: Severity::Error,
                        remediation: "Define the validator, test, schema, or report gate".into(),
                    });
                }
                if proposal.required_evidence.is_empty() {
                    findings.push(ValidationFinding {
                        path: format!("structure_proposals.{}.required_evidence", proposal.name),
                        problem: format!(
                            "Accepted structure proposal '{}' has no required evidence",
                            proposal.name
                        ),
                        severity: Severity::Error,
                        remediation: "Define evidence required before promotion".into(),
                    });
                }
            }
            if proposal.status.requires_denial_reason()
                && proposal
                    .denial_reason
                    .as_deref()
                    .unwrap_or_default()
                    .trim()
                    .is_empty()
            {
                findings.push(ValidationFinding {
                    path: format!("structure_proposals.{}.denial_reason", proposal.name),
                    problem: format!(
                        "Denied structure proposal '{}' has no denial reason",
                        proposal.name
                    ),
                    severity: Severity::Error,
                    remediation: "Record why this structure was denied so the system does not loop"
                        .into(),
                });
            }
        }

        for decision in &ir.promotion_decisions {
            if decision.reason.trim().is_empty() {
                findings.push(ValidationFinding {
                    path: format!("promotion_decisions.{}.reason", decision.name),
                    problem: format!("Promotion decision '{}' has no reason", decision.name),
                    severity: Severity::Error,
                    remediation: "Record the accept, deny, or defer reason".into(),
                });
            }
            if decision.evidence.is_empty() {
                findings.push(ValidationFinding {
                    path: format!("promotion_decisions.{}.evidence", decision.name),
                    problem: format!("Promotion decision '{}' has no evidence", decision.name),
                    severity: Severity::Error,
                    remediation: "Attach decision evidence".into(),
                });
            }
        }

        for event in &ir.promotion_events {
            if event.promoted_artifact.trim().is_empty() {
                findings.push(ValidationFinding {
                    path: format!("promotion_events.{}.promoted_artifact", event.name),
                    problem: format!("Promotion event '{}' has no promoted artifact", event.name),
                    severity: Severity::Error,
                    remediation: "Record the concrete artifact created by promotion".into(),
                });
            }
            if event.validation_report_ref.trim().is_empty() {
                findings.push(ValidationFinding {
                    path: format!("promotion_events.{}.validation_report_ref", event.name),
                    problem: format!(
                        "Promotion event '{}' has no validation report reference",
                        event.name
                    ),
                    severity: Severity::Error,
                    remediation: "Record the validation report proving promotion".into(),
                });
            }
            if event.evidence.is_empty() {
                findings.push(ValidationFinding {
                    path: format!("promotion_events.{}.evidence", event.name),
                    problem: format!("Promotion event '{}' has no evidence", event.name),
                    severity: Severity::Error,
                    remediation: "Attach promotion evidence".into(),
                });
            }
        }

        findings
    }
}
