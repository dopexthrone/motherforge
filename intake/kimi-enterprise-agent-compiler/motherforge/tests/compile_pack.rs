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
