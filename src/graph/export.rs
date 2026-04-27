use crate::audit::create_event;
use crate::domain::{
    BuildSurfaceRecommendation, GraphEdge, GraphGauge, GraphHealthState, GraphNode, HealthSignal,
    SystemGraph, ValidationReport, ValidationStatus,
};
use crate::storage::Storage;
use anyhow::{Context, Result};
use chrono::{Duration, Utc};
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

pub const GRAPH_JSON_PATH: &str = ".motherforge/control-room/system-graph.json";
pub const GRAPH_MD_PATH: &str = ".motherforge/control-room/system-graph.md";
pub const BUILD_SURFACES_JSON_PATH: &str = ".motherforge/control-room/build-surfaces.json";

pub fn export(storage: &impl Storage) -> Result<SystemGraph> {
    let graph = build(storage)?;
    write_artifacts(storage.workspace_root(), &graph)?;
    storage.write_audit_event(&create_event(
        "graph_export",
        "motherforge",
        "control-room",
        "specs,packs,audit",
        GRAPH_JSON_PATH,
        "admitted",
        format!(
            "nodes={}, edges={}, health={:?}",
            graph.nodes.len(),
            graph.edges.len(),
            graph.overall_health
        ),
    ))?;
    Ok(graph)
}

pub fn build(storage: &impl Storage) -> Result<SystemGraph> {
    let mut nodes = Vec::new();
    let mut edges = Vec::new();
    let mut health_signals = Vec::new();
    let mut recommendations = Vec::new();
    let mut gauges = GaugeCounts::default();
    let mut edge_ids = BTreeSet::new();
    let pack_names = storage.list_packs()?;

    push_node(
        &mut nodes,
        GraphNode {
            id: "system:motherlabs".into(),
            label: "Motherlabs".into(),
            node_type: "ecosystem".into(),
            layer: "ecosystem".into(),
            health: GraphHealthState::Blue,
            health_reason: "ecosystem root is a boundary node, not a compiler artifact".into(),
            summary: "Company, ambition, and full agentic operating ecosystem.".into(),
            evidence: vec![
                "AGENTS.md".into(),
                "docs/system-closure-and-control-room.md".into(),
            ],
            risks: vec!["must not collapse into MotherForge or the graph UI".into()],
            gates: vec!["entity boundaries stay explicit".into()],
            recommendation: None,
        },
    );
    push_node(
        &mut nodes,
        GraphNode {
            id: "system:internal-operating-system".into(),
            label: "Internal Operating System".into(),
            node_type: "internal_system".into(),
            layer: "governance_runtime".into(),
            health: GraphHealthState::Yellow,
            health_reason: "ambient governance layer is partially specified and still being compiled".into(),
            summary: "Governance, memory, skills, automations, reports, task routing, and agent coordination.".into(),
            evidence: vec![
                "docs/system-cookbook.md".into(),
                "docs/automation-candidates.md".into(),
                "memory/axioms.md".into(),
            ],
            risks: vec!["must stay distinct from MotherForge compiler kernel".into()],
            gates: vec!["recipes, skills, automations, and reports remain classified".into()],
            recommendation: Some("Compile internal operating system health as a separate graph plane.".into()),
        },
    );
    push_node(
        &mut nodes,
        GraphNode {
            id: "system:motherforge".into(),
            label: "MotherForge".into(),
            node_type: "internal_system".into(),
            layer: "compiler".into(),
            health: GraphHealthState::Green,
            health_reason: "compiler laws and local evidence are present".into(),
            summary: "Local-first compiler kernel.".into(),
            evidence: vec!["AGENTS.md".into(), "memory/axioms.md".into()],
            risks: vec![],
            gates: vec!["validators".into(), "audit".into()],
            recommendation: None,
        },
    );
    push_node(
        &mut nodes,
        GraphNode {
            id: "system:control-room-graph".into(),
            label: "Control Room Graph".into(),
            node_type: "inspector".into(),
            layer: "control_room".into(),
            health: GraphHealthState::Yellow,
            health_reason: "inspector exists, but ecosystem separation is still being calibrated"
                .into(),
            summary: "Visual ecosystem inspector over compiled truth; not a source of truth."
                .into(),
            evidence: vec![
                ".motherforge/control-room/system-graph.json".into(),
                "src/graph/export.rs".into(),
            ],
            risks: vec!["must not become MotherForge or Motherlabs authority".into()],
            gates: vec![
                "reads truth artifacts only".into(),
                "no mutation controls in v0".into(),
            ],
            recommendation: Some("Keep title and node model ecosystem-scoped.".into()),
        },
    );
    push_node(
        &mut nodes,
        GraphNode {
            id: "system:ada-mother".into(),
            label: "Ada / Mother".into(),
            node_type: "internal_system".into(),
            layer: "future_workbench".into(),
            health: GraphHealthState::Blue,
            health_reason: "downstream product surface, not a v0 execution dependency".into(),
            summary: "Future compiler product and local workbench.".into(),
            evidence: vec!["docs/system-closure-and-control-room.md".into()],
            risks: vec!["not implemented in MotherForge v0".into()],
            gates: vec!["compiler admission before product claim".into()],
            recommendation: Some(
                "Keep as downstream product surface, not kernel authority.".into(),
            ),
        },
    );
    push_node(
        &mut nodes,
        GraphNode {
            id: "system:openclaw".into(),
            label: "OpenClaw".into(),
            node_type: "internal_system".into(),
            layer: "control_plane".into(),
            health: GraphHealthState::Yellow,
            health_reason:
                "read-only bridge contract exists, but live runtime health is unverified".into(),
            summary:
                "Ambient continuity and control-plane bridge; live health unknown in this slice."
                    .into(),
            evidence: vec!["docs/system-closure-and-control-room.md".into()],
            risks: vec!["runtime bridge not verified by graph export".into()],
            gates: vec!["separate runtime inspection required".into()],
            recommendation: Some(
                "Verify OpenClaw auth and delivery before bridge activation.".into(),
            ),
        },
    );
    push_external_nodes(&mut nodes, &mut edges, &mut edge_ids);
    push_edge(
        &mut edges,
        &mut edge_ids,
        "system:motherlabs",
        "system:internal-operating-system",
        "contains",
        "contains",
    );
    push_edge(
        &mut edges,
        &mut edge_ids,
        "system:internal-operating-system",
        "system:motherforge",
        "uses",
        "uses",
    );
    push_edge(
        &mut edges,
        &mut edge_ids,
        "system:internal-operating-system",
        "system:control-room-graph",
        "observes",
        "observes",
    );
    push_edge(
        &mut edges,
        &mut edge_ids,
        "system:control-room-graph",
        "system:motherlabs",
        "reports",
        "reports",
    );
    push_edge(
        &mut edges,
        &mut edge_ids,
        "system:internal-operating-system",
        "system:openclaw",
        "coordinates",
        "coordinates",
    );

    for pack in &pack_names {
        let ir = match storage.read_specs(pack) {
            Ok(ir) => ir,
            Err(err) => {
                gauges.rejected_packs += 1;
                let id = format!("pack:{pack}");
                push_node(
                    &mut nodes,
                    GraphNode {
                        id: id.clone(),
                        label: pack.clone(),
                        node_type: "pack".into(),
                        layer: "spec".into(),
                        health: GraphHealthState::Red,
                        health_reason: "pack specs failed to parse".into(),
                        summary: "Pack specs could not be parsed.".into(),
                        evidence: vec![format!("specs/{pack}")],
                        risks: vec![err.to_string()],
                        gates: vec!["parseable specs".into()],
                        recommendation: Some("Repair pack specs before graph admission.".into()),
                    },
                );
                health_signals.push(signal(
                    GraphHealthState::Red,
                    "pack parse failed",
                    format!("{pack}: {err}"),
                    vec![format!("specs/{pack}")],
                ));
                recommendations.push(recommendation(RecommendationInput {
                    id: "repair-pack-specs".into(),
                    priority: 10,
                    state: GraphHealthState::Red,
                    title: format!("Repair pack specs for {pack}"),
                    reason: "graph export could not parse this pack".into(),
                    target_node: id,
                    owner_agent: "Graph Kernel Agent".into(),
                    command: "edit specs/<pack> until motherforge graph export parses".into(),
                    required_proof: "pack parses through FilesystemStorage".into(),
                    promotion_target: "spec".into(),
                }));
                continue;
            }
        };

        let report = read_validation_report(storage.workspace_root(), pack)?;
        let compile_exists = storage
            .workspace_root()
            .join("packs")
            .join(pack)
            .join("compilation-report.yaml")
            .exists();
        let audit_events = storage.read_audit_events(pack).unwrap_or_default();
        let pack_health = pack_health(report.as_ref(), compile_exists);
        if matches!(pack_health, GraphHealthState::Red) {
            gauges.rejected_packs += 1;
        }

        let pack_id = format!("pack:{pack}");
        push_node(
            &mut nodes,
            GraphNode {
                id: pack_id.clone(),
                label: pack.clone(),
                node_type: "pack".into(),
                layer: "pack".into(),
                health: pack_health.clone(),
                health_reason: pack_health_reason(report.as_ref(), compile_exists),
                summary: ir.system.purpose.clone(),
                evidence: pack_evidence(
                    pack,
                    report.as_ref(),
                    compile_exists,
                    !audit_events.is_empty(),
                ),
                risks: pack_risks(report.as_ref(), compile_exists),
                gates: vec![
                    "compile report".into(),
                    "validation report".into(),
                    "audit event".into(),
                ],
                recommendation: pack_recommendation(report.as_ref(), compile_exists),
            },
        );
        push_edge(
            &mut edges,
            &mut edge_ids,
            "system:motherforge",
            &pack_id,
            "compiles",
            "compiles",
        );
        push_edge(
            &mut edges,
            &mut edge_ids,
            "system:control-room-graph",
            &pack_id,
            "inspects",
            "inspects",
        );

        if report.is_none() {
            gauges.missing_evidence += 1;
            gauges.stale_reports += 1;
            recommendations.push(recommendation(RecommendationInput {
                id: "run-validation".into(),
                priority: 20,
                state: GraphHealthState::Yellow,
                title: format!("Run validation for {pack}"),
                reason: "validation report is missing".into(),
                target_node: pack_id.clone(),
                owner_agent: "Evidence Agent".into(),
                command: format!("motherforge validate {pack}"),
                required_proof: "packs/<pack>/validation-report.yaml exists".into(),
                promotion_target: "validation_report".into(),
            }));
        } else if let Some(report) = &report {
            gauges.warning_count += report.summary.warnings as usize;
            let age = Utc::now().signed_duration_since(report.validated_at);
            if age > Duration::days(7) {
                gauges.stale_reports += 1;
                health_signals.push(signal(
                    GraphHealthState::Yellow,
                    "stale validation report",
                    format!("{pack} validation is older than seven days"),
                    vec![format!("packs/{pack}/validation-report.yaml")],
                ));
            }
            for finding in &report.findings {
                let state = match finding.severity {
                    crate::domain::Severity::Error | crate::domain::Severity::Critical => {
                        GraphHealthState::Red
                    }
                    crate::domain::Severity::Warning => GraphHealthState::Yellow,
                    crate::domain::Severity::Info => GraphHealthState::Blue,
                };
                health_signals.push(signal(
                    state,
                    finding.path.clone(),
                    finding.problem.clone(),
                    vec![format!("packs/{pack}/validation-report.yaml")],
                ));
            }
        }

        for target in &ir.system.target_engines {
            let runtime_id = format!("runtime:{target:?}").to_lowercase();
            push_node(
                &mut nodes,
                GraphNode {
                    id: runtime_id.clone(),
                    label: format!("{target:?}"),
                    node_type: "runtime".into(),
                    layer: "runtime".into(),
                    health: GraphHealthState::Blue,
                    health_reason: "runtime target is an edge emitter, not core truth".into(),
                    summary: "Runtime target emitted at the edge.".into(),
                    evidence: vec![format!("specs/{pack}/system.yaml")],
                    risks: vec![],
                    gates: vec!["emitter preserves governance".into()],
                    recommendation: None,
                },
            );
            push_edge(
                &mut edges,
                &mut edge_ids,
                &pack_id,
                &runtime_id,
                "targets",
                "targets",
            );
        }

        for intent in &ir.semantic_intents {
            let id = format!("intent:{pack}:{}", slug(&intent.name));
            push_node(
                &mut nodes,
                GraphNode {
                    id: id.clone(),
                    label: intent.name.clone(),
                    node_type: "intent".into(),
                    layer: "semantic_authority".into(),
                    health: if intent.desired_outcome.trim().is_empty() {
                        gauges.missing_evidence += 1;
                        GraphHealthState::Red
                    } else {
                        GraphHealthState::Green
                    },
                    health_reason: if intent.desired_outcome.trim().is_empty() {
                        "semantic intent is missing desired outcome".into()
                    } else {
                        "semantic intent has desired outcome and authority boundary evidence".into()
                    },
                    summary: intent.desired_outcome.clone(),
                    evidence: vec![format!("specs/{pack}/intent.yaml")],
                    risks: if intent.authority_boundary.trim().is_empty() {
                        vec!["missing authority boundary".into()]
                    } else {
                        vec![]
                    },
                    gates: vec![intent.authority_boundary.clone()],
                    recommendation: None,
                },
            );
            push_edge(
                &mut edges,
                &mut edge_ids,
                &pack_id,
                &id,
                "contains",
                "contains",
            );
        }

        for meaning in &ir.excavated_meanings {
            let id = format!("meaning:{pack}:{}", slug(&meaning.name));
            let intent_id = format!("intent:{pack}:{}", slug(&meaning.intent_ref));
            push_node(
                &mut nodes,
                GraphNode {
                    id: id.clone(),
                    label: meaning.name.clone(),
                    node_type: "meaning".into(),
                    layer: "semantic_authority".into(),
                    health: if meaning.assumptions.is_empty() || meaning.non_goals.is_empty() {
                        GraphHealthState::Yellow
                    } else {
                        GraphHealthState::Green
                    },
                    health_reason: if meaning.assumptions.is_empty() || meaning.non_goals.is_empty()
                    {
                        "excavated meaning needs assumptions and non-goals".into()
                    } else {
                        "excavated meaning names assumptions and non-goals".into()
                    },
                    summary: meaning.inferred_meaning.clone(),
                    evidence: vec![format!("specs/{pack}/intent.yaml")],
                    risks: meaning.semantic_questions.clone(),
                    gates: vec![format!("promotion_target={}", meaning.promotion_target)],
                    recommendation: None,
                },
            );
            push_edge(
                &mut edges,
                &mut edge_ids,
                &intent_id,
                &id,
                "excavates",
                "excavates",
            );
        }

        for graph in &ir.action_graphs {
            let graph_id = format!("action_graph:{pack}:{}", slug(&graph.name));
            let meaning_id = format!("meaning:{pack}:{}", slug(&graph.meaning_ref));
            push_node(
                &mut nodes,
                GraphNode {
                    id: graph_id.clone(),
                    label: graph.name.clone(),
                    node_type: "action_graph".into(),
                    layer: "action".into(),
                    health: if graph.stop_condition.trim().is_empty() {
                        GraphHealthState::Red
                    } else {
                        GraphHealthState::Green
                    },
                    health_reason: if graph.stop_condition.trim().is_empty() {
                        "action graph has no stop condition".into()
                    } else {
                        "action graph has stop condition and report contract".into()
                    },
                    summary: graph.report_contract.clone(),
                    evidence: vec![format!("specs/{pack}/intent.yaml")],
                    risks: vec![],
                    gates: vec![graph.stop_condition.clone()],
                    recommendation: None,
                },
            );
            push_edge(
                &mut edges,
                &mut edge_ids,
                &meaning_id,
                &graph_id,
                "routes",
                "routes",
            );

            for node in &graph.nodes {
                let node_id = format!("action:{pack}:{}", slug(&node.id));
                let mut risks: Vec<String> = Vec::new();
                if node.validation_gate.trim().is_empty() {
                    gauges.missing_validation_gates += 1;
                    risks.push("missing validation gate".into());
                }
                if node.required_evidence.is_empty() {
                    gauges.missing_evidence += 1;
                    risks.push("missing required evidence".into());
                }
                if node.authority_class.is_high_risk() {
                    gauges.high_risk_approval_gates += 1;
                    if !node.approval_required || !node.audit_required {
                        risks.push("high-risk action lacks approval or audit".into());
                    }
                }
                let health = if risks
                    .iter()
                    .any(|r| r.contains("lacks") || r.contains("missing validation"))
                {
                    GraphHealthState::Red
                } else if !risks.is_empty() {
                    GraphHealthState::Yellow
                } else {
                    GraphHealthState::Green
                };
                push_node(
                    &mut nodes,
                    GraphNode {
                        id: node_id.clone(),
                        label: node.name.clone(),
                        node_type: "action".into(),
                        layer: "action".into(),
                        health: health.clone(),
                        health_reason: action_health_reason(&health),
                        summary: node.action.clone(),
                        evidence: node.required_evidence.clone(),
                        risks,
                        gates: vec![
                            node.validation_gate.clone(),
                            format!("approval_required={}", node.approval_required),
                            format!("audit_required={}", node.audit_required),
                        ],
                        recommendation: Some(format!("Route through {}", node.skill_route)),
                    },
                );
                push_edge(
                    &mut edges,
                    &mut edge_ids,
                    &graph_id,
                    &node_id,
                    "contains",
                    "contains",
                );
                if !node.skill_route.trim().is_empty() {
                    let skill_id = format!("skill:{pack}:{}", slug(&node.skill_route));
                    push_edge(
                        &mut edges,
                        &mut edge_ids,
                        &node_id,
                        &skill_id,
                        "skill_route",
                        "skill route",
                    );
                }
            }
        }

        for agent in &ir.agents {
            let id = format!("agent:{pack}:{}", slug(&agent.name));
            push_node(
                &mut nodes,
                GraphNode {
                    id: id.clone(),
                    label: agent.name.clone(),
                    node_type: "agent".into(),
                    layer: "worker".into(),
                    health: GraphHealthState::Green,
                    health_reason: "agent has declared role, tools, and verification requirements"
                        .into(),
                    summary: agent.purpose.clone(),
                    evidence: vec![format!("specs/{pack}/agents.yaml")],
                    risks: agent.forbidden_actions.clone(),
                    gates: agent.verification_requirements.clone(),
                    recommendation: None,
                },
            );
            push_edge(&mut edges, &mut edge_ids, &pack_id, &id, "owns", "owns");
        }

        for skill in &ir.skills {
            let id = format!("skill:{pack}:{}", slug(&skill.name));
            push_node(
                &mut nodes,
                GraphNode {
                    id: id.clone(),
                    label: skill.name.clone(),
                    node_type: "skill".into(),
                    layer: "procedure".into(),
                    health: if skill.expected_outputs.is_empty() {
                        GraphHealthState::Yellow
                    } else {
                        GraphHealthState::Green
                    },
                    health_reason: if skill.expected_outputs.is_empty() {
                        "skill has no expected outputs".into()
                    } else {
                        "skill declares expected outputs".into()
                    },
                    summary: skill.description.clone(),
                    evidence: vec![format!("specs/{pack}/skills.yaml")],
                    risks: skill.failure_modes.clone(),
                    gates: skill.expected_outputs.clone(),
                    recommendation: None,
                },
            );
            push_edge(
                &mut edges,
                &mut edge_ids,
                &pack_id,
                &id,
                "contains",
                "contains",
            );
        }

        for tool in &ir.tool_policies {
            let id = format!("tool:{pack}:{}", slug(&tool.tool_name));
            let health = if tool.permission_level.is_high_risk()
                && (!tool.human_approval_required || !tool.audit_required)
            {
                GraphHealthState::Red
            } else if !tool.allowed {
                GraphHealthState::Blue
            } else {
                GraphHealthState::Green
            };
            push_node(
                &mut nodes,
                GraphNode {
                    id: id.clone(),
                    label: tool.tool_name.clone(),
                    node_type: "tool".into(),
                    layer: "permission".into(),
                    health: health.clone(),
                    health_reason: tool_health_reason(&health),
                    summary: tool.scope.clone(),
                    evidence: vec![format!("specs/{pack}/tools.yaml")],
                    risks: vec![tool.denial_message.clone()],
                    gates: vec![
                        format!("approval_required={}", tool.human_approval_required),
                        format!("audit_required={}", tool.audit_required),
                    ],
                    recommendation: None,
                },
            );
            push_edge(&mut edges, &mut edge_ids, &pack_id, &id, "policy", "policy");
        }

        for rule in &ir.verification_rules {
            let id = format!("validator:{pack}:{}", slug(&rule.name));
            push_node(
                &mut nodes,
                GraphNode {
                    id: id.clone(),
                    label: rule.name.clone(),
                    node_type: "validator".into(),
                    layer: "validator".into(),
                    health: GraphHealthState::Green,
                    health_reason: "verification rule exists and routes to validation report"
                        .into(),
                    summary: rule.instruction.clone(),
                    evidence: vec![format!("specs/{pack}/verification.yaml")],
                    risks: vec![],
                    gates: vec![rule.remediation.clone()],
                    recommendation: None,
                },
            );
            push_edge(
                &mut edges,
                &mut edge_ids,
                &id,
                &format!("report:{pack}:validation"),
                "produces",
                "produces",
            );
        }

        for testbench in &ir.testbenches {
            let id = format!("testbench:{pack}:{}", slug(&testbench.name));
            let health =
                if testbench.negative_fixtures.is_empty() || !testbench.external_check_required {
                    GraphHealthState::Red
                } else {
                    GraphHealthState::Green
                };
            push_node(
                &mut nodes,
                GraphNode {
                    id: id.clone(),
                    label: testbench.name.clone(),
                    node_type: "testbench".into(),
                    layer: "proof".into(),
                    health: health.clone(),
                    health_reason: if matches!(health, GraphHealthState::Red) {
                        "testbench is missing negative fixtures or external check".into()
                    } else {
                        "testbench contains proof contract and external check".into()
                    },
                    summary: testbench.proof_contract.clone(),
                    evidence: vec![format!("specs/{pack}/testbench.yaml")],
                    risks: testbench.negative_fixtures.clone(),
                    gates: testbench.permission_gates.clone(),
                    recommendation: None,
                },
            );
            push_edge(
                &mut edges,
                &mut edge_ids,
                &pack_id,
                &id,
                "proof_gate",
                "proof gate",
            );
        }

        for unit in &ir.memory_units {
            let id = format!("memory:{pack}:{}", slug(&unit.name));
            let health = if unit.recall_trigger.trim().is_empty()
                || unit.forget_policy.trim().is_empty()
                || unit.promotion_target.trim().is_empty()
            {
                GraphHealthState::Yellow
            } else {
                GraphHealthState::Green
            };
            push_node(
                &mut nodes,
                GraphNode {
                    id: id.clone(),
                    label: unit.name.clone(),
                    node_type: "memory".into(),
                    layer: "memory".into(),
                    health: health.clone(),
                    health_reason: if matches!(health, GraphHealthState::Yellow) {
                        "memory unit needs recall, forget, and promotion policy".into()
                    } else {
                        "memory unit is recallable, forgettable, and promotable".into()
                    },
                    summary: unit.recall_trigger.clone(),
                    evidence: vec![unit.source_ref.clone()],
                    risks: vec![unit.forget_policy.clone()],
                    gates: vec![format!("promotion_target={}", unit.promotion_target)],
                    recommendation: None,
                },
            );
            push_edge(
                &mut edges,
                &mut edge_ids,
                &id,
                "system:motherforge",
                "feeds",
                "feeds",
            );
        }

        for proposal in &ir.structure_proposals {
            let id = format!("proposal:{pack}:{}", slug(&proposal.name));
            if proposal.status.requires_promotion_evidence()
                && proposal.required_evidence.is_empty()
            {
                gauges.missing_evidence += 1;
            }
            if proposal.status.requires_promotion_evidence() {
                gauges.unpromoted_proposals += 1;
            }
            let health = match proposal.status {
                crate::domain::ProposalStatus::Promoted => GraphHealthState::Green,
                crate::domain::ProposalStatus::Accepted => GraphHealthState::Yellow,
                crate::domain::ProposalStatus::Denied
                | crate::domain::ProposalStatus::Superseded => GraphHealthState::Blue,
                crate::domain::ProposalStatus::Proposed
                | crate::domain::ProposalStatus::Deferred => GraphHealthState::Yellow,
            };
            push_node(
                &mut nodes,
                GraphNode {
                    id: id.clone(),
                    label: proposal.name.clone(),
                    node_type: "structure_proposal".into(),
                    layer: "build_surface".into(),
                    health: health.clone(),
                    health_reason: proposal_health_reason(&health),
                    summary: proposal.proposal.clone(),
                    evidence: proposal.required_evidence.clone(),
                    risks: vec![proposal.rationale.clone()],
                    gates: vec![proposal.validation_gate.clone()],
                    recommendation: Some(format!(
                        "Promote to {} after proof",
                        proposal.promotion_target
                    )),
                },
            );
            push_edge(
                &mut edges,
                &mut edge_ids,
                &pack_id,
                &id,
                "proposes",
                "proposes",
            );
            recommendations.push(recommendation(RecommendationInput {
                id: "promote-structure-proposal".into(),
                priority: 40,
                state: GraphHealthState::Yellow,
                title: format!("Promote structure proposal '{}'", proposal.name),
                reason: proposal.rationale.clone(),
                target_node: id,
                owner_agent: "Build-Surface Agent".into(),
                command: format!("motherforge proposal list {pack}"),
                required_proof: proposal.validation_gate.clone(),
                promotion_target: proposal.promotion_target.clone(),
            }));
        }

        push_report_nodes(
            &mut nodes,
            &mut edges,
            &mut edge_ids,
            ReportNodeInputs {
                root: storage.workspace_root(),
                pack,
                validation_report: report.as_ref(),
                compile_exists,
                audit_exists: !audit_events.is_empty(),
            },
        );
    }

    recommendations.extend(pressure_recommendations(&nodes));
    let gauges_vec = gauges.to_gauges();
    let overall_health = if nodes
        .iter()
        .any(|n| matches!(n.health, GraphHealthState::Red))
    {
        GraphHealthState::Red
    } else if nodes
        .iter()
        .any(|n| matches!(n.health, GraphHealthState::Yellow))
    {
        GraphHealthState::Yellow
    } else {
        GraphHealthState::Green
    };

    sort_graph(
        &mut nodes,
        &mut edges,
        &mut health_signals,
        &mut recommendations,
    );

    Ok(SystemGraph {
        schema_version: "motherforge.system_graph/v0".into(),
        generated_at: Utc::now(),
        workspace: storage.workspace_root().display().to_string(),
        overall_health,
        pack_count: pack_names.len(),
        nodes,
        edges,
        health_signals,
        gauges: gauges_vec,
        recommendations,
    })
}

fn write_artifacts(root: &Path, graph: &SystemGraph) -> Result<()> {
    let control_dir = root.join(".motherforge").join("control-room");
    fs::create_dir_all(&control_dir)
        .with_context(|| format!("Failed to create {}", control_dir.display()))?;
    let json = serde_json::to_string_pretty(graph)?;
    fs::write(control_dir.join("system-graph.json"), json)
        .with_context(|| "Failed to write system graph JSON")?;
    fs::write(control_dir.join("system-graph.md"), render_markdown(graph))
        .with_context(|| "Failed to write system graph Markdown")?;
    let build_surfaces = serde_json::to_string_pretty(&graph.recommendations)?;
    fs::write(control_dir.join("build-surfaces.json"), build_surfaces)
        .with_context(|| "Failed to write build surfaces JSON")?;
    Ok(())
}

fn render_markdown(graph: &SystemGraph) -> String {
    let mut out = String::new();
    out.push_str("# MotherForge Control Room Graph\n\n");
    out.push_str(&format!("- generated_at: {}\n", graph.generated_at));
    out.push_str(&format!("- overall_health: {:?}\n", graph.overall_health));
    out.push_str(&format!("- packs: {}\n", graph.pack_count));
    out.push_str(&format!("- nodes: {}\n", graph.nodes.len()));
    out.push_str(&format!("- edges: {}\n\n", graph.edges.len()));
    out.push_str(&format!(
        "- build_surfaces: {}\n\n",
        graph.recommendations.len()
    ));
    out.push_str("## Gauges\n\n");
    for gauge in &graph.gauges {
        out.push_str(&format!(
            "- {}: {} ({:?})\n",
            gauge.name, gauge.value, gauge.state
        ));
    }
    out.push_str("\n## Build Surfaces\n\n");
    for rec in &graph.recommendations {
        out.push_str(&format!(
            "- {} -> {} [{}]\n",
            rec.title, rec.target_node, rec.promotion_target
        ));
    }
    out
}

fn read_validation_report(root: &Path, pack: &str) -> Result<Option<ValidationReport>> {
    let path = root.join("packs").join(pack).join("validation-report.yaml");
    if !path.exists() {
        return Ok(None);
    }
    let content =
        fs::read_to_string(&path).with_context(|| format!("Failed to read {}", path.display()))?;
    let report = serde_yaml::from_str(&content)
        .with_context(|| format!("Failed to parse {}", path.display()))?;
    Ok(Some(report))
}

fn pack_health(report: Option<&ValidationReport>, compile_exists: bool) -> GraphHealthState {
    match report.map(|r| &r.overall_status) {
        Some(ValidationStatus::Admitted) if compile_exists => GraphHealthState::Green,
        Some(ValidationStatus::Admitted) | Some(ValidationStatus::AdmittedWithWarnings) => {
            GraphHealthState::Yellow
        }
        Some(ValidationStatus::Rejected) => GraphHealthState::Red,
        _ => GraphHealthState::Yellow,
    }
}

fn pack_health_reason(report: Option<&ValidationReport>, compile_exists: bool) -> String {
    match report.map(|r| &r.overall_status) {
        Some(ValidationStatus::Admitted) if compile_exists => {
            "pack is validated and has compile evidence".into()
        }
        Some(ValidationStatus::Admitted) => "pack is admitted but compile report is missing".into(),
        Some(ValidationStatus::AdmittedWithWarnings) => "pack has validation warnings".into(),
        Some(ValidationStatus::Rejected) => "pack validation rejected".into(),
        _ => "validation report is missing".into(),
    }
}

fn pack_evidence(
    pack: &str,
    report: Option<&ValidationReport>,
    compile_exists: bool,
    audit_exists: bool,
) -> Vec<String> {
    let mut evidence = vec![format!("specs/{pack}")];
    if compile_exists {
        evidence.push(format!("packs/{pack}/compilation-report.yaml"));
    }
    if report.is_some() {
        evidence.push(format!("packs/{pack}/validation-report.yaml"));
    }
    if audit_exists {
        evidence.push(".motherforge/audit.jsonl".into());
    }
    evidence
}

fn pack_risks(report: Option<&ValidationReport>, compile_exists: bool) -> Vec<String> {
    let mut risks = Vec::new();
    if !compile_exists {
        risks.push("missing compilation report".into());
    }
    match report {
        None => risks.push("missing validation report".into()),
        Some(report) if matches!(report.overall_status, ValidationStatus::Rejected) => {
            risks.push("validation rejected".into())
        }
        Some(report)
            if matches!(
                report.overall_status,
                ValidationStatus::AdmittedWithWarnings
            ) =>
        {
            risks.push("validation admitted with warnings".into())
        }
        _ => {}
    }
    risks
}

fn pack_recommendation(report: Option<&ValidationReport>, compile_exists: bool) -> Option<String> {
    if report.is_none() {
        Some("Run motherforge validate <pack>.".into())
    } else if !compile_exists {
        Some("Run motherforge compile <pack>.".into())
    } else {
        None
    }
}

fn action_health_reason(health: &GraphHealthState) -> String {
    match health {
        GraphHealthState::Red => {
            "action is missing a validation gate or high-risk approval/audit".into()
        }
        GraphHealthState::Yellow => "action has incomplete evidence or unresolved risk".into(),
        GraphHealthState::Green => "action has validation gate and required evidence".into(),
        GraphHealthState::Blue => "action is informational".into(),
    }
}

fn tool_health_reason(health: &GraphHealthState) -> String {
    match health {
        GraphHealthState::Red => "high-risk tool policy lacks approval or audit".into(),
        GraphHealthState::Yellow => "tool policy needs review".into(),
        GraphHealthState::Green => "tool policy has required scope, approval, and audit".into(),
        GraphHealthState::Blue => "tool is denied or informational".into(),
    }
}

fn proposal_health_reason(health: &GraphHealthState) -> String {
    match health {
        GraphHealthState::Green => "proposal is promoted with evidence".into(),
        GraphHealthState::Yellow => "proposal is an unresolved build surface".into(),
        GraphHealthState::Red => "proposal cannot be promoted safely".into(),
        GraphHealthState::Blue => "proposal is denied, superseded, or informational".into(),
    }
}

struct ReportNodeInputs<'a> {
    root: &'a Path,
    pack: &'a str,
    validation_report: Option<&'a ValidationReport>,
    compile_exists: bool,
    audit_exists: bool,
}

fn push_report_nodes(
    nodes: &mut Vec<GraphNode>,
    edges: &mut Vec<GraphEdge>,
    edge_ids: &mut BTreeSet<String>,
    inputs: ReportNodeInputs<'_>,
) {
    let root = inputs.root;
    let pack = inputs.pack;
    let pack_id = format!("pack:{pack}");
    let reports = [
        (
            "compile",
            inputs.compile_exists,
            root.join("packs")
                .join(pack)
                .join("compilation-report.yaml")
                .display()
                .to_string(),
        ),
        (
            "validation",
            inputs.validation_report.is_some(),
            root.join("packs")
                .join(pack)
                .join("validation-report.yaml")
                .display()
                .to_string(),
        ),
        (
            "audit",
            inputs.audit_exists,
            root.join(".motherforge")
                .join("audit.jsonl")
                .display()
                .to_string(),
        ),
    ];

    for (name, exists, path) in reports {
        let id = format!("report:{pack}:{name}");
        push_node(
            nodes,
            GraphNode {
                id: id.clone(),
                label: format!("{pack} {name} report"),
                node_type: "report".into(),
                layer: "evidence".into(),
                health: if exists {
                    GraphHealthState::Green
                } else {
                    GraphHealthState::Yellow
                },
                health_reason: if exists {
                    "report artifact exists".into()
                } else {
                    "report artifact is missing".into()
                },
                summary: if exists {
                    "Report exists.".into()
                } else {
                    "Report is missing.".into()
                },
                evidence: vec![path],
                risks: if exists {
                    vec![]
                } else {
                    vec!["missing evidence".into()]
                },
                gates: vec!["report exists before green status".into()],
                recommendation: if exists {
                    None
                } else {
                    Some(format!("Generate {name} report for {pack}."))
                },
            },
        );
        push_edge(edges, edge_ids, &pack_id, &id, "evidence", "evidence");
    }
}

fn push_external_nodes(
    nodes: &mut Vec<GraphNode>,
    edges: &mut Vec<GraphEdge>,
    edge_ids: &mut BTreeSet<String>,
) {
    let external = [
        (
            "external:market-research",
            "Market / research inputs",
            "Source signals become evidence or proposals, not law.",
        ),
        (
            "external:x-grok",
            "X / Grok research lane",
            "Approval-gated external trend surface; no API calls in v0 graph.",
        ),
        (
            "external:public-proof",
            "Public proof / demo surfaces",
            "Public surfaces remain approval-gated.",
        ),
    ];
    for (id, label, summary) in external {
        push_node(
            nodes,
            GraphNode {
                id: id.into(),
                label: label.into(),
                node_type: "external".into(),
                layer: "external".into(),
                health: GraphHealthState::Blue,
                health_reason: "external signal is approval-gated and read-only in graph v0".into(),
                summary: summary.into(),
                evidence: vec!["docs/system-closure-and-control-room.md".into()],
                risks: vec!["approval-gated".into()],
                gates: vec!["no public or live action from graph v0".into()],
                recommendation: None,
            },
        );
        push_edge(
            edges,
            edge_ids,
            id,
            "system:motherforge",
            "signal",
            "signal",
        );
    }
}

fn push_node(nodes: &mut Vec<GraphNode>, node: GraphNode) {
    if let Some(existing) = nodes.iter_mut().find(|n| n.id == node.id) {
        *existing = merge_nodes(existing.clone(), node);
    } else {
        nodes.push(node);
    }
}

fn merge_nodes(mut a: GraphNode, b: GraphNode) -> GraphNode {
    a.health = stronger_health(&a.health, &b.health);
    if a.summary.is_empty() {
        a.summary = b.summary;
    }
    a.evidence.extend(b.evidence);
    a.risks.extend(b.risks);
    a.gates.extend(b.gates);
    a.evidence.sort();
    a.evidence.dedup();
    a.risks.sort();
    a.risks.dedup();
    a.gates.sort();
    a.gates.dedup();
    if a.recommendation.is_none() {
        a.recommendation = b.recommendation;
    }
    a
}

fn stronger_health(a: &GraphHealthState, b: &GraphHealthState) -> GraphHealthState {
    let rank = |s: &GraphHealthState| match s {
        GraphHealthState::Red => 3,
        GraphHealthState::Yellow => 2,
        GraphHealthState::Blue => 1,
        GraphHealthState::Green => 0,
    };
    if rank(b) > rank(a) {
        b.clone()
    } else {
        a.clone()
    }
}

fn push_edge(
    edges: &mut Vec<GraphEdge>,
    edge_ids: &mut BTreeSet<String>,
    source: &str,
    target: &str,
    edge_type: &str,
    label: &str,
) {
    let id = format!("{source}->{target}:{edge_type}");
    if edge_ids.insert(id.clone()) {
        edges.push(GraphEdge {
            id,
            source: source.into(),
            target: target.into(),
            edge_type: edge_type.into(),
            label: label.into(),
        });
    }
}

fn signal(
    state: GraphHealthState,
    label: impl Into<String>,
    detail: impl Into<String>,
    evidence: Vec<String>,
) -> HealthSignal {
    HealthSignal {
        state,
        label: label.into(),
        detail: detail.into(),
        evidence,
    }
}

struct RecommendationInput {
    id: String,
    priority: usize,
    state: GraphHealthState,
    title: String,
    reason: String,
    target_node: String,
    owner_agent: String,
    command: String,
    required_proof: String,
    promotion_target: String,
}

fn recommendation(input: RecommendationInput) -> BuildSurfaceRecommendation {
    BuildSurfaceRecommendation {
        id: input.id,
        priority: input.priority,
        state: input.state,
        title: input.title,
        reason: input.reason,
        target_node: input.target_node,
        owner_agent: input.owner_agent,
        command: input.command,
        required_proof: input.required_proof,
        promotion_target: input.promotion_target,
    }
}

fn pressure_recommendations(nodes: &[GraphNode]) -> Vec<BuildSurfaceRecommendation> {
    nodes
        .iter()
        .filter(|node| {
            matches!(
                node.health,
                GraphHealthState::Red | GraphHealthState::Yellow
            )
        })
        .map(|node| {
            let priority = if matches!(node.health, GraphHealthState::Red) {
                10
            } else {
                30
            };
            recommendation(RecommendationInput {
                id: format!("pressure-{}", slug(&node.id)),
                priority,
                state: node.health.clone(),
                title: format!("Resolve {}", node.label),
                reason: node.health_reason.clone(),
                target_node: node.id.clone(),
                owner_agent: owner_for_node(node).into(),
                command: command_for_node(node),
                required_proof: proof_for_node(node),
                promotion_target: promotion_for_node(node),
            })
        })
        .collect()
}

fn owner_for_node(node: &GraphNode) -> &'static str {
    match node.node_type.as_str() {
        "report" => "Evidence Agent",
        "action" | "action_graph" | "intent" | "meaning" => "Task Compiler Agent",
        "structure_proposal" => "Build-Surface Agent",
        "internal_system" if node.id == "system:openclaw" => "OpenClaw Bridge Agent",
        "internal_system" if node.id == "system:internal-operating-system" => "Task Compiler Agent",
        "inspector" => "Control Room UI Agent",
        "tool" => "Graph Kernel Agent",
        _ => "Verifier Agent",
    }
}

fn command_for_node(node: &GraphNode) -> String {
    if node.node_type == "report" && node.id.contains(":validation") {
        "motherforge validate <pack>".into()
    } else if node.node_type == "report" && node.id.contains(":compile") {
        "motherforge compile <pack>".into()
    } else if node.id == "system:openclaw" {
        "read-only OpenClaw health inspection".into()
    } else if node.id == "system:internal-operating-system" {
        "compile internal operating system health plane".into()
    } else if node.id == "system:control-room-graph" {
        "motherforge graph export && motherforge graph tasks".into()
    } else {
        "motherforge graph tasks".into()
    }
}

fn proof_for_node(node: &GraphNode) -> String {
    node.gates
        .iter()
        .find(|gate| !gate.trim().is_empty())
        .cloned()
        .unwrap_or_else(|| "node has evidence and health reason".into())
}

fn promotion_for_node(node: &GraphNode) -> String {
    match node.node_type.as_str() {
        "report" => "report",
        "structure_proposal" => "promoted_artifact",
        "internal_system" => "bridge_contract",
        "inspector" => "control_room_contract",
        "ecosystem" => "ecosystem_boundary",
        "action" | "action_graph" => "action_graph",
        "tool" => "tool_policy",
        _ => "graph_health",
    }
    .into()
}

fn sort_graph(
    nodes: &mut [GraphNode],
    edges: &mut [GraphEdge],
    signals: &mut [HealthSignal],
    recommendations: &mut Vec<BuildSurfaceRecommendation>,
) {
    nodes.sort_by(|a, b| a.id.cmp(&b.id));
    edges.sort_by(|a, b| a.id.cmp(&b.id));
    signals.sort_by(|a, b| a.label.cmp(&b.label));
    let mut seen = BTreeSet::new();
    recommendations.retain(|r| seen.insert(format!("{}:{}", r.id, r.target_node)));
    recommendations.sort_by(|a, b| {
        a.priority
            .cmp(&b.priority)
            .then_with(|| a.target_node.cmp(&b.target_node))
    });
}

fn slug(value: &str) -> String {
    let mut out = String::new();
    for ch in value.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_matches('-').to_string()
}

#[derive(Default)]
struct GaugeCounts {
    rejected_packs: usize,
    warning_count: usize,
    stale_reports: usize,
    missing_validation_gates: usize,
    missing_evidence: usize,
    high_risk_approval_gates: usize,
    unpromoted_proposals: usize,
}

impl GaugeCounts {
    fn to_gauges(&self) -> Vec<GraphGauge> {
        let gauge = |name: &str, value: usize, red_when_nonzero: bool| GraphGauge {
            name: name.into(),
            value,
            state: if value == 0 {
                GraphHealthState::Green
            } else if red_when_nonzero {
                GraphHealthState::Red
            } else {
                GraphHealthState::Yellow
            },
        };
        vec![
            gauge("rejected_packs", self.rejected_packs, true),
            gauge("warning_count", self.warning_count, false),
            gauge("stale_report_count", self.stale_reports, false),
            gauge(
                "missing_validation_gates",
                self.missing_validation_gates,
                true,
            ),
            gauge("missing_evidence_links", self.missing_evidence, false),
            gauge(
                "high_risk_approval_gates",
                self.high_risk_approval_gates,
                false,
            ),
            gauge("unpromoted_proposals", self.unpromoted_proposals, false),
            GraphGauge {
                name: "openclaw_bridge_health_unknown".into(),
                value: 1,
                state: GraphHealthState::Yellow,
            },
        ]
    }
}
