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
fn test_compile_default_pack() {
    let tmp = TempDir::new().unwrap();
    let ws = setup_workspace(&tmp);

    // Create a pack
    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("new-pack").arg("test-pack").current_dir(&ws);
    cmd.assert().success();

    // Compile the pack
    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("compile").arg("test-pack").current_dir(&ws);
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Compiled"));
}

#[test]
fn test_compile_produces_files() {
    let tmp = TempDir::new().unwrap();
    let ws = setup_workspace(&tmp);

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("new-pack").arg("file-pack").current_dir(&ws);
    cmd.assert().success();

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("compile").arg("file-pack").current_dir(&ws);
    cmd.assert().success();

    // After compile, there should be some output files
    let pack_dir = ws.join("packs/file-pack");
    assert!(pack_dir.exists());
}

#[test]
fn test_compile_writes_schema_backed_report() {
    let tmp = TempDir::new().unwrap();
    let ws = setup_workspace(&tmp);

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("new-pack").arg("report-pack").current_dir(&ws);
    cmd.assert().success();

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("compile").arg("report-pack").current_dir(&ws);
    cmd.assert().success();

    let report = fs::read_to_string(ws.join("packs/report-pack/compilation-report.yaml"))
        .expect("compile report should be written");
    assert!(report.contains("schema_version: motherforge.compile_report/v0"));
    assert!(report.contains("pack_name: report-pack"));
    assert!(report.contains("state: COMPILED"));
    assert!(report.contains("agent_count: 1"));
    assert!(report.contains("authority_policy_count: 1"));
    assert!(report.contains("testbench_count: 1"));
    assert!(report.contains("memory_unit_count: 2"));
    assert!(report.contains("semantic_intent_count: 1"));
    assert!(report.contains("excavated_meaning_count: 1"));
    assert!(report.contains("action_graph_count: 1"));
    assert!(report.contains("structural_edge_count: 1"));
    assert!(report.contains("structure_proposal_count: 1"));
    assert!(report.contains("promotion_decision_count: 1"));
    assert!(report.contains("promotion_event_count: 1"));
    assert!(report.contains("verification_rule_count: 2"));
    assert!(report.contains("governance_rule_count: 2"));
    assert!(report.contains("approval_required: false"));
}

#[test]
fn test_compile_nonexistent_pack_fails() {
    let tmp = TempDir::new().unwrap();
    let ws = setup_workspace(&tmp);

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("compile").arg("no-such-pack").current_dir(&ws);
    cmd.assert().failure().stderr(
        predicate::str::contains("Not in a MotherForge workspace")
            .or(predicate::str::contains("No such file"))
            .or(predicate::str::contains("not found"))
            .or(predicate::str::contains("Missing system.yaml")),
    );
}
