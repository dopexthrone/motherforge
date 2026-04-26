use crate::audit::create_event;
use crate::domain::{Severity, ValidationStatus};
use crate::storage::Storage;
use crate::validators;
use anyhow::Result;

/// Run the `validate` command against a pack.
pub fn run(pack_name: &str, storage: impl Storage) -> Result<()> {
    println!("Validating pack: {pack_name}\n");

    let ir = storage.read_specs(pack_name)?;
    let mut report = validators::run_all(&ir);
    report.pack_name = pack_name.to_string();
    let status = report.overall_status.clone();
    let findings = report.findings.clone();
    let failed = report.summary.failed;
    let warnings = report.summary.warnings;
    let passed = report.summary.passed;

    // Write validation report to pack directory
    let report_yaml = serde_yaml::to_string(&report)?;
    storage.write_pack(
        pack_name,
        &[("validation-report.yaml".to_string(), report_yaml)],
    )?;

    // -- Print output --------------------------------------------------
    match status {
        ValidationStatus::Admitted => {
            println!("Status: PACK ADMITTED");
        }
        ValidationStatus::AdmittedWithWarnings => {
            println!("Status: PACK ADMITTED WITH WARNINGS");
        }
        ValidationStatus::Rejected => {
            println!("Status: PACK REJECTED");
        }
        _ => {
            println!("Status: {:?}", status);
        }
    }
    println!();
    println!(
        "Summary: {} passed, {} failed, {} warnings, {} missing",
        report.summary.passed,
        report.summary.failed,
        report.summary.warnings,
        report.summary.missing,
    );

    if !findings.is_empty() {
        println!();
        for finding in &findings {
            let severity_label = match finding.severity {
                Severity::Info => "INFO",
                Severity::Warning => "WARNING",
                Severity::Error => "ERROR",
                Severity::Critical => "CRITICAL",
            };
            println!("  [{severity_label}] {}", finding.problem);
            println!("    Path: {}", finding.path);
            println!("    Fix:  {}", finding.remediation);
            println!();
        }
    }

    // -- Audit --------------------------------------------------------
    let decision = match status {
        ValidationStatus::Admitted => "admitted",
        ValidationStatus::AdmittedWithWarnings => "admitted_with_warnings",
        ValidationStatus::Rejected => "rejected",
        _ => "unknown",
    };
    let event = create_event(
        "validate",
        "motherforge",
        pack_name,
        format!("specs/{pack_name}"),
        format!("packs/{pack_name}/validation-report.yaml"),
        decision,
        format!("failed={failed}, warnings={warnings}, passed={passed}"),
    );
    storage.write_audit_event(&event)?;

    Ok(())
}
