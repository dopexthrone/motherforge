use crate::audit::create_event;
use crate::domain::{NextAction, NextActionReport, ProposalStatus, ValidationStatus};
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
    } else if let Some((approval_required, next_action, stop_condition, proposal_evidence)) =
        structure_proposal_next_action(pack_name, &ir)
    {
        evidence.extend(proposal_evidence);
        (
            validation_state_label(&validation.overall_status),
            approval_required,
            next_action,
            stop_condition,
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

fn structure_proposal_next_action(
    pack_name: &str,
    ir: &crate::ir::AgentSystemIR,
) -> Option<(bool, NextAction, String, Vec<String>)> {
    let mut proposals = ir.structure_proposals.clone();
    proposals.sort_by(|a, b| a.name.cmp(&b.name));

    for proposal in proposals
        .iter()
        .filter(|proposal| proposal.status == ProposalStatus::Accepted)
    {
        let has_decision = ir.promotion_decisions.iter().any(|decision| {
            decision.proposal_ref == proposal.name || decision.proposal_ref == proposal.edge_ref
        });
        if !has_decision {
            return Some((
                proposal.approval_required,
                NextAction {
                    id: format!("decide-structure-proposal-{}", proposal.name),
                    title: format!("Record decision for structure proposal '{}'", proposal.name),
                    command: format!("edit specs/{pack_name}/proposals.yaml"),
                    rationale: "Accepted structure must have an explicit promotion decision before it can be promoted or used as system truth.".to_string(),
                    expected_evidence: vec![
                        format!("specs/{pack_name}/proposals.yaml"),
                        format!("promotion decision for {}", proposal.name),
                    ],
                },
                "Stop if the decision would change AXIOMS, grant high-risk authority, or bypass validation.".to_string(),
                vec![
                    format!("structure_proposal={}", proposal.name),
                    "missing_promotion_decision=true".to_string(),
                ],
            ));
        }

        let has_promotion = ir.promotion_events.iter().any(|event| {
            event.proposal_ref == proposal.name || event.proposal_ref == proposal.edge_ref
        });
        if !has_promotion {
            return Some((
                proposal.approval_required,
                NextAction {
                    id: format!("promote-structure-proposal-{}", proposal.name),
                    title: format!("Promote accepted structure proposal '{}'", proposal.name),
                    command: format!("edit specs/{pack_name}/proposals.yaml"),
                    rationale: "Accepted is not promoted. The proposal must become a real artifact with validation and audit evidence before it can guide future work.".to_string(),
                    expected_evidence: vec![
                        proposal.promotion_target.clone(),
                        proposal.validation_gate.clone(),
                        format!("promotion event for {}", proposal.name),
                        format!("packs/{pack_name}/validation-report.yaml"),
                    ],
                },
                "Stop if promotion evidence is missing, validation fails, or the promoted artifact expands beyond local-first compiler scope.".to_string(),
                vec![
                    format!("structure_proposal={}", proposal.name),
                    format!("promotion_target={}", proposal.promotion_target),
                    "missing_promotion_event=true".to_string(),
                ],
            ));
        }
    }

    let mut edges = ir.structural_edges.clone();
    edges.sort_by(|a, b| a.name.cmp(&b.name));
    for edge in edges
        .iter()
        .filter(|edge| edge.status == ProposalStatus::Proposed)
    {
        let has_proposal = ir.structure_proposals.iter().any(|proposal| {
            proposal.edge_ref == edge.name || proposal.edge_ref == edge.id.to_string()
        });
        if !has_proposal {
            return Some((
                false,
                NextAction {
                    id: format!("propose-structural-edge-{}", edge.name),
                    title: format!("Create proposal for structural edge '{}'", edge.name),
                    command: format!("edit specs/{pack_name}/proposals.yaml"),
                    rationale: "Surfaced structural edges should either become explicit proposals or remain only evidence; they must not silently become law.".to_string(),
                    expected_evidence: vec![
                        format!("specs/{pack_name}/proposals.yaml"),
                        format!("structure proposal for {}", edge.name),
                    ],
                },
                "Stop if the edge source is untrusted, lacks evidence, or would require a new AXIOMS delta.".to_string(),
                vec![
                    format!("structural_edge={}", edge.name),
                    "missing_structure_proposal=true".to_string(),
                ],
            ));
        }
    }

    None
}
