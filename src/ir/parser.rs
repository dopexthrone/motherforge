//! YAML spec parser — converts a raw YAML spec into an AgentSystemIR.

use crate::domain::*;
use crate::ir::AgentSystemIR;
use anyhow::{Context, Result};

/// Parse a YAML string into an AgentSystemIR.
pub fn parse_spec(yaml: &str) -> Result<AgentSystemIR> {
    let raw: serde_yaml::Value = serde_yaml::from_str(yaml).context("invalid YAML syntax")?;

    let system: AgentSystem =
        serde_yaml::from_value(raw.clone()).context("failed to parse AgentSystem from YAML")?;

    let mut ir = AgentSystemIR::new(system);
    ir.raw = Some(raw.clone());

    // Parse nested agent definitions
    if let Some(agents_val) = raw.get("agents") {
        if let Some(seq) = agents_val.as_sequence() {
            for (i, val) in seq.iter().enumerate() {
                let agent: Agent = serde_yaml::from_value(val.clone())
                    .with_context(|| format!("failed to parse agent at index {}", i))?;
                ir.agents.push(agent);
            }
        }
    }

    // Parse nested skill definitions
    if let Some(skills_val) = raw.get("skills") {
        if let Some(seq) = skills_val.as_sequence() {
            for (i, val) in seq.iter().enumerate() {
                let skill: Skill = serde_yaml::from_value(val.clone())
                    .with_context(|| format!("failed to parse skill at index {}", i))?;
                ir.skills.push(skill);
            }
        }
    }

    // Parse tool policies
    if let Some(tools_val) = raw.get("tool_policies") {
        if let Some(seq) = tools_val.as_sequence() {
            for (i, val) in seq.iter().enumerate() {
                let policy: ToolPolicy = serde_yaml::from_value(val.clone())
                    .with_context(|| format!("failed to parse tool policy at index {}", i))?;
                ir.tool_policies.push(policy);
            }
        }
    }

    // Parse verification rules
    if let Some(verif_val) = raw.get("verification_rules") {
        if let Some(seq) = verif_val.as_sequence() {
            for (i, val) in seq.iter().enumerate() {
                let rule: VerificationRule = serde_yaml::from_value(val.clone())
                    .with_context(|| format!("failed to parse verification rule at index {}", i))?;
                ir.verification_rules.push(rule);
            }
        }
    }

    // Parse governance rules
    if let Some(gov_val) = raw.get("governance_rules") {
        if let Some(seq) = gov_val.as_sequence() {
            for (i, val) in seq.iter().enumerate() {
                let rule: GovernanceRule = serde_yaml::from_value(val.clone())
                    .with_context(|| format!("failed to parse governance rule at index {}", i))?;
                ir.governance_rules.push(rule);
            }
        }
    }

    // Parse context sources
    if let Some(ctx_val) = raw.get("context_sources") {
        if let Some(seq) = ctx_val.as_sequence() {
            for (i, val) in seq.iter().enumerate() {
                let source: ContextSource = serde_yaml::from_value(val.clone())
                    .with_context(|| format!("failed to parse context source at index {}", i))?;
                ir.context_sources.push(source);
            }
        }
    }

    // Parse agent economic authority policies
    if let Some(authority_val) = raw.get("authority_policies") {
        if let Some(seq) = authority_val.as_sequence() {
            for (i, val) in seq.iter().enumerate() {
                let policy: AgentEconomicAuthorityPolicy = serde_yaml::from_value(val.clone())
                    .with_context(|| format!("failed to parse authority policy at index {}", i))?;
                ir.authority_policies.push(policy);
            }
        }
    }

    // Parse testbenches
    if let Some(testbench_val) = raw.get("testbenches") {
        if let Some(seq) = testbench_val.as_sequence() {
            for (i, val) in seq.iter().enumerate() {
                let testbench: Testbench = serde_yaml::from_value(val.clone())
                    .with_context(|| format!("failed to parse testbench at index {}", i))?;
                ir.testbenches.push(testbench);
            }
        }
    }

    // Parse memory units
    if let Some(memory_val) = raw.get("memory_units") {
        if let Some(seq) = memory_val.as_sequence() {
            for (i, val) in seq.iter().enumerate() {
                let unit: MemoryUnit = serde_yaml::from_value(val.clone())
                    .with_context(|| format!("failed to parse memory unit at index {}", i))?;
                ir.memory_units.push(unit);
            }
        }
    }

    // Parse semantic authority interface
    if let Some(intent_val) = raw.get("semantic_intents") {
        if let Some(seq) = intent_val.as_sequence() {
            for (i, val) in seq.iter().enumerate() {
                let intent: SemanticIntent = serde_yaml::from_value(val.clone())
                    .with_context(|| format!("failed to parse semantic intent at index {}", i))?;
                ir.semantic_intents.push(intent);
            }
        }
    }

    if let Some(meaning_val) = raw.get("excavated_meanings") {
        if let Some(seq) = meaning_val.as_sequence() {
            for (i, val) in seq.iter().enumerate() {
                let meaning: ExcavatedMeaning = serde_yaml::from_value(val.clone())
                    .with_context(|| format!("failed to parse excavated meaning at index {}", i))?;
                ir.excavated_meanings.push(meaning);
            }
        }
    }

    if let Some(graph_val) = raw.get("action_graphs") {
        if let Some(seq) = graph_val.as_sequence() {
            for (i, val) in seq.iter().enumerate() {
                let graph: ActionGraph = serde_yaml::from_value(val.clone())
                    .with_context(|| format!("failed to parse action graph at index {}", i))?;
                ir.action_graphs.push(graph);
            }
        }
    }

    if let Some(edge_val) = raw.get("structural_edges") {
        if let Some(seq) = edge_val.as_sequence() {
            for (i, val) in seq.iter().enumerate() {
                let edge: StructuralEdge = serde_yaml::from_value(val.clone())
                    .with_context(|| format!("failed to parse structural edge at index {}", i))?;
                ir.structural_edges.push(edge);
            }
        }
    }

    if let Some(proposal_val) = raw.get("structure_proposals") {
        if let Some(seq) = proposal_val.as_sequence() {
            for (i, val) in seq.iter().enumerate() {
                let proposal: StructureProposal = serde_yaml::from_value(val.clone())
                    .with_context(|| {
                        format!("failed to parse structure proposal at index {}", i)
                    })?;
                ir.structure_proposals.push(proposal);
            }
        }
    }

    if let Some(decision_val) = raw.get("promotion_decisions") {
        if let Some(seq) = decision_val.as_sequence() {
            for (i, val) in seq.iter().enumerate() {
                let decision: PromotionDecision = serde_yaml::from_value(val.clone())
                    .with_context(|| {
                        format!("failed to parse promotion decision at index {}", i)
                    })?;
                ir.promotion_decisions.push(decision);
            }
        }
    }

    if let Some(event_val) = raw.get("promotion_events") {
        if let Some(seq) = event_val.as_sequence() {
            for (i, val) in seq.iter().enumerate() {
                let event: PromotionEvent = serde_yaml::from_value(val.clone())
                    .with_context(|| format!("failed to parse promotion event at index {}", i))?;
                ir.promotion_events.push(event);
            }
        }
    }

    Ok(ir)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_minimal_system() {
        let yaml = r#"
id: "test-system"
name: "Checkout Bot"
purpose: "Assist with checkout"
domain: "ecommerce"
target_engines: ["claude"]
authority_boundary: "No PII access"
success_criteria: ["Complete purchase"]
operators: ["team@example.com"]
"#;
        let ir = parse_spec(yaml).unwrap();
        assert_eq!(ir.system.name, "Checkout Bot");
        assert!(ir.agents.is_empty());
    }

    #[test]
    fn parse_with_agents() {
        let yaml = r#"
id: "test-system"
name: "Test"
purpose: "test"
domain: "test"
target_engines: ["generic"]
authority_boundary: "none"
success_criteria: []
operators: []
agents:
  - id: "a1"
    name: "Agent1"
    role: "helper"
    purpose: "help"
    responsibilities: []
    allowed_tools: []
    required_inputs: []
    emitted_outputs: []
    memory_policy: "none"
    isolation_policy: "none"
"#;
        let ir = parse_spec(yaml).unwrap();
        assert_eq!(ir.agents.len(), 1);
    }

    #[test]
    fn parse_with_testbench_and_memory_units() {
        let yaml = r#"
id: "test-system"
name: "Test"
purpose: "test"
domain: "test"
target_engines: ["generic"]
authority_boundary: "none"
success_criteria: []
operators: []
testbenches:
  - name: "basic-testbench"
    target: "system"
    positive_fixtures:
      - "valid pack passes"
    negative_fixtures:
      - "missing governance fails"
    replay_cases:
      - "compile twice"
    permission_gates:
      - "no network"
    performance_gates:
      - "local only"
    proof_contract: "validation report"
    external_check_required: true
memory_units:
  - name: "cookbook"
    memory_type: "procedural"
    source_role: "instruction"
    trust_level: "internal"
    source_ref: "docs/system-cookbook.md"
    recall_trigger: "repeatable workflow"
    forget_policy: "supersede stale recipes"
    promotion_target: "recipe"
    status: "active"
"#;
        let ir = parse_spec(yaml).unwrap();
        assert_eq!(ir.testbenches.len(), 1);
        assert_eq!(ir.memory_units.len(), 1);
    }

    #[test]
    fn parse_with_semantic_authority_interface() {
        let yaml = r#"
id: "test-system"
name: "Test"
purpose: "test"
domain: "test"
target_engines: ["generic"]
authority_boundary: "none"
success_criteria: []
operators: []
semantic_intents:
  - name: "compressed-founder-intent"
    raw_intent: "make the system do the rest from vague direction"
    source: "chat"
    semantic_authority: "alex"
    desired_outcome: "compile vague intent into governed work"
    authority_boundary: "local report and compile only"
    ambiguity_level: "medium"
    confidence: "high"
excavated_meanings:
  - name: "governed-meaning"
    intent_ref: "compressed-founder-intent"
    inferred_meaning: "Alex gives semantic direction; the compiler produces action structure."
    assumptions:
      - "technical details should be inferred"
    non_goals:
      - "do not perform live outward actions"
    semantic_questions: []
    confidence: "high"
    promotion_target: "action_graph"
action_graphs:
  - name: "semantic-to-action"
    meaning_ref: "governed-meaning"
    nodes:
      - id: "classify"
        name: "Classify intent"
        action: "classify raw intent into meaning"
        skill_route: "compile-intent"
        authority_class: "local"
        approval_required: false
        audit_required: true
        validation_gate: "meaning has assumptions and non-goals"
        required_evidence:
          - "intent report"
        promotion_target: "report"
    stop_condition: "validation fails"
    report_contract: "compact evidence report"
"#;
        let ir = parse_spec(yaml).unwrap();
        assert_eq!(ir.semantic_intents.len(), 1);
        assert_eq!(ir.excavated_meanings.len(), 1);
        assert_eq!(ir.action_graphs.len(), 1);
    }

    #[test]
    fn parse_with_structure_proposal_engine() {
        let yaml = r#"
id: "test-system"
name: "Test"
purpose: "test"
domain: "test"
target_engines: ["generic"]
authority_boundary: "none"
success_criteria: []
operators: []
structural_edges:
  - name: "missing-proposal-engine"
    source_ref: "docs/system-cookbook.md"
    source_role: "evidence"
    trust_level: "internal"
    edge_type: "validator"
    observed_pattern: "Structural ideas can stay as chat residue."
    proposed_structure: "Capture structural edges and route them through proposal admission."
    affected_system: "motherforge"
    risk_level: "low"
    value: "high"
    evidence:
      - "docs/system-cookbook.md"
    status: "proposed"
structure_proposals:
  - name: "structure-proposal-engine"
    edge_ref: "missing-proposal-engine"
    proposal: "Add structural edge proposal lifecycle."
    rationale: "Accepted structure must become validated artifacts."
    status: "accepted"
    promotion_target: "schema"
    validation_gate: "schema includes proposal lifecycle types"
    required_evidence:
      - "schema output"
    approval_required: false
    denial_reason: null
    recompile_required: true
promotion_decisions:
  - name: "accept-proposal-engine"
    proposal_ref: "structure-proposal-engine"
    status: "accepted"
    decided_by: "alex"
    reason: "Needed for recursive self-improvement."
    audit_required: true
    evidence:
      - "user intent"
promotion_events:
  - name: "promote-proposal-engine"
    proposal_ref: "structure-proposal-engine"
    promoted_artifact: "src/domain/structure_proposal.rs"
    validation_report_ref: "cargo test"
    audit_event_ref: "not-yet-written"
    recompile_required: true
    evidence:
      - "tests"
"#;
        let ir = parse_spec(yaml).unwrap();
        assert_eq!(ir.structural_edges.len(), 1);
        assert_eq!(ir.structure_proposals.len(), 1);
        assert_eq!(ir.promotion_decisions.len(), 1);
        assert_eq!(ir.promotion_events.len(), 1);
    }
}
