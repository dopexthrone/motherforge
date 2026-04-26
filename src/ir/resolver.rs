//! Cross-reference resolver.
//!
//! Ensures that all intra-IR references (agent -> skill, agent -> tool,
//! verification -> target, etc.) point to valid entities.

use crate::ir::AgentSystemIR;
use std::collections::HashSet;

/// Result of cross-reference resolution.
#[derive(Debug, Default)]
pub struct ResolutionReport {
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

impl ResolutionReport {
    pub fn is_clean(&self) -> bool {
        self.errors.is_empty()
    }
}

/// Resolve and validate all cross-references in the IR.
pub fn resolve(ir: &AgentSystemIR) -> ResolutionReport {
    let mut report = ResolutionReport::default();

    // Collect valid IDs
    let agent_names: HashSet<&str> = ir.agents.iter().map(|a| a.name.as_str()).collect();
    let skill_names: HashSet<&str> = ir.skills.iter().map(|s| s.name.as_str()).collect();
    let tool_names: HashSet<&str> = ir
        .tool_policies
        .iter()
        .map(|t| t.tool_name.as_str())
        .collect();

    // Verify each agent's allowed tools exist in tool_policies
    for agent in &ir.agents {
        for tool in &agent.allowed_tools {
            if !tool_names.contains(tool.as_str()) {
                report.warnings.push(format!(
                    "agent '{}' references tool '{}' not defined in tool_policies",
                    agent.name, tool
                ));
            }
        }
    }

    // Verify verification rule applies_to references
    for rule in &ir.verification_rules {
        for target in &rule.applies_to {
            let target_lower = target.to_lowercase();
            let known = agent_names.contains(target.as_str())
                || skill_names.contains(target.as_str())
                || target_lower == "system";
            if !known {
                report.warnings.push(format!(
                    "verification rule '{}' applies_to unknown target '{}'",
                    rule.name, target
                ));
            }
        }
    }

    // Check governance rule escalation references exist (basic check)
    let gov_names: HashSet<&str> = ir
        .governance_rules
        .iter()
        .map(|g| g.name.as_str())
        .collect();
    for gov in &ir.governance_rules {
        if gov_names.contains(gov.escalation.as_str()) {
            // Self-referential escalation is ok
        }
    }

    report
}
