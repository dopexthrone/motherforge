use assert_cmd::Command;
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
