use crate::audit::create_event;
use crate::cli::ProposalDecisionArg;
use crate::domain::{
    PromotionDecision, PromotionEvent, ProposalStatus, StructuralEdge, StructureProposal,
};
use crate::storage::Storage;
use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;

#[derive(Default, Serialize, Deserialize)]
struct ProposalSpec {
    #[serde(default)]
    structural_edges: Vec<StructuralEdge>,
    #[serde(default)]
    structure_proposals: Vec<StructureProposal>,
    #[serde(default)]
    promotion_decisions: Vec<PromotionDecision>,
    #[serde(default)]
    promotion_events: Vec<PromotionEvent>,
}

pub fn list(pack_name: &str, storage: impl Storage) -> Result<()> {
    let spec = read_proposal_spec(pack_name, &storage)?;

    println!("Structure proposals for pack: {pack_name}\n");
    println!("Structural Edges: {}", spec.structural_edges.len());
    for edge in sorted_edges(&spec) {
        println!(
            "  - {} [{:?}] {:?} -> {}",
            edge.name, edge.edge_type, edge.status, edge.proposed_structure
        );
    }

    println!("\nStructure Proposals: {}", spec.structure_proposals.len());
    for proposal in sorted_proposals(&spec) {
        println!(
            "  - {} {:?} -> {}",
            proposal.name, proposal.status, proposal.promotion_target
        );
    }

    println!("\nPromotion Decisions: {}", spec.promotion_decisions.len());
    for decision in sorted_decisions(&spec) {
        println!(
            "  - {} {:?} by {}",
            decision.proposal_ref, decision.status, decision.decided_by
        );
    }

    println!("\nPromotion Events: {}", spec.promotion_events.len());
    for event in sorted_events(&spec) {
        println!("  - {} -> {}", event.proposal_ref, event.promoted_artifact);
    }

    Ok(())
}

pub fn decide(
    pack_name: &str,
    proposal_name: &str,
    status: ProposalDecisionArg,
    reason: &str,
    decided_by: &str,
    storage: impl Storage,
) -> Result<()> {
    if reason.trim().is_empty() {
        bail!("Decision reason cannot be empty");
    }

    let mut spec = read_proposal_spec(pack_name, &storage)?;
    let status = proposal_status(status);
    let proposal = spec
        .structure_proposals
        .iter_mut()
        .find(|proposal| proposal.name == proposal_name)
        .with_context(|| format!("No structure proposal named '{proposal_name}'"))?;

    proposal.status = status.clone();
    if status == ProposalStatus::Denied {
        proposal.denial_reason = Some(reason.to_string());
    }

    let decision_name = format!("decision-{proposal_name}");
    let decision = PromotionDecision {
        name: decision_name.clone(),
        proposal_ref: proposal_name.to_string(),
        status: status.clone(),
        decided_by: decided_by.to_string(),
        reason: reason.to_string(),
        audit_required: true,
        evidence: vec![format!("specs/{pack_name}/proposals.yaml")],
        id: Default::default(),
    };
    upsert_decision(&mut spec, decision);

    write_proposal_spec(pack_name, &storage, &spec)?;
    let event = create_event(
        "proposal-decision",
        "motherforge",
        pack_name,
        format!("specs/{pack_name}/proposals.yaml"),
        format!("specs/{pack_name}/proposals.yaml"),
        "admitted",
        format!("proposal={proposal_name}, status={status:?}"),
    );
    storage.write_audit_event(&event)?;

    println!("Recorded proposal decision: {proposal_name} -> {status:?}");
    println!("Reason: {reason}");

    Ok(())
}

pub fn promote(
    pack_name: &str,
    proposal_name: &str,
    artifact: &str,
    validation_report: &str,
    audit_event: &str,
    storage: impl Storage,
) -> Result<()> {
    if artifact.trim().is_empty()
        || validation_report.trim().is_empty()
        || audit_event.trim().is_empty()
    {
        bail!("Promotion artifact, validation report, and audit event are required");
    }

    let mut spec = read_proposal_spec(pack_name, &storage)?;
    let proposal = spec
        .structure_proposals
        .iter_mut()
        .find(|proposal| proposal.name == proposal_name)
        .with_context(|| format!("No structure proposal named '{proposal_name}'"))?;

    let has_accepted_decision = spec.promotion_decisions.iter().any(|decision| {
        decision.proposal_ref == proposal_name && decision.status == ProposalStatus::Accepted
    });
    if !has_accepted_decision {
        bail!("Proposal '{proposal_name}' needs an accepted promotion decision before promotion");
    }

    proposal.status = ProposalStatus::Promoted;
    for edge in &mut spec.structural_edges {
        if edge.name == proposal.edge_ref {
            edge.status = ProposalStatus::Promoted;
        }
    }

    let event = PromotionEvent {
        name: format!("promotion-{proposal_name}"),
        proposal_ref: proposal_name.to_string(),
        promoted_artifact: artifact.to_string(),
        validation_report_ref: validation_report.to_string(),
        audit_event_ref: audit_event.to_string(),
        recompile_required: proposal.recompile_required,
        evidence: vec![
            artifact.to_string(),
            validation_report.to_string(),
            audit_event.to_string(),
        ],
        id: Default::default(),
    };
    upsert_event(&mut spec, event);

    write_proposal_spec(pack_name, &storage, &spec)?;
    let audit = create_event(
        "proposal-promotion",
        "motherforge",
        pack_name,
        format!("specs/{pack_name}/proposals.yaml"),
        artifact.to_string(),
        "admitted",
        format!("proposal={proposal_name}, artifact={artifact}"),
    );
    storage.write_audit_event(&audit)?;

    println!("Recorded proposal promotion: {proposal_name}");
    println!("Artifact: {artifact}");

    Ok(())
}

fn read_proposal_spec(pack_name: &str, storage: &impl Storage) -> Result<ProposalSpec> {
    let path = storage
        .workspace_root()
        .join("specs")
        .join(pack_name)
        .join("proposals.yaml");
    if !path.exists() {
        return Ok(ProposalSpec::default());
    }
    let raw = fs::read_to_string(&path)
        .with_context(|| format!("Failed to read proposals file: {}", path.display()))?;
    serde_yaml::from_str(&raw)
        .with_context(|| format!("Failed to parse proposals file: {}", path.display()))
}

fn write_proposal_spec(pack_name: &str, storage: &impl Storage, spec: &ProposalSpec) -> Result<()> {
    let path = storage
        .workspace_root()
        .join("specs")
        .join(pack_name)
        .join("proposals.yaml");
    let parent = path
        .parent()
        .with_context(|| format!("No parent directory for {}", path.display()))?;
    fs::create_dir_all(parent)
        .with_context(|| format!("Failed to create proposals parent: {}", parent.display()))?;
    let yaml = serde_yaml::to_string(spec)?;
    fs::write(&path, yaml)
        .with_context(|| format!("Failed to write proposals file: {}", path.display()))?;
    Ok(())
}

fn proposal_status(status: ProposalDecisionArg) -> ProposalStatus {
    match status {
        ProposalDecisionArg::Accepted => ProposalStatus::Accepted,
        ProposalDecisionArg::Denied => ProposalStatus::Denied,
        ProposalDecisionArg::Deferred => ProposalStatus::Deferred,
    }
}

fn upsert_decision(spec: &mut ProposalSpec, decision: PromotionDecision) {
    if let Some(existing) = spec
        .promotion_decisions
        .iter_mut()
        .find(|existing| existing.name == decision.name)
    {
        *existing = decision;
    } else {
        spec.promotion_decisions.push(decision);
    }
}

fn upsert_event(spec: &mut ProposalSpec, event: PromotionEvent) {
    if let Some(existing) = spec
        .promotion_events
        .iter_mut()
        .find(|existing| existing.name == event.name)
    {
        *existing = event;
    } else {
        spec.promotion_events.push(event);
    }
}

fn sorted_edges(spec: &ProposalSpec) -> Vec<&StructuralEdge> {
    let mut edges: Vec<_> = spec.structural_edges.iter().collect();
    edges.sort_by(|a, b| a.name.cmp(&b.name));
    edges
}

fn sorted_proposals(spec: &ProposalSpec) -> Vec<&StructureProposal> {
    let mut proposals: Vec<_> = spec.structure_proposals.iter().collect();
    proposals.sort_by(|a, b| a.name.cmp(&b.name));
    proposals
}

fn sorted_decisions(spec: &ProposalSpec) -> Vec<&PromotionDecision> {
    let mut decisions: Vec<_> = spec.promotion_decisions.iter().collect();
    decisions.sort_by(|a, b| a.name.cmp(&b.name));
    decisions
}

fn sorted_events(spec: &ProposalSpec) -> Vec<&PromotionEvent> {
    let mut events: Vec<_> = spec.promotion_events.iter().collect();
    events.sort_by(|a, b| a.name.cmp(&b.name));
    events
}
