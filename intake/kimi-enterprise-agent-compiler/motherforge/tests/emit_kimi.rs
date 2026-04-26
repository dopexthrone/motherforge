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
fn test_emit_kimi_success() {
    let tmp = TempDir::new().unwrap();
    let ws = setup_workspace(&tmp);

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("new-pack").arg("kimi-pack").current_dir(&ws);
    cmd.assert().success();

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("compile").arg("kimi-pack").current_dir(&ws);
    cmd.assert().success();

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("emit")
        .arg("kimi")
        .arg("kimi-pack")
        .current_dir(&ws);
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Emitted"));
}

#[test]
fn test_emit_kimi_creates_output_dir() {
    let tmp = TempDir::new().unwrap();
    let ws = setup_workspace(&tmp);

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("new-pack").arg("kimi-out-pack").current_dir(&ws);
    cmd.assert().success();

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("compile").arg("kimi-out-pack").current_dir(&ws);
    cmd.assert().success();

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("emit")
        .arg("kimi")
        .arg("kimi-out-pack")
        .current_dir(&ws);
    cmd.assert().success();

    let out_dir = ws.join("packs/kimi-out-pack/.emitted/kimi");
    assert!(
        out_dir.exists(),
        "Expected output dir at: {}",
        out_dir.display()
    );
}
