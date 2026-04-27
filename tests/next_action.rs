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
fn test_next_action_requires_validation_report_first() {
    let tmp = TempDir::new().unwrap();
    let ws = setup_workspace(&tmp);

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("new-pack").arg("agent-pack").current_dir(&ws);
    cmd.assert().success();

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("next-action").arg("agent-pack").current_dir(&ws);
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("State: VALIDATION_REPORT_MISSING"))
        .stdout(predicate::str::contains(
            "Command: motherforge validate agent-pack",
        ));

    let report = fs::read_to_string(ws.join("packs/agent-pack/next-action-report.yaml"))
        .expect("next action report should be written");
    assert!(report.contains("schema_version: motherforge.next_action_report/v0"));
    assert!(report.contains("state: VALIDATION_REPORT_MISSING"));
    assert!(report.contains("id: run-validation"));
}

#[test]
fn test_next_action_after_admission_emits_codex() {
    let tmp = TempDir::new().unwrap();
    let ws = setup_workspace(&tmp);

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("new-pack").arg("agent-pack").current_dir(&ws);
    cmd.assert().success();

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("validate").arg("agent-pack").current_dir(&ws);
    cmd.assert().success();

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("next-action").arg("agent-pack").current_dir(&ws);
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("State: PACK_ADMITTED"))
        .stdout(predicate::str::contains(
            "Command: motherforge emit codex agent-pack",
        ));

    let report = fs::read_to_string(ws.join("packs/agent-pack/next-action-report.yaml"))
        .expect("next action report should be written");
    assert!(report.contains("state: PACK_ADMITTED"));
    assert!(report.contains("id: emit-codex-pack"));
    assert!(report.contains("approval_required: false"));
}

#[test]
fn test_next_action_after_codex_emit_emits_claude() {
    let tmp = TempDir::new().unwrap();
    let ws = setup_workspace(&tmp);

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("new-pack").arg("agent-pack").current_dir(&ws);
    cmd.assert().success();

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("validate").arg("agent-pack").current_dir(&ws);
    cmd.assert().success();

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("emit")
        .arg("codex")
        .arg("agent-pack")
        .current_dir(&ws);
    cmd.assert().success();

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("next-action").arg("agent-pack").current_dir(&ws);
    cmd.assert().success().stdout(predicate::str::contains(
        "Command: motherforge emit claude agent-pack",
    ));

    let report = fs::read_to_string(ws.join("packs/agent-pack/next-action-report.yaml"))
        .expect("next action report should be written");
    assert!(report.contains("id: emit-claude-pack"));
}

#[test]
fn test_next_action_after_primary_emits_runs_self_pack_then_closure() {
    let tmp = TempDir::new().unwrap();
    let ws = setup_workspace(&tmp);

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("new-pack").arg("agent-pack").current_dir(&ws);
    cmd.assert().success();

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("validate").arg("agent-pack").current_dir(&ws);
    cmd.assert().success();

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("emit")
        .arg("codex")
        .arg("agent-pack")
        .current_dir(&ws);
    cmd.assert().success();

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("emit")
        .arg("claude")
        .arg("agent-pack")
        .current_dir(&ws);
    cmd.assert().success();

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("next-action").arg("agent-pack").current_dir(&ws);
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Command: motherforge self-pack"));

    let report = fs::read_to_string(ws.join("packs/agent-pack/next-action-report.yaml"))
        .expect("next action report should be written");
    assert!(report.contains("id: run-self-pack"));

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("self-pack").current_dir(&ws);
    cmd.assert().success();

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("next-action").arg("agent-pack").current_dir(&ws);
    cmd.assert().success().stdout(predicate::str::contains(
        "Next Action: Close kernel preservation gaps",
    ));

    let report = fs::read_to_string(ws.join("packs/agent-pack/next-action-report.yaml"))
        .expect("next action report should be written");
    assert!(report.contains("id: close-kernel-preservation"));
}

#[test]
fn test_next_action_after_self_pack_promotes_unresolved_structure_proposal() {
    let tmp = TempDir::new().unwrap();
    let ws = setup_workspace(&tmp);

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("new-pack").arg("proposal-pack").current_dir(&ws);
    cmd.assert().success();

    fs::write(
        ws.join("specs/proposal-pack/proposals.yaml"),
        r#"structural_edges:
  - name: "missing-cli-edge"
    source_ref: "docs/structure-proposal-engine.md"
    source_role: "evidence"
    trust_level: "internal"
    edge_type: "workflow"
    observed_pattern: "Accepted proposal has no promoted artifact yet."
    proposed_structure: "Promote accepted structure into a validated artifact."
    affected_system: "motherforge"
    risk_level: "low"
    value: "keeps self-improvement from staying as chat residue"
    evidence:
      - "docs/structure-proposal-engine.md"
    status: "proposed"
structure_proposals:
  - name: "edge-cli-workflow"
    edge_ref: "missing-cli-edge"
    proposal: "Add CLI workflow later for structure proposal decisions."
    rationale: "Operators need a stable way to promote accepted structure."
    status: "accepted"
    promotion_target: "cli_command"
    validation_gate: "next-action report names unresolved accepted structure"
    required_evidence:
      - "next-action-report.yaml"
    approval_required: false
    denial_reason: null
    recompile_required: true
promotion_decisions:
  - name: "accept-edge-cli-workflow"
    proposal_ref: "edge-cli-workflow"
    status: "accepted"
    decided_by: "test"
    reason: "Accepted for next-action sequencing coverage."
    audit_required: true
    evidence:
      - "test fixture"
promotion_events: []
"#,
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("validate").arg("proposal-pack").current_dir(&ws);
    cmd.assert().success();

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("emit")
        .arg("codex")
        .arg("proposal-pack")
        .current_dir(&ws);
    cmd.assert().success();

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("emit")
        .arg("claude")
        .arg("proposal-pack")
        .current_dir(&ws);
    cmd.assert().success();

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("self-pack").current_dir(&ws);
    cmd.assert().success();

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("next-action").arg("proposal-pack").current_dir(&ws);
    cmd.assert()
        .success()
        .stdout(predicate::str::contains(
            "Next Action: Promote accepted structure proposal 'edge-cli-workflow'",
        ))
        .stdout(predicate::str::contains(
            "Command: edit specs/proposal-pack/proposals.yaml",
        ));

    let report = fs::read_to_string(ws.join("packs/proposal-pack/next-action-report.yaml"))
        .expect("next action report should be written");
    assert!(report.contains("id: promote-structure-proposal-edge-cli-workflow"));
    assert!(report.contains("missing_promotion_event=true"));
    assert!(report.contains("promotion_target=cli_command"));
}
