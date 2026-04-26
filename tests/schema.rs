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
        .stdout(predicate::str::contains("authority_policy_count"))
        .stdout(predicate::str::contains("testbench_count"))
        .stdout(predicate::str::contains("memory_unit_count"))
        .stdout(predicate::str::contains("preserved_authority_policies"))
        .stdout(predicate::str::contains("merchant_trust_level"))
        .stdout(predicate::str::contains("proof_contract"))
        .stdout(predicate::str::contains("forget_policy"))
        .stdout(predicate::str::contains("preserved_governance_rules"))
        .stdout(predicate::str::contains("event_count"));
}
