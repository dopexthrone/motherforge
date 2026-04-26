use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use tempfile::TempDir;

#[test]
fn test_init_creates_workspace() {
    let tmp = TempDir::new().unwrap();
    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("init").arg("test-project").current_dir(&tmp);
    cmd.assert().success();

    let ws = tmp.path().join("test-project");
    assert!(ws.join(".motherforge/config.yaml").exists());
    assert!(ws.join("packs").is_dir());
    assert!(ws.join("specs").is_dir());
}

#[test]
fn test_init_output_contains_project_name() {
    let tmp = TempDir::new().unwrap();
    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("init").arg("my-app").current_dir(&tmp);
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("my-app"));
}

#[test]
fn test_init_creates_config_with_version() {
    let tmp = TempDir::new().unwrap();
    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("init").arg("versioned").current_dir(&tmp);
    cmd.assert().success();

    let config_path = tmp.path().join("versioned/.motherforge/config.yaml");
    let config = fs::read_to_string(config_path).unwrap();
    assert!(config.contains("version"));
    assert!(config.contains("project: versioned"));
}
