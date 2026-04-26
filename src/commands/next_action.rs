use crate::audit::create_event;
use crate::domain::{NextAction, NextActionReport, ValidationStatus};
use crate::storage::Storage;
use crate::validators;
use anyhow::Result;

/// Run the `next-action` command: write the next machine-readable continuation step.
pub fn run(pack_name: &str, storage: impl Storage) -> Result<()> {
    println!("Computing next action for pack: {pack_name}\n");

    let ir = storage.read_specs(pack_name)?;
    let mut validation = validators::run_all(&ir);
    validation.pack_name = pack_name.to_string();

    let pack_dir = storage.workspace_root().join("packs").join(pack_name);
    let validation_report_path = pack_dir.join("validation-report.yaml");
    let validation_report_exists = validation_report_path.exists();
    let audit_events = storage.read_audit_events(pack_name)?;

    let mut evidence = vec![
        format!("specs/{pack_name}/system.yaml"),
        format!("fresh_validation_status={:?}", validation.overall_status),
        format!("audit_events={}", audit_events.len()),
    ];
    if validation_report_exists {
        evidence.push(format!("packs/{pack_name}/validation-report.yaml"));
    }

    let (state, approval_required, next_action, stop_condition) = if !validation_report_exists {
        (
            "VALIDATION_REPORT_MISSING".to_string(),
            false,
            NextAction {
                id: "run-validation".to_string(),
                title: "Run pack validation".to_string(),
                command: format!("motherforge validate {pack_name}"),
                rationale: "Agents cannot continue safely until an admission report exists."
                    .to_string(),
                expected_evidence: vec![format!("packs/{pack_name}/validation-report.yaml")],
            },
            "Stop if validation cannot write a report.".to_string(),
        )
    } else if validation.overall_status == ValidationStatus::Rejected {
        (
            "PACK_REJECTED".to_string(),
            false,
            NextAction {
                id: "repair-validation-findings".to_string(),
                title: "Repair validation findings".to_string(),
                command: format!("motherforge validate {pack_name}"),
                rationale: "Rejected packs cannot be emitted or handed to executors.".to_string(),
                expected_evidence: vec![
                    "updated specs".to_string(),
                    format!("packs/{pack_name}/validation-report.yaml"),
                    "PACK_ADMITTED or PACK_ADMITTED_WITH_WARNINGS".to_string(),
                ],
            },
            "Stop when findings require a new law, production access, secrets, payment, email, deployment, DNS, or live outward action.".to_string(),
        )
    } else if !has_emit_event(&audit_events, "codex") {
        (
            validation_state_label(&validation.overall_status),
            false,
            NextAction {
                id: "emit-codex-pack".to_string(),
                title: "Emit Codex executor pack".to_string(),
                command: format!("motherforge emit codex {pack_name}"),
                rationale: "Codex is a primary executor and needs a runtime-specific admitted pack."
                    .to_string(),
                expected_evidence: vec![
                    format!("packs/{pack_name}/.emitted/codex/AGENTS.md"),
                    "emit audit event".to_string(),
                ],
            },
            "Stop if the Codex emitter drops governance, verification, permissions, or context role evidence.".to_string(),
        )
    } else if !has_emit_event(&audit_events, "claude") {
        (
            validation_state_label(&validation.overall_status),
            false,
            NextAction {
                id: "emit-claude-pack".to_string(),
                title: "Emit Claude executor pack".to_string(),
                command: format!("motherforge emit claude {pack_name}"),
                rationale:
                    "Claude Code is a primary executor and needs a runtime-specific admitted pack."
                        .to_string(),
                expected_evidence: vec![
                    format!("packs/{pack_name}/.emitted/claude/CLAUDE.md"),
                    "emit audit event".to_string(),
                ],
            },
            "Stop if the Claude emitter drops governance, verification, permissions, or context role evidence.".to_string(),
        )
    } else if !storage
        .workspace_root()
        .join("packs/motherforge-self")
        .exists()
    {
        (
            validation_state_label(&validation.overall_status),
            false,
            NextAction {
                id: "run-self-pack".to_string(),
                title: "Generate MotherForge self-pack".to_string(),
                command: "motherforge self-pack".to_string(),
                rationale: "The pack has validation and primary executor emissions; the next compounding move is to keep the compiler self-hosting path current.".to_string(),
                expected_evidence: vec![
                    "packs/motherforge-self/".to_string(),
                    "self-pack audit event".to_string(),
                ],
            },
            "Stop if self-pack output cannot be validated or if the next slice expands beyond local-first compiler scope.".to_string(),
        )
    } else {
        (
            validation_state_label(&validation.overall_status),
            false,
            NextAction {
                id: "close-kernel-preservation".to_string(),
                title: "Close kernel preservation gaps".to_string(),
                command:
                    "cargo test --test emit_codex && cargo test --test emit_claude && cargo test --test next_action"
                        .to_string(),
                rationale: "Validation, primary executor emissions, and self-pack evidence exist; the next closure task is preserving law across emitted artifacts and headless handoff reports.".to_string(),
                expected_evidence: vec![
                    "emitter preservation tests pass".to_string(),
                    "next-action sequence tests pass".to_string(),
                    "./scripts/final-verify.sh passes".to_string(),
                ],
            },
            "Stop if emitted artifacts drop governance, verification, permissions, context role/trust, or authority boundary.".to_string(),
        )
    };

    let report = NextActionReport {
        schema_version: "motherforge.next_action_report/v0".to_string(),
        pack_name: pack_name.to_string(),
        state: state.clone(),
        inputs: vec![
            format!("specs/{pack_name}/"),
            format!("packs/{pack_name}/validation-report.yaml"),
            ".motherforge/audit.jsonl".to_string(),
            "docs/failure-ledger.md".to_string(),
            "docs/master-roadmap.md".to_string(),
        ],
        outputs: vec![format!("packs/{pack_name}/next-action-report.yaml")],
        findings: validation.findings,
        approval_required,
        next_action,
        evidence,
        stop_condition,
        created_at: chrono::Utc::now(),
    };

    let report_yaml = serde_yaml::to_string(&report)?;
    storage.write_pack(
        pack_name,
        &[("next-action-report.yaml".to_string(), report_yaml)],
    )?;

    let event = create_event(
        "next-action",
        "motherforge",
        pack_name,
        format!("specs/{pack_name}"),
        format!("packs/{pack_name}/next-action-report.yaml"),
        "admitted",
        format!("state={}, next_action={}", state, report.next_action.id),
    );
    storage.write_audit_event(&event)?;

    println!("State: {}", report.state);
    println!("Next Action: {}", report.next_action.title);
    println!("Command: {}", report.next_action.command);
    println!("Approval Required: {}", report.approval_required);
    println!("Stop Condition: {}", report.stop_condition);

    Ok(())
}

fn has_emit_event(events: &[crate::domain::AuditEvent], engine: &str) -> bool {
    events
        .iter()
        .any(|event| event.action == "emit" && event.reason.contains(&format!("engine={engine}")))
}

fn validation_state_label(status: &ValidationStatus) -> String {
    match status {
        ValidationStatus::Admitted => "PACK_ADMITTED".to_string(),
        ValidationStatus::AdmittedWithWarnings => "PACK_ADMITTED_WITH_WARNINGS".to_string(),
        ValidationStatus::Rejected => "PACK_REJECTED".to_string(),
        ValidationStatus::Pending => "PACK_PENDING".to_string(),
    }
}
