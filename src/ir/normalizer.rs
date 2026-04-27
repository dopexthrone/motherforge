//! Deterministic ordering of all Vec fields in the IR.
//!
//! Ensures that compilation output is byte-for-byte reproducible
//! given the same input spec.

use crate::ir::AgentSystemIR;

/// Normalize the IR so that all collections are deterministically ordered.
pub fn normalize(ir: &mut AgentSystemIR) {
    // Sort agents by name
    ir.agents.sort_by(|a, b| a.name.cmp(&b.name));

    // Sort skills by name
    ir.skills.sort_by(|a, b| a.name.cmp(&b.name));

    // Sort tool policies by tool name
    ir.tool_policies
        .sort_by(|a, b| a.tool_name.cmp(&b.tool_name));

    // Sort verification rules by name
    ir.verification_rules.sort_by(|a, b| a.name.cmp(&b.name));

    // Sort governance rules by name
    ir.governance_rules.sort_by(|a, b| a.name.cmp(&b.name));

    // Sort context sources by name
    ir.context_sources.sort_by(|a, b| a.name.cmp(&b.name));

    // Sort testbenches by name
    ir.testbenches.sort_by(|a, b| a.name.cmp(&b.name));

    // Sort memory units by name
    ir.memory_units.sort_by(|a, b| a.name.cmp(&b.name));

    ir.semantic_intents.sort_by(|a, b| a.name.cmp(&b.name));
    ir.excavated_meanings.sort_by(|a, b| a.name.cmp(&b.name));
    ir.action_graphs.sort_by(|a, b| a.name.cmp(&b.name));
    ir.structural_edges.sort_by(|a, b| a.name.cmp(&b.name));
    ir.structure_proposals.sort_by(|a, b| a.name.cmp(&b.name));
    ir.promotion_decisions.sort_by(|a, b| a.name.cmp(&b.name));
    ir.promotion_events.sort_by(|a, b| a.name.cmp(&b.name));

    // Deterministically sort target_engines
    ir.system
        .target_engines
        .sort_by(|a, b| format!("{:?}", a).cmp(&format!("{:?}", b)));

    // Sort string vectors within each agent
    for agent in &mut ir.agents {
        agent.responsibilities.sort();
        agent.allowed_tools.sort();
        agent.forbidden_tools.sort();
        agent.forbidden_actions.sort();
        agent.required_inputs.sort();
        agent.emitted_outputs.sort();
        agent.verification_requirements.sort();
        agent
            .escalation_rules
            .sort_by(|a, b| a.condition.cmp(&b.condition));
    }

    // Sort string vectors within each skill
    for skill in &mut ir.skills {
        skill.supporting_files.sort();
        skill.scripts.sort();
        skill.expected_outputs.sort();
        skill.failure_modes.sort();
        skill
            .engine_compatibility
            .sort_by(|a, b| format!("{:?}", a).cmp(&format!("{:?}", b)));
    }

    for testbench in &mut ir.testbenches {
        testbench.positive_fixtures.sort();
        testbench.negative_fixtures.sort();
        testbench.replay_cases.sort();
        testbench.permission_gates.sort();
        testbench.performance_gates.sort();
    }

    for meaning in &mut ir.excavated_meanings {
        meaning.assumptions.sort();
        meaning.non_goals.sort();
        meaning.semantic_questions.sort();
    }

    for graph in &mut ir.action_graphs {
        graph.nodes.sort_by(|a, b| a.id.cmp(&b.id));
        for node in &mut graph.nodes {
            node.required_evidence.sort();
        }
    }

    for edge in &mut ir.structural_edges {
        edge.evidence.sort();
    }

    for proposal in &mut ir.structure_proposals {
        proposal.required_evidence.sort();
    }

    for decision in &mut ir.promotion_decisions {
        decision.evidence.sort();
    }

    for event in &mut ir.promotion_events {
        event.evidence.sort();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::*;

    #[test]
    fn normalizes_agent_order() {
        let system = AgentSystem {
            id: EntityId::new(),
            name: "Test".into(),
            purpose: "test".into(),
            domain: "test".into(),
            target_engines: vec![EngineTarget::Claude, EngineTarget::Codex],
            risk_level: RiskLevel::Low,
            authority_boundary: "none".into(),
            success_criteria: vec![],
            operators: vec![],
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        };
        let mut ir = AgentSystemIR::new(system);
        ir.agents = vec![
            Agent {
                id: EntityId::new(),
                name: "Zebra".into(),
                role: "r".into(),
                purpose: "p".into(),
                responsibilities: vec![],
                allowed_tools: vec![],
                forbidden_tools: vec![],
                forbidden_actions: vec![],
                required_inputs: vec![],
                emitted_outputs: vec![],
                escalation_rules: vec![],
                verification_requirements: vec![],
                memory_policy: "none".into(),
                isolation_policy: "none".into(),
            },
            Agent {
                id: EntityId::new(),
                name: "Alpha".into(),
                role: "r".into(),
                purpose: "p".into(),
                responsibilities: vec![],
                allowed_tools: vec![],
                forbidden_tools: vec![],
                forbidden_actions: vec![],
                required_inputs: vec![],
                emitted_outputs: vec![],
                escalation_rules: vec![],
                verification_requirements: vec![],
                memory_policy: "none".into(),
                isolation_policy: "none".into(),
            },
        ];
        normalize(&mut ir);
        assert_eq!(ir.agents[0].name, "Alpha");
        assert_eq!(ir.agents[1].name, "Zebra");
    }
}
