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

fn write_minimal_proposals(ws: &std::path::Path, pack: &str) {
    fs::write(
        ws.join(format!("specs/{pack}/proposals.yaml")),
        r#"structural_edges:
  - name: "edge-cli"
    source_ref: "docs/structure-proposal-engine.md"
    source_role: "evidence"
    trust_level: "internal"
    edge_type: "workflow"
    observed_pattern: "Proposal decisions need a stable CLI."
    proposed_structure: "Add proposal decide and promote commands."
    affected_system: "motherforge"
    risk_level: "low"
    value: "turns reports into executable local workflow"
    evidence:
      - "docs/structure-proposal-engine.md"
    status: "proposed"
structure_proposals:
  - name: "proposal-cli"
    edge_ref: "edge-cli"
    proposal: "Add local proposal lifecycle commands."
    rationale: "Agents need a machine-readable way to decide and promote structure."
    status: "proposed"
    promotion_target: "cli_command"
    validation_gate: "proposal CLI tests pass"
    required_evidence:
      - "tests/proposal.rs"
    approval_required: false
    denial_reason: null
    recompile_required: true
promotion_decisions: []
promotion_events: []
"#,
    )
    .unwrap();
}

#[test]
fn test_proposal_list_outputs_current_state() {
    let tmp = TempDir::new().unwrap();
    let ws = setup_workspace(&tmp);

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("new-pack").arg("proposal-pack").current_dir(&ws);
    cmd.assert().success();

    write_minimal_proposals(&ws, "proposal-pack");

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("proposal")
        .arg("list")
        .arg("proposal-pack")
        .current_dir(&ws);
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Structural Edges: 1"))
        .stdout(predicate::str::contains("proposal-cli"))
        .stdout(predicate::str::contains("Promotion Events: 0"));
}

#[test]
fn test_proposal_decide_and_promote_update_proposals_yaml() {
    let tmp = TempDir::new().unwrap();
    let ws = setup_workspace(&tmp);

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("new-pack").arg("proposal-pack").current_dir(&ws);
    cmd.assert().success();

    write_minimal_proposals(&ws, "proposal-pack");

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("proposal")
        .arg("decide")
        .arg("proposal-pack")
        .arg("proposal-cli")
        .arg("--status")
        .arg("accepted")
        .arg("--reason")
        .arg("CLI lifecycle is required for report-to-action closure.")
        .arg("--decided-by")
        .arg("test")
        .current_dir(&ws);
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Recorded proposal decision"));

    let proposals = fs::read_to_string(ws.join("specs/proposal-pack/proposals.yaml")).unwrap();
    assert!(proposals.contains("status: accepted"));
    assert!(proposals.contains("decision-proposal-cli"));
    assert!(proposals.contains("CLI lifecycle is required"));

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("proposal")
        .arg("promote")
        .arg("proposal-pack")
        .arg("proposal-cli")
        .arg("--artifact")
        .arg("src/commands/proposal.rs")
        .arg("--validation-report")
        .arg("cargo test --test proposal")
        .arg("--audit-event")
        .arg(".motherforge/audit.jsonl")
        .current_dir(&ws);
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Recorded proposal promotion"));

    let proposals = fs::read_to_string(ws.join("specs/proposal-pack/proposals.yaml")).unwrap();
    assert!(proposals.contains("status: promoted"));
    assert!(proposals.contains("promotion-proposal-cli"));
    assert!(proposals.contains("promoted_artifact: src/commands/proposal.rs"));
}

#[test]
fn test_proposal_promote_requires_accept_decision() {
    let tmp = TempDir::new().unwrap();
    let ws = setup_workspace(&tmp);

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("new-pack").arg("proposal-pack").current_dir(&ws);
    cmd.assert().success();

    write_minimal_proposals(&ws, "proposal-pack");

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("proposal")
        .arg("promote")
        .arg("proposal-pack")
        .arg("proposal-cli")
        .arg("--artifact")
        .arg("src/commands/proposal.rs")
        .arg("--validation-report")
        .arg("cargo test --test proposal")
        .arg("--audit-event")
        .arg(".motherforge/audit.jsonl")
        .current_dir(&ws);
    cmd.assert().failure().stderr(predicate::str::contains(
        "needs an accepted promotion decision before promotion",
    ));
}
