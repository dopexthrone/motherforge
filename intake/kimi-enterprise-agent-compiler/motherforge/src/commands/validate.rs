use crate::audit::create_event;
use crate::domain::{
    Enforcement, Severity, ValidationFinding, ValidationReport, ValidationStatus, ValidationSummary,
};
use crate::storage::Storage;
use anyhow::Result;

/// Run the `validate` command against a pack.
pub fn run(pack_name: &str, storage: impl Storage) -> Result<()> {
    println!("Validating pack: {pack_name}\n");

    let ir = storage.read_specs(pack_name)?;
    let mut findings: Vec<ValidationFinding> = Vec::new();

    // -- Rule 1: All agents must have non-empty purpose ----------------
    for agent in &ir.agents {
        if agent.purpose.trim().is_empty() {
            findings.push(ValidationFinding {
                path: format!("agents/{}", agent.name),
                problem: format!("Agent '{}' has empty purpose", agent.name),
                severity: Severity::Error,
                remediation: "Add a clear purpose description to the agent".to_string(),
            });
        }
    }

    // -- Rule 2: All agents must have at least one responsibility ------
    for agent in &ir.agents {
        if agent.responsibilities.is_empty() {
            findings.push(ValidationFinding {
                path: format!("agents/{}", agent.name),
                problem: format!("Agent '{}' has no responsibilities", agent.name),
                severity: Severity::Warning,
                remediation: "Define at least one responsibility for the agent".to_string(),
            });
        }
    }

    // -- Rule 3: Governance rules with Block enforcement need escalation
    for rule in &ir.governance_rules {
        if rule.enforcement == Enforcement::Block && rule.escalation.is_empty() {
            findings.push(ValidationFinding {
                path: format!("governance/{}", rule.name),
                problem: format!(
                    "Governance rule '{}' is Blocking but has no escalation path",
                    rule.name
                ),
                severity: Severity::Error,
                remediation: "Add an escalation path to the blocking governance rule".to_string(),
            });
        }
    }

    // -- Rule 4: Shell tool must not be allowed without approval -------
    for policy in &ir.tool_policies {
        if policy.tool_name.to_lowercase() == "shell"
            && policy.allowed
            && !policy.human_approval_required
        {
            findings.push(ValidationFinding {
                path: format!("tools/{}", policy.tool_name),
                problem: "Shell tool is allowed without human approval".to_string(),
                severity: Severity::Critical,
                remediation: "Require human approval for shell tool access".to_string(),
            });
        }
    }

    // -- Rule 5: Network tool must not be allowed without approval -----
    for policy in &ir.tool_policies {
        if policy.tool_name.to_lowercase() == "network"
            && policy.allowed
            && !policy.human_approval_required
        {
            findings.push(ValidationFinding {
                path: format!("tools/{}", policy.tool_name),
                problem: "Network tool is allowed without human approval".to_string(),
                severity: Severity::Critical,
                remediation: "Require human approval for network tool access".to_string(),
            });
        }
    }

    // -- Rule 6: At least one verification rule should exist -----------
    if ir.verification_rules.is_empty() {
        findings.push(ValidationFinding {
            path: "verification".to_string(),
            problem: "No verification rules defined".to_string(),
            severity: Severity::Warning,
            remediation: "Add at least one verification rule for pack integrity".to_string(),
        });
    }

    // -- Rule 7: At least one governance rule should exist -------------
    if ir.governance_rules.is_empty() {
        findings.push(ValidationFinding {
            path: "governance".to_string(),
            problem: "No governance rules defined".to_string(),
            severity: Severity::Warning,
            remediation: "Add governance rules to constrain agent behavior".to_string(),
        });
    }

    // -- Rule 8: Verification rules should have remediation text ------
    for rule in &ir.verification_rules {
        if rule.remediation.trim().is_empty() {
            findings.push(ValidationFinding {
                path: format!("verification/{}", rule.name),
                problem: format!("Verification rule '{}' has no remediation text", rule.name),
                severity: Severity::Warning,
                remediation: "Add remediation instructions for when this rule fails".to_string(),
            });
        }
    }

    // -- Rule 9: Agent names must be unique ---------------------------
    {
        let mut seen = std::collections::HashSet::new();
        for agent in &ir.agents {
            if !seen.insert(agent.name.clone()) {
                findings.push(ValidationFinding {
                    path: format!("agents/{}", agent.name),
                    problem: format!("Duplicate agent name '{}'", agent.name),
                    severity: Severity::Error,
                    remediation: "Rename the agent to ensure unique identifiers".to_string(),
                });
            }
        }
    }

    // -- Summary computation -------------------------------------------
    let failed = findings
        .iter()
        .filter(|f| matches!(f.severity, Severity::Error | Severity::Critical))
        .count() as u32;
    let warnings = findings
        .iter()
        .filter(|f| matches!(f.severity, Severity::Warning))
        .count() as u32;
    let passed = 9u32 - failed - warnings;

    let status = if failed > 0 {
        ValidationStatus::Rejected
    } else if warnings > 0 {
        ValidationStatus::AdmittedWithWarnings
    } else {
        ValidationStatus::Admitted
    };

    let summary = ValidationSummary {
        total_checks: 9,
        passed,
        failed,
        warnings,
        missing: 0,
    };

    let report = ValidationReport {
        pack_name: pack_name.to_string(),
        validated_at: chrono::Utc::now(),
        overall_status: status.clone(),
        findings: findings.clone(),
        summary,
    };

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
