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
fn test_emit_codex_success() {
    let tmp = TempDir::new().unwrap();
    let ws = setup_workspace(&tmp);

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("new-pack").arg("emit-pack").current_dir(&ws);
    cmd.assert().success();

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("compile").arg("emit-pack").current_dir(&ws);
    cmd.assert().success();

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("emit")
        .arg("codex")
        .arg("emit-pack")
        .current_dir(&ws);
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Emitted"));
}

#[test]
fn test_emit_codex_creates_output_dir() {
    let tmp = TempDir::new().unwrap();
    let ws = setup_workspace(&tmp);

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("new-pack").arg("codex-pack").current_dir(&ws);
    cmd.assert().success();

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("compile").arg("codex-pack").current_dir(&ws);
    cmd.assert().success();

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("emit")
        .arg("codex")
        .arg("codex-pack")
        .current_dir(&ws);
    cmd.assert().success();

    // Output directory should exist
    let out_dir = ws.join("packs/codex-pack/.emitted/codex");
    assert!(
        out_dir.exists(),
        "Expected output dir at: {}",
        out_dir.display()
    );
}

#[test]
fn test_emit_codex_preserves_governance_verification_context_and_permissions() {
    let tmp = TempDir::new().unwrap();
    let ws = setup_workspace(&tmp);

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("new-pack").arg("preserve-pack").current_dir(&ws);
    cmd.assert().success();

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("emit")
        .arg("codex")
        .arg("preserve-pack")
        .current_dir(&ws);
    cmd.assert().success();

    let agents = fs::read_to_string(ws.join("packs/preserve-pack/.emitted/codex/AGENTS.md"))
        .expect("codex AGENTS.md should be emitted");
    assert!(agents.contains("Local-first compile, validate, emit, and audit only"));
    assert!(agents.contains("admission-not-generation"));
    assert!(agents.contains("required-pack-artifacts"));
    assert!(agents.contains("deterministic-output"));
    assert!(agents.contains("scope=Run local verification commands only"));
    assert!(agents.contains("rationale=Required to run local verification commands only."));
    assert!(agents.contains("denial=Shell access requires approval"));
    assert!(agents.contains("no-economic-actions-v0"));
    assert!(agents.contains("action=Spend"));
    assert!(agents.contains("spend_limit=0"));
    assert!(agents.contains("merchant_trust=Unknown"));
    assert!(agents.contains("No spending, billing, refund, subscription"));
    assert!(agents.contains("approval=true"));
    assert!(agents.contains("audit=true"));
    assert!(agents.contains("Economic actions are outside the v0 authority boundary."));
    assert!(agents.contains("Stop and produce a proposal for Alex"));
    assert!(agents.contains("role=Law"));
    assert!(agents.contains("trust=Trusted"));
    assert!(agents.contains("role=Instruction"));
    assert!(agents.contains("trust=Internal"));

    let pack = fs::read_to_string(ws.join("packs/preserve-pack/.emitted/codex/.codex/pack.yaml"))
        .expect("codex pack.yaml should be emitted");
    assert!(pack.contains("authority_policy_count: 1"));
    assert!(pack.contains("verification_rule_count: 2"));
    assert!(pack.contains("governance_rule_count: 2"));
    assert!(pack.contains("context_source_count: 2"));
}

#[test]
fn test_emit_codex_writes_schema_backed_report() {
    let tmp = TempDir::new().unwrap();
    let ws = setup_workspace(&tmp);

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("new-pack").arg("report-pack").current_dir(&ws);
    cmd.assert().success();

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("emit")
        .arg("codex")
        .arg("report-pack")
        .current_dir(&ws);
    cmd.assert().success();

    let report = fs::read_to_string(ws.join("packs/report-pack/emission-report-codex.yaml"))
        .expect("emission report should be written");
    assert!(report.contains("schema_version: motherforge.emission_report/v0"));
    assert!(report.contains("pack_name: report-pack"));
    assert!(report.contains("engine: codex"));
    assert!(report.contains("state: EMITTED"));
    assert!(report.contains("preserved_governance_rules: 2"));
    assert!(report.contains("preserved_verification_rules: 2"));
    assert!(report.contains("preserved_tool_policies: 4"));
    assert!(report.contains("preserved_authority_policies: 1"));
    assert!(report.contains("preserved_context_sources: 2"));
    assert!(report.contains("approval_required: false"));
}
