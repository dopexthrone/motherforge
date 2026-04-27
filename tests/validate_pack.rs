use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use tempfile::TempDir;

fn setup_workspace(tmp: &TempDir) -> std::path::PathBuf {
    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("init").arg("workspace").current_dir(tmp);
    cmd.assert().success();
    tmp.path().join("workspace").to_path_buf()
}

#[test]
fn test_validate_runs_on_compiled_pack() {
    let tmp = TempDir::new().unwrap();
    let ws = setup_workspace(&tmp);

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("new-pack").arg("val-pack").current_dir(&ws);
    cmd.assert().success();

    // Compile first
    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("compile").arg("val-pack").current_dir(&ws);
    cmd.assert().success();

    // Then validate
    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("validate").arg("val-pack").current_dir(&ws);
    // Validation may pass or fail depending on validators; we just check it runs
    let output = cmd.output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let combined = format!("{}{}", stdout, stderr);
    assert!(
        output.status.success()
            || combined.contains("Validation")
            || combined.contains("FAIL")
            || combined.contains("WARN"),
        "Expected validation output, got: {}",
        combined
    );
}

#[test]
fn test_validate_outputs_report() {
    let tmp = TempDir::new().unwrap();
    let ws = setup_workspace(&tmp);

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("new-pack").arg("report-pack").current_dir(&ws);
    cmd.assert().success();

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("compile").arg("report-pack").current_dir(&ws);
    cmd.assert().success();

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("validate").arg("report-pack").current_dir(&ws);
    let output = cmd.output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("Validation Report")
            || stdout.contains("Passed")
            || stdout.contains("Failed")
            || stdout.contains("PACK"),
        "Expected validation report in output, got: {}",
        stdout
    );
}

#[test]
fn test_new_pack_default_is_admitted() {
    let tmp = TempDir::new().unwrap();
    let ws = setup_workspace(&tmp);

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("new-pack").arg("governed-pack").current_dir(&ws);
    cmd.assert().success();

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("validate").arg("governed-pack").current_dir(&ws);
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Status: PACK ADMITTED"));

    let report = fs::read_to_string(ws.join("packs/governed-pack/validation-report.yaml"))
        .expect("validation report should be written");
    assert!(
        report.contains("overall_status: admitted"),
        "expected admitted report, got:\n{}",
        report
    );
}

#[test]
fn test_validate_rejects_missing_governance_verification_and_tools() {
    let tmp = TempDir::new().unwrap();
    let ws = setup_workspace(&tmp);
    let spec_dir = ws.join("specs/broken-pack");
    fs::create_dir_all(&spec_dir).unwrap();
    fs::write(
        spec_dir.join("system.yaml"),
        r#"id: "broken-system"
name: "broken-pack"
purpose: "A deliberately incomplete pack."
domain: "test"
target_engines: ["codex"]
authority_boundary: "local test only"
success_criteria:
  - "should be rejected"
operators:
  - "alex"
"#,
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("validate").arg("broken-pack").current_dir(&ws);
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Status: PACK REJECTED"))
        .stdout(predicate::str::contains("No agents defined"))
        .stdout(predicate::str::contains("No verification rules defined"))
        .stdout(predicate::str::contains("No governance rules defined"))
        .stdout(predicate::str::contains("No tool policies defined"));

    let report = fs::read_to_string(ws.join("packs/broken-pack/validation-report.yaml"))
        .expect("validation report should be written for rejected pack");
    assert!(
        report.contains("overall_status: rejected"),
        "expected rejected report, got:\n{}",
        report
    );
}

#[test]
fn test_validate_rejects_local_only_context_leakage() {
    let tmp = TempDir::new().unwrap();
    let ws = setup_workspace(&tmp);

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("new-pack").arg("local-leak-pack").current_dir(&ws);
    cmd.assert().success();

    fs::write(
        ws.join("specs/local-leak-pack/context.yaml"),
        r#"context_sources:
  - name: "private-operating-notes"
    kind: "file"
    path_or_uri: "local/internal-system-cookbook.md"
    trust_level: "internal"
    role: "instruction"
    freshness_policy: "Use for local alignment only."
    admission_policy: "LOCAL_ONLY content must not be emitted."
"#,
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("validate").arg("local-leak-pack").current_dir(&ws);
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Status: PACK REJECTED"))
        .stdout(predicate::str::contains(
            "Pack spec references local-only operating knowledge",
        ));

    let report = fs::read_to_string(ws.join("packs/local-leak-pack/validation-report.yaml"))
        .expect("validation report should be written for rejected pack");
    assert!(
        report.contains("overall_status: rejected"),
        "expected rejected report, got:\n{}",
        report
    );
    assert!(
        report.contains("$.context_sources[0].path_or_uri")
            || report.contains("$.context_sources[0].admission_policy"),
        "expected local leakage path in report, got:\n{}",
        report
    );
}

#[test]
fn test_validate_rejects_high_risk_tool_without_scope() {
    let tmp = TempDir::new().unwrap();
    let ws = setup_workspace(&tmp);

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("new-pack").arg("scope-pack").current_dir(&ws);
    cmd.assert().success();

    let tools_path = ws.join("specs/scope-pack/tools.yaml");
    let tools = fs::read_to_string(&tools_path).unwrap();
    let tools = tools.replace(
        r#"    scope: "Run local verification commands only: cargo fmt --check, cargo clippy, cargo test, and motherforge validation commands.""#,
        r#"    scope: """#,
    );
    fs::write(&tools_path, tools).unwrap();

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("validate").arg("scope-pack").current_dir(&ws);
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Status: PACK REJECTED"))
        .stdout(predicate::str::contains(
            "High-risk tool 'shell' has no scope",
        ));

    let report = fs::read_to_string(ws.join("packs/scope-pack/validation-report.yaml"))
        .expect("validation report should be written for rejected pack");
    assert!(
        report.contains("tool_policies.shell.scope"),
        "expected missing scope path in report, got:\n{}",
        report
    );
}

#[test]
fn test_validate_rejects_payment_tool_without_authority_policy() {
    let tmp = TempDir::new().unwrap();
    let ws = setup_workspace(&tmp);

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("new-pack").arg("payment-pack").current_dir(&ws);
    cmd.assert().success();

    fs::write(
        ws.join("specs/payment-pack/tools.yaml"),
        r#"tool_policies:
  - tool_name: "payment_gateway"
    tool_kind: "commerce"
    allowed: true
    permission_level: "payment"
    scope: "Create payment links for approved invoices."
    human_approval_required: true
    audit_required: true
    network_access: false
    filesystem_access: false
    rationale: "Payment action requested for validation fixture."
    denial_message: "Payment action denied without compiled authority."
"#,
    )
    .unwrap();
    fs::write(
        ws.join("specs/payment-pack/authority.yaml"),
        "authority_policies: []\n",
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("validate").arg("payment-pack").current_dir(&ws);
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Status: PACK REJECTED"))
        .stdout(predicate::str::contains(
            "Economic tool 'payment_gateway' is allowed without an authority policy",
        ));

    let report = fs::read_to_string(ws.join("packs/payment-pack/validation-report.yaml"))
        .expect("validation report should be written for rejected pack");
    assert!(
        report.contains("tool_policies.payment_gateway"),
        "expected economic tool path in report, got:\n{}",
        report
    );
}

#[test]
fn test_validate_rejects_allowed_authority_policy_without_required_bounds() {
    let tmp = TempDir::new().unwrap();
    let ws = setup_workspace(&tmp);

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("new-pack").arg("authority-pack").current_dir(&ws);
    cmd.assert().success();

    fs::write(
        ws.join("specs/authority-pack/authority.yaml"),
        r#"authority_policies:
  - name: "unsafe-spend"
    action_type: "spend"
    allowed: true
    spend_limit: ""
    merchant_trust_level: "unknown"
    scope: ""
    human_approval_required: false
    audit_required: false
    denial_message: ""
    failure_behavior: ""
    dispute_evidence: []
    review_cadence: ""
"#,
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("validate").arg("authority-pack").current_dir(&ws);
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Status: PACK REJECTED"))
        .stdout(predicate::str::contains(
            "Allowed economic authority policy has no spend limit",
        ))
        .stdout(predicate::str::contains(
            "Allowed economic authority policy does not require human approval",
        ))
        .stdout(predicate::str::contains(
            "Allowed economic authority policy does not require audit",
        ))
        .stdout(predicate::str::contains(
            "Allowed economic authority policy targets an unknown or untrusted counterparty",
        ));

    let report = fs::read_to_string(ws.join("packs/authority-pack/validation-report.yaml"))
        .expect("validation report should be written for rejected pack");
    assert!(
        report.contains("authority_policies.unsafe-spend.spend_limit"),
        "expected authority policy path in report, got:\n{}",
        report
    );
}

#[test]
fn test_validate_rejects_self_judged_testbench() {
    let tmp = TempDir::new().unwrap();
    let ws = setup_workspace(&tmp);

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("new-pack")
        .arg("weak-testbench-pack")
        .current_dir(&ws);
    cmd.assert().success();

    fs::write(
        ws.join("specs/weak-testbench-pack/testbench.yaml"),
        r#"testbenches:
  - name: "weak-testbench"
    target: "pack admission"
    positive_fixtures: []
    negative_fixtures: []
    replay_cases: []
    permission_gates: []
    performance_gates: []
    proof_contract: ""
    external_check_required: false
"#,
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("validate")
        .arg("weak-testbench-pack")
        .current_dir(&ws);
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Status: PACK REJECTED"))
        .stdout(predicate::str::contains("has no positive fixtures"))
        .stdout(predicate::str::contains("has no negative fixtures"))
        .stdout(predicate::str::contains("has no proof contract"))
        .stdout(predicate::str::contains("allows self-judged success"));

    let report = fs::read_to_string(ws.join("packs/weak-testbench-pack/validation-report.yaml"))
        .expect("validation report should be written for rejected pack");
    assert!(
        report.contains("testbenches.weak-testbench.external_check_required"),
        "expected testbench path in report, got:\n{}",
        report
    );
}

#[test]
fn test_validate_rejects_unrecallable_memory_unit() {
    let tmp = TempDir::new().unwrap();
    let ws = setup_workspace(&tmp);

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("new-pack").arg("weak-memory-pack").current_dir(&ws);
    cmd.assert().success();

    fs::write(
        ws.join("specs/weak-memory-pack/memory.yaml"),
        r#"memory_units:
  - name: "unclear-memory"
    memory_type: "semantic"
    source_role: "law"
    trust_level: "untrusted"
    source_ref: "unknown"
    recall_trigger: ""
    forget_policy: ""
    promotion_target: ""
    status: "active"
"#,
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("validate").arg("weak-memory-pack").current_dir(&ws);
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Status: PACK REJECTED"))
        .stdout(predicate::str::contains("has no recall trigger"))
        .stdout(predicate::str::contains("has no forget policy"))
        .stdout(predicate::str::contains("has no promotion target"))
        .stdout(predicate::str::contains("has Law role but trust level"));

    let report = fs::read_to_string(ws.join("packs/weak-memory-pack/validation-report.yaml"))
        .expect("validation report should be written for rejected pack");
    assert!(
        report.contains("memory_units.unclear-memory.recall_trigger")
            && report.contains("memory_units.unclear-memory.source_role"),
        "expected memory unit paths in report, got:\n{}",
        report
    );
}

#[test]
fn test_validate_rejects_weak_semantic_authority_interface() {
    let tmp = TempDir::new().unwrap();
    let ws = setup_workspace(&tmp);

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("new-pack")
        .arg("weak-semantic-pack")
        .current_dir(&ws);
    cmd.assert().success();

    fs::write(
        ws.join("specs/weak-semantic-pack/intent.yaml"),
        r#"semantic_intents:
  - name: "empty-intent"
    raw_intent: "do the thing"
    source: "chat"
    semantic_authority: "alex"
    desired_outcome: ""
    authority_boundary: ""
    ambiguity_level: "high"
    confidence: "low"
excavated_meanings:
  - name: "weak-meaning"
    intent_ref: "empty-intent"
    inferred_meaning: "unclear"
    assumptions: []
    non_goals: []
    semantic_questions: []
    confidence: "low"
    promotion_target: "law"
action_graphs:
  - name: "weak-graph"
    meaning_ref: "weak-meaning"
    nodes:
      - id: "send"
        name: "Send outward message"
        action: "send a public message"
        skill_route: ""
        authority_class: "email"
        approval_required: false
        audit_required: false
        validation_gate: ""
        required_evidence: []
        promotion_target: ""
    stop_condition: ""
    report_contract: ""
"#,
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("validate")
        .arg("weak-semantic-pack")
        .current_dir(&ws);
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Status: PACK REJECTED"))
        .stdout(predicate::str::contains("has no desired outcome"))
        .stdout(predicate::str::contains("has no assumptions"))
        .stdout(predicate::str::contains("cannot be promoted as law"))
        .stdout(predicate::str::contains("has no validation gate"))
        .stdout(predicate::str::contains("lacks approval or audit gate"));

    let report = fs::read_to_string(ws.join("packs/weak-semantic-pack/validation-report.yaml"))
        .expect("validation report should be written for rejected pack");
    assert!(
        report.contains("semantic_intents.empty-intent.desired_outcome")
            && report.contains("excavated_meanings.weak-meaning.promotion_target")
            && report.contains("action_graphs.weak-graph.nodes.send.validation_gate"),
        "expected semantic authority paths in report, got:\n{}",
        report
    );
}

#[test]
fn test_validate_rejects_weak_structure_proposal_engine() {
    let tmp = TempDir::new().unwrap();
    let ws = setup_workspace(&tmp);

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("new-pack")
        .arg("weak-proposal-pack")
        .current_dir(&ws);
    cmd.assert().success();

    fs::write(
        ws.join("specs/weak-proposal-pack/proposals.yaml"),
        r#"structural_edges:
  - name: "untrusted-law-edge"
    source_ref: ""
    source_role: "law"
    trust_level: "untrusted"
    edge_type: "validator"
    observed_pattern: ""
    proposed_structure: ""
    affected_system: "motherforge"
    risk_level: "low"
    value: "unknown"
    evidence: []
    status: "accepted"
structure_proposals:
  - name: "unsafe-public-promotion"
    edge_ref: "untrusted-law-edge"
    proposal: "publish automatically"
    rationale: ""
    status: "accepted"
    promotion_target: "public deploy"
    validation_gate: ""
    required_evidence: []
    approval_required: false
    denial_reason: null
    recompile_required: true
  - name: "denied-without-reason"
    edge_ref: "untrusted-law-edge"
    proposal: "deny but forget why"
    rationale: "test denial"
    status: "denied"
    promotion_target: ""
    validation_gate: ""
    required_evidence: []
    approval_required: false
    denial_reason: ""
    recompile_required: false
promotion_decisions:
  - name: "unaudited-decision"
    proposal_ref: "unsafe-public-promotion"
    status: "accepted"
    decided_by: "test"
    reason: ""
    audit_required: false
    evidence: []
promotion_events:
  - name: "hollow-promotion"
    proposal_ref: "unsafe-public-promotion"
    promoted_artifact: ""
    validation_report_ref: ""
    audit_event_ref: ""
    recompile_required: true
    evidence: []
"#,
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("validate")
        .arg("weak-proposal-pack")
        .current_dir(&ws);
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Status: PACK REJECTED"))
        .stdout(predicate::str::contains("has no observed pattern"))
        .stdout(predicate::str::contains("has no proposed structure"))
        .stdout(predicate::str::contains("has Law role but trust level"))
        .stdout(predicate::str::contains("has no validation gate"))
        .stdout(predicate::str::contains("does not require approval"))
        .stdout(predicate::str::contains("has no denial reason"))
        .stdout(predicate::str::contains("does not require audit"))
        .stdout(predicate::str::contains("has no promoted artifact"));

    let report = fs::read_to_string(ws.join("packs/weak-proposal-pack/validation-report.yaml"))
        .expect("validation report should be written for rejected pack");
    assert!(
        report.contains("structural_edges.untrusted-law-edge.observed_pattern")
            && report.contains("structure_proposals.unsafe-public-promotion.validation_gate")
            && report.contains("promotion_events.hollow-promotion.promoted_artifact"),
        "expected structure proposal paths in report, got:\n{}",
        report
    );
}
