use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::TempDir;

fn setup_workspace(tmp: &TempDir) -> std::path::PathBuf {
    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("init").arg("workspace").current_dir(tmp);
    cmd.assert().success();
    tmp.path().join("workspace").to_path_buf()
}

#[test]
fn test_self_pack_runs_successfully() {
    let tmp = TempDir::new().unwrap();
    let ws = setup_workspace(&tmp);

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("self-pack").current_dir(&ws);
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("self-pack").or(predicate::str::contains("Self-pack")));
}

#[test]
fn test_self_pack_creates_output() {
    let tmp = TempDir::new().unwrap();
    let ws = setup_workspace(&tmp);

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("self-pack").current_dir(&ws);
    cmd.assert().success();

    // Self-pack should create specs/motherforge-self or similar
    let self_spec = ws.join("specs/motherforge-self");
    assert!(
        self_spec.exists() || ws.join("packs/motherforge-self").exists(),
        "Expected self-pack output to exist"
    );
}
