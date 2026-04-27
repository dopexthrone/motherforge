use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn test_schema_includes_next_action_report() {
    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("schema");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("--- NextActionReport ---"))
        .stdout(predicate::str::contains("schema_version"))
        .stdout(predicate::str::contains("next_action"))
        .stdout(predicate::str::contains("approval_required"))
        .stdout(predicate::str::contains("stop_condition"));
}

#[test]
fn test_schema_includes_compile_emit_and_audit_reports() {
    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("schema");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("--- CompileReport ---"))
        .stdout(predicate::str::contains("--- EmissionReport ---"))
        .stdout(predicate::str::contains("--- AuditQueryReport ---"))
        .stdout(predicate::str::contains(
            "--- AgentEconomicAuthorityPolicy ---",
        ))
        .stdout(predicate::str::contains("--- Testbench ---"))
        .stdout(predicate::str::contains("--- MemoryUnit ---"))
        .stdout(predicate::str::contains("--- SemanticIntent ---"))
        .stdout(predicate::str::contains("--- ExcavatedMeaning ---"))
        .stdout(predicate::str::contains("--- ActionGraph ---"))
        .stdout(predicate::str::contains("--- StructuralEdge ---"))
        .stdout(predicate::str::contains("--- StructureProposal ---"))
        .stdout(predicate::str::contains("--- PromotionDecision ---"))
        .stdout(predicate::str::contains("--- PromotionEvent ---"))
        .stdout(predicate::str::contains("--- SystemGraph ---"))
        .stdout(predicate::str::contains("--- GraphNode ---"))
        .stdout(predicate::str::contains("--- GraphEdge ---"))
        .stdout(predicate::str::contains("--- HealthSignal ---"))
        .stdout(predicate::str::contains(
            "--- BuildSurfaceRecommendation ---",
        ))
        .stdout(predicate::str::contains("authority_policy_count"))
        .stdout(predicate::str::contains("testbench_count"))
        .stdout(predicate::str::contains("memory_unit_count"))
        .stdout(predicate::str::contains("semantic_intent_count"))
        .stdout(predicate::str::contains("excavated_meaning_count"))
        .stdout(predicate::str::contains("action_graph_count"))
        .stdout(predicate::str::contains("structural_edge_count"))
        .stdout(predicate::str::contains("structure_proposal_count"))
        .stdout(predicate::str::contains("promotion_decision_count"))
        .stdout(predicate::str::contains("promotion_event_count"))
        .stdout(predicate::str::contains("preserved_authority_policies"))
        .stdout(predicate::str::contains("merchant_trust_level"))
        .stdout(predicate::str::contains("proof_contract"))
        .stdout(predicate::str::contains("forget_policy"))
        .stdout(predicate::str::contains("desired_outcome"))
        .stdout(predicate::str::contains("validation_gate"))
        .stdout(predicate::str::contains("proposed_structure"))
        .stdout(predicate::str::contains("promotion_target"))
        .stdout(predicate::str::contains("promoted_artifact"))
        .stdout(predicate::str::contains("overall_health"))
        .stdout(predicate::str::contains("health_reason"))
        .stdout(predicate::str::contains("owner_agent"))
        .stdout(predicate::str::contains("command"))
        .stdout(predicate::str::contains("target_node"))
        .stdout(predicate::str::contains("preserved_governance_rules"))
        .stdout(predicate::str::contains("event_count"));
}
