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
