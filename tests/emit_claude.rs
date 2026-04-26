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
fn test_emit_claude_success() {
    let tmp = TempDir::new().unwrap();
    let ws = setup_workspace(&tmp);

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("new-pack").arg("claude-pack").current_dir(&ws);
    cmd.assert().success();

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("compile").arg("claude-pack").current_dir(&ws);
    cmd.assert().success();

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("emit")
        .arg("claude")
        .arg("claude-pack")
        .current_dir(&ws);
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Emitted"));
}

#[test]
fn test_emit_claude_creates_output_dir() {
    let tmp = TempDir::new().unwrap();
    let ws = setup_workspace(&tmp);

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("new-pack").arg("claude-out-pack").current_dir(&ws);
    cmd.assert().success();

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("compile").arg("claude-out-pack").current_dir(&ws);
    cmd.assert().success();

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("emit")
        .arg("claude")
        .arg("claude-out-pack")
        .current_dir(&ws);
    cmd.assert().success();

    let out_dir = ws.join("packs/claude-out-pack/.emitted/claude");
    assert!(
        out_dir.exists(),
        "Expected output dir at: {}",
        out_dir.display()
    );
}

#[test]
fn test_emit_claude_preserves_governance_verification_context_and_permissions() {
    let tmp = TempDir::new().unwrap();
    let ws = setup_workspace(&tmp);

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("new-pack").arg("preserve-pack").current_dir(&ws);
    cmd.assert().success();

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("emit")
        .arg("claude")
        .arg("preserve-pack")
        .current_dir(&ws);
    cmd.assert().success();

    let claude = fs::read_to_string(ws.join("packs/preserve-pack/.emitted/claude/CLAUDE.md"))
        .expect("CLAUDE.md should be emitted");
    assert!(claude.contains("Local-first compile, validate, emit, and audit only"));
    assert!(claude.contains("admission-not-generation"));
    assert!(claude.contains("required-pack-artifacts"));
    assert!(claude.contains("deterministic-output"));
    assert!(claude.contains("Scope: Run local verification commands only"));
    assert!(claude.contains("Rationale: Required to run local verification commands only."));
    assert!(claude.contains("Denial: Shell access requires approval"));
    assert!(claude.contains("no-economic-actions-v0"));
    assert!(claude.contains("action: Spend"));
    assert!(claude.contains("Spend Limit: 0"));
    assert!(claude.contains("Merchant Trust: Unknown"));
    assert!(claude.contains("No spending, billing, refund, subscription"));
    assert!(claude.contains("Human Approval Required: true"));
    assert!(claude.contains("Audit Required: true"));
    assert!(claude.contains("Economic actions are outside the v0 authority boundary."));
    assert!(claude.contains("Stop and produce a proposal for Alex"));
    assert!(claude.contains("role=Law"));
    assert!(claude.contains("trust=Trusted"));
    assert!(claude.contains("role=Instruction"));
    assert!(claude.contains("trust=Internal"));
}
