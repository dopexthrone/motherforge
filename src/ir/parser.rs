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
}
