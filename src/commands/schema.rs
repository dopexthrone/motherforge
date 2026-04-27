use anyhow::Result;

/// Run the `schema` command: output JSON schemas for domain types.
pub fn run() -> Result<()> {
    println!("JSON Schemas for MotherForge domain types\n");

    let agent_system_schema = schemars::schema_for!(crate::domain::AgentSystem);
    let pack_schema = schemars::schema_for!(crate::domain::Pack);
    let compile_report_schema = schemars::schema_for!(crate::domain::CompileReport);
    let emission_report_schema = schemars::schema_for!(crate::domain::EmissionReport);
    let audit_query_report_schema = schemars::schema_for!(crate::domain::AuditQueryReport);
    let validation_report_schema = schemars::schema_for!(crate::domain::ValidationReport);
    let next_action_report_schema = schemars::schema_for!(crate::domain::NextActionReport);
    let authority_policy_schema =
        schemars::schema_for!(crate::domain::AgentEconomicAuthorityPolicy);
    let testbench_schema = schemars::schema_for!(crate::domain::Testbench);
    let memory_unit_schema = schemars::schema_for!(crate::domain::MemoryUnit);
    let semantic_intent_schema = schemars::schema_for!(crate::domain::SemanticIntent);
    let excavated_meaning_schema = schemars::schema_for!(crate::domain::ExcavatedMeaning);
    let action_graph_schema = schemars::schema_for!(crate::domain::ActionGraph);
    let structural_edge_schema = schemars::schema_for!(crate::domain::StructuralEdge);
    let structure_proposal_schema = schemars::schema_for!(crate::domain::StructureProposal);
    let promotion_decision_schema = schemars::schema_for!(crate::domain::PromotionDecision);
    let promotion_event_schema = schemars::schema_for!(crate::domain::PromotionEvent);
    let system_graph_schema = schemars::schema_for!(crate::domain::SystemGraph);
    let graph_node_schema = schemars::schema_for!(crate::domain::GraphNode);
    let graph_edge_schema = schemars::schema_for!(crate::domain::GraphEdge);
    let health_signal_schema = schemars::schema_for!(crate::domain::HealthSignal);
    let build_surface_schema = schemars::schema_for!(crate::domain::BuildSurfaceRecommendation);

    println!("--- AgentSystem ---");
    println!("{}", serde_json::to_string_pretty(&agent_system_schema)?);
    println!();

    println!("--- Pack ---");
    println!("{}", serde_json::to_string_pretty(&pack_schema)?);
    println!();

    println!("--- ValidationReport ---");
    println!(
        "{}",
        serde_json::to_string_pretty(&validation_report_schema)?
    );
    println!();

    println!("--- CompileReport ---");
    println!("{}", serde_json::to_string_pretty(&compile_report_schema)?);
    println!();

    println!("--- EmissionReport ---");
    println!("{}", serde_json::to_string_pretty(&emission_report_schema)?);
    println!();

    println!("--- AuditQueryReport ---");
    println!(
        "{}",
        serde_json::to_string_pretty(&audit_query_report_schema)?
    );
    println!();

    println!("--- NextActionReport ---");
    println!(
        "{}",
        serde_json::to_string_pretty(&next_action_report_schema)?
    );
    println!();

    println!("--- AgentEconomicAuthorityPolicy ---");
    println!(
        "{}",
        serde_json::to_string_pretty(&authority_policy_schema)?
    );
    println!();

    println!("--- Testbench ---");
    println!("{}", serde_json::to_string_pretty(&testbench_schema)?);
    println!();

    println!("--- MemoryUnit ---");
    println!("{}", serde_json::to_string_pretty(&memory_unit_schema)?);
    println!();

    println!("--- SemanticIntent ---");
    println!("{}", serde_json::to_string_pretty(&semantic_intent_schema)?);
    println!();

    println!("--- ExcavatedMeaning ---");
    println!(
        "{}",
        serde_json::to_string_pretty(&excavated_meaning_schema)?
    );
    println!();

    println!("--- ActionGraph ---");
    println!("{}", serde_json::to_string_pretty(&action_graph_schema)?);
    println!();

    println!("--- StructuralEdge ---");
    println!("{}", serde_json::to_string_pretty(&structural_edge_schema)?);
    println!();

    println!("--- StructureProposal ---");
    println!(
        "{}",
        serde_json::to_string_pretty(&structure_proposal_schema)?
    );
    println!();

    println!("--- PromotionDecision ---");
    println!(
        "{}",
        serde_json::to_string_pretty(&promotion_decision_schema)?
    );
    println!();

    println!("--- PromotionEvent ---");
    println!("{}", serde_json::to_string_pretty(&promotion_event_schema)?);
    println!();

    println!("--- SystemGraph ---");
    println!("{}", serde_json::to_string_pretty(&system_graph_schema)?);
    println!();

    println!("--- GraphNode ---");
    println!("{}", serde_json::to_string_pretty(&graph_node_schema)?);
    println!();

    println!("--- GraphEdge ---");
    println!("{}", serde_json::to_string_pretty(&graph_edge_schema)?);
    println!();

    println!("--- HealthSignal ---");
    println!("{}", serde_json::to_string_pretty(&health_signal_schema)?);
    println!();

    println!("--- BuildSurfaceRecommendation ---");
    println!("{}", serde_json::to_string_pretty(&build_surface_schema)?);

    Ok(())
}
