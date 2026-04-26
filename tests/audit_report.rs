use assert_cmd::Command;
use std::fs;
use tempfile::TempDir;

fn setup_workspace(tmp: &TempDir) -> std::path::PathBuf {
    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("init").arg("workspace").current_dir(tmp);
    cmd.assert().success();
    tmp.path().join("workspace").to_path_buf()
}

#[test]
fn test_audit_writes_schema_backed_report() {
    let tmp = TempDir::new().unwrap();
    let ws = setup_workspace(&tmp);

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("new-pack").arg("audit-pack").current_dir(&ws);
    cmd.assert().success();

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("validate").arg("audit-pack").current_dir(&ws);
    cmd.assert().success();

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("audit").arg("audit-pack").current_dir(&ws);
    cmd.assert().success();

    let report = fs::read_to_string(ws.join("packs/audit-pack/audit-query-report.yaml"))
        .expect("audit query report should be written");
    assert!(report.contains("schema_version: motherforge.audit_query_report/v0"));
    assert!(report.contains("pack_name: audit-pack"));
    assert!(report.contains("state: AUDIT_READ"));
    assert!(report.contains("event_count: 1"));
    assert!(report.contains("approval_required: false"));
    assert!(report.contains("action: validate"));
}
