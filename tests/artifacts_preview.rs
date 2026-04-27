use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn test_artifacts_preview_renders_core_surfaces() {
    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("artifacts").arg("preview");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("MotherForge artifact preview"))
        .stdout(predicate::str::contains("Compiler Cockpit"))
        .stdout(predicate::str::contains("Tool Valve Board"))
        .stdout(predicate::str::contains("Memory Cells"))
        .stdout(predicate::str::contains("System Cartography"))
        .stdout(predicate::str::contains("docs/visual-vocabulary.yaml"));
}
