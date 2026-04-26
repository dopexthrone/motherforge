//! Validator framework for MotherForge.
//!
//! Each validator implements the `Validator` trait and is executed
//! in sequence by `run_all`. Findings are aggregated into a
//! `ValidationReport`.

use crate::domain::{
    Severity, ValidationFinding, ValidationReport, ValidationStatus, ValidationSummary,
};
use crate::ir::AgentSystemIR;

pub mod completeness;
pub mod engine_compat;
pub mod enterprise;
pub mod security;
pub mod structural;

/// Every validator must be `Send + Sync` so it can be used concurrently.
pub trait Validator: Send + Sync {
    /// Human-readable name of this validator.
    fn name(&self) -> &'static str;

    /// Run the validator against the IR.
    /// Returns zero or more findings. An empty vec means no issues.
    fn validate(&self, ir: &AgentSystemIR) -> Vec<ValidationFinding>;
}

/// Run all registered validators and produce a `ValidationReport`.
pub fn run_all(ir: &AgentSystemIR) -> ValidationReport {
    let validators: Vec<Box<dyn Validator>> = vec![
        Box::new(structural::StructuralValidator),
        Box::new(security::SecurityValidator),
        Box::new(completeness::CompletenessValidator),
        Box::new(engine_compat::EngineCompatValidator),
        Box::new(enterprise::EnterpriseValidator),
    ];

    let mut all_findings: Vec<ValidationFinding> = Vec::new();
    let mut passed: u32 = 0;
    let mut failed: u32 = 0;
    let mut warnings: u32 = 0;

    for v in &validators {
        let findings = v.validate(ir);

        // Each finding is a failed check; each clean validator = 1 passed check
        if findings.is_empty() {
            passed += 1;
        }

        for f in &findings {
            match f.severity {
                Severity::Error | Severity::Critical => failed += 1,
                Severity::Warning => warnings += 1,
                Severity::Info => passed += 1,
            }
        }

        all_findings.extend(findings);
    }

    let overall_status = if failed > 0 {
        ValidationStatus::Rejected
    } else if warnings > 0 {
        ValidationStatus::AdmittedWithWarnings
    } else {
        ValidationStatus::Admitted
    };

    ValidationReport {
        pack_name: ir.system.name.clone(),
        validated_at: chrono::Utc::now(),
        overall_status,
        findings: all_findings,
        summary: ValidationSummary {
            total_checks: passed + failed + warnings,
            passed,
            failed,
            warnings,
            missing: 0,
        },
    }
}
