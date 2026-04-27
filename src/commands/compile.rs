use crate::audit::create_event;
use crate::domain::CompileReport;
use crate::emitters::mcp::validate_safe_defaults;
use crate::storage::Storage;
use anyhow::Result;

/// Run the `compile` command: read specs, validate safe defaults, produce output.
pub fn run(pack_name: &str, storage: impl Storage) -> Result<()> {
    println!("Compiling pack: {pack_name}");

    // 1. Read specs
    let ir = storage.read_specs(pack_name)?;

    // 2. Validate safe defaults on tool policies
    let warnings = validate_safe_defaults(&ir.tool_policies);
    if !warnings.is_empty() {
        println!("\nSafety warnings:");
        for w in &warnings {
            println!("  ! {w}");
        }
    }

    // 3. Write a schema-backed compilation report.
    let report = CompileReport {
        schema_version: "motherforge.compile_report/v0".to_string(),
        pack_name: pack_name.to_string(),
        state: if warnings.is_empty() {
            "COMPILED".to_string()
        } else {
            "COMPILED_WITH_WARNINGS".to_string()
        },
        inputs: vec![format!("specs/{pack_name}/")],
        outputs: vec![format!("packs/{pack_name}/compilation-report.yaml")],
        agent_count: ir.agents.len(),
        skill_count: ir.skills.len(),
        tool_policy_count: ir.tool_policies.len(),
        authority_policy_count: ir.authority_policies.len(),
        testbench_count: ir.testbenches.len(),
        memory_unit_count: ir.memory_units.len(),
        semantic_intent_count: ir.semantic_intents.len(),
        excavated_meaning_count: ir.excavated_meanings.len(),
        action_graph_count: ir.action_graphs.len(),
        structural_edge_count: ir.structural_edges.len(),
        structure_proposal_count: ir.structure_proposals.len(),
        promotion_decision_count: ir.promotion_decisions.len(),
        promotion_event_count: ir.promotion_events.len(),
        verification_rule_count: ir.verification_rules.len(),
        governance_rule_count: ir.governance_rules.len(),
        warnings: warnings.clone(),
        approval_required: false,
        evidence: vec![
            format!("agents={}", ir.agents.len()),
            format!("skills={}", ir.skills.len()),
            format!("tool_policies={}", ir.tool_policies.len()),
            format!("authority_policies={}", ir.authority_policies.len()),
            format!("testbenches={}", ir.testbenches.len()),
            format!("memory_units={}", ir.memory_units.len()),
            format!("semantic_intents={}", ir.semantic_intents.len()),
            format!("excavated_meanings={}", ir.excavated_meanings.len()),
            format!("action_graphs={}", ir.action_graphs.len()),
            format!("structural_edges={}", ir.structural_edges.len()),
            format!("structure_proposals={}", ir.structure_proposals.len()),
            format!("promotion_decisions={}", ir.promotion_decisions.len()),
            format!("promotion_events={}", ir.promotion_events.len()),
            format!("verification_rules={}", ir.verification_rules.len()),
            format!("governance_rules={}", ir.governance_rules.len()),
        ],
        created_at: chrono::Utc::now(),
    };
    let report_yaml = serde_yaml::to_string(&report)?;
    storage.write_pack(
        pack_name,
        &[("compilation-report.yaml".to_string(), report_yaml)],
    )?;

    // 4. Audit
    let decision = if warnings.is_empty() {
        "admitted"
    } else {
        "admitted_with_warnings"
    };
    let event = create_event(
        "compile",
        "motherforge",
        pack_name,
        format!("specs/{pack_name}"),
        format!("packs/{pack_name}"),
        decision,
        format!(
            "agents={}, skills={}, tools={}, authority_policies={}, warnings={}",
            ir.agents.len(),
            ir.skills.len(),
            ir.tool_policies.len(),
            ir.authority_policies.len(),
            warnings.len()
        ),
    );
    storage.write_audit_event(&event)?;

    println!("\nCompiled: {pack_name}");
    println!("  Agents:       {}", ir.agents.len());
    println!("  Skills:       {}", ir.skills.len());
    println!("  Tool Policies: {}", ir.tool_policies.len());
    println!("  Authority Policies: {}", ir.authority_policies.len());
    println!("  Testbenches:   {}", ir.testbenches.len());
    println!("  Memory Units:  {}", ir.memory_units.len());
    println!("  Semantic Intents: {}", ir.semantic_intents.len());
    println!("  Excavated Meanings: {}", ir.excavated_meanings.len());
    println!("  Action Graphs: {}", ir.action_graphs.len());
    println!("  Structural Edges: {}", ir.structural_edges.len());
    println!("  Structure Proposals: {}", ir.structure_proposals.len());
    println!("  Promotion Decisions: {}", ir.promotion_decisions.len());
    println!("  Promotion Events: {}", ir.promotion_events.len());
    println!("  Verification Rules: {}", ir.verification_rules.len());
    println!("  Governance Rules:   {}", ir.governance_rules.len());
    println!("  Warnings:     {}", warnings.len());

    Ok(())
}
