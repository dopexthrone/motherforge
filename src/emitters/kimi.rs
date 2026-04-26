use super::{EmittedFile, EmitterError, EngineEmitter};
use crate::domain::EngineTarget;
use crate::ir::AgentSystemIR;

/// Emitter for Kimi (Moonshot AI) engine.
pub struct KimiEmitter;

impl EngineEmitter for KimiEmitter {
    fn engine(&self) -> EngineTarget {
        EngineTarget::Kimi
    }

    fn emit(&self, ir: &AgentSystemIR) -> Result<Vec<EmittedFile>, EmitterError> {
        let mut files = Vec::new();

        // Group agents by invocation mode as lanes
        let mut autonomous = Vec::new();
        let mut supervised = Vec::new();
        let mut review = Vec::new();
        for agent in &ir.agents {
            match classify_mode(agent) {
                "autonomous" => autonomous.push(agent.name.clone()),
                "supervised" => supervised.push(agent.name.clone()),
                "review" => review.push(agent.name.clone()),
                _ => autonomous.push(agent.name.clone()),
            }
        }

        // -- KIMI.md --------------------------------------------------
        let mut kimi_md = String::new();
        kimi_md.push_str("# Kimi Swarm Configuration\n\n");
        kimi_md.push_str(&format!("## {}\n\n", ir.system.name));

        kimi_md.push_str("### Swarm Topology\n\n");
        kimi_md.push_str(&format!("- **Total Agents**: {}\n", ir.agents.len()));
        kimi_md.push_str(&format!("- **Domain**: {}\n\n", ir.system.domain));

        kimi_md.push_str("### Lanes\n\n");
        kimi_md.push_str("| Lane | Agents | Purpose |\n");
        kimi_md.push_str("|------|--------|---------|\n");
        if !autonomous.is_empty() {
            kimi_md.push_str(&format!(
                "| autonomous | {} | Independent execution |\n",
                autonomous.join(", ")
            ));
        }
        if !supervised.is_empty() {
            kimi_md.push_str(&format!(
                "| supervised | {} | Human-in-the-loop |\n",
                supervised.join(", ")
            ));
        }
        if !review.is_empty() {
            kimi_md.push_str(&format!(
                "| review | {} | Output review required |\n",
                review.join(", ")
            ));
        }
        kimi_md.push('\n');

        kimi_md.push_str("### Concurrency Rules\n\n");
        kimi_md.push_str("- Agents in the `autonomous` lane may execute concurrently\n");
        kimi_md.push_str("- Agents in the `supervised` lane require human approval\n");
        kimi_md.push_str("- Agents in the `review` lane block until review is completed\n");
        kimi_md.push_str("- Cross-lane dependencies must be declared in context sources\n\n");

        kimi_md.push_str("### Agents\n\n");
        for agent in &ir.agents {
            kimi_md.push_str(&format!("- **{}**: {}\n", agent.name, agent.purpose));
        }
        kimi_md.push('\n');

        files.push(EmittedFile {
            path: "KIMI.md".to_string(),
            content: kimi_md,
        });

        // -- .kimi/agents/<name>.md ------------------------------------
        for agent in &ir.agents {
            let mut agent_md = String::new();
            agent_md.push_str(&format!("# {}\n\n", agent.name));
            agent_md.push_str(&format!("**Role**: {}\n\n", agent.role));
            agent_md.push_str(&format!("**Purpose**: {}\n\n", agent.purpose));
            agent_md.push_str(&format!("**Lane**: {}\n\n", classify_mode(agent)));

            if !agent.responsibilities.is_empty() {
                agent_md.push_str("### Responsibilities\n\n");
                for r in &agent.responsibilities {
                    agent_md.push_str(&format!("- {r}\n"));
                }
                agent_md.push('\n');
            }

            if !agent.forbidden_actions.is_empty() {
                agent_md.push_str("### Forbidden Actions\n\n");
                for a in &agent.forbidden_actions {
                    agent_md.push_str(&format!("- {a}\n"));
                }
                agent_md.push('\n');
            }

            if !agent.allowed_tools.is_empty() {
                agent_md.push_str("### Assigned Tools\n\n");
                for t in &agent.allowed_tools {
                    agent_md.push_str(&format!("- {t}\n"));
                }
                agent_md.push('\n');
            }

            files.push(EmittedFile {
                path: format!(".kimi/agents/{}.md", slug(&agent.name)),
                content: agent_md,
            });
        }

        // -- .kimi/swarm.yaml ------------------------------------------
        let swarm = serde_json::json!({
            "swarm": {
                "name": ir.system.name,
                "domain": ir.system.domain,
            },
            "lanes": [
                { "name": "autonomous", "agents": &autonomous, "concurrency": autonomous.len().max(1) },
                { "name": "supervised", "agents": &supervised, "concurrency": 1 },
                { "name": "review", "agents": &review, "concurrency": 1 },
            ],
            "concurrency": {
                "max_parallel": autonomous.len().max(1),
                "cross_lane_blocking": true,
            },
            "retry": {
                "max_attempts": 3,
                "backoff": "exponential",
                "base_delay_ms": 1000,
            },
            "validation_gates": {
                "pre_execution": true,
                "post_execution": true,
                "schema_validation": true,
                "policy_check": true,
            },
        });
        files.push(EmittedFile {
            path: ".kimi/swarm.yaml".to_string(),
            content: serde_yaml::to_string(&swarm).unwrap_or_default(),
        });

        // -- .kimi/tasks/<name>.md -------------------------------------
        for skill in &ir.skills {
            let mut task_md = String::new();
            task_md.push_str(&format!("# Task: {}\n\n", skill.name));
            task_md.push_str(&format!("{}\n\n", skill.description));
            task_md.push_str(&format!("**Trigger**: {}\n\n", skill.trigger));
            task_md.push_str(&format!("**Invocation**: {:?}\n\n", skill.invocation_mode));
            task_md.push_str("## Instructions\n\n");
            task_md.push_str(&format!("{}\n\n", skill.instructions));
            if !skill.expected_outputs.is_empty() {
                task_md.push_str("## Expected Outputs\n\n");
                for out in &skill.expected_outputs {
                    task_md.push_str(&format!("- {out}\n"));
                }
                task_md.push('\n');
            }
            if !skill.failure_modes.is_empty() {
                task_md.push_str("## Failure Modes\n\n");
                for fm in &skill.failure_modes {
                    task_md.push_str(&format!("- {fm}\n"));
                }
                task_md.push('\n');
            }
            files.push(EmittedFile {
                path: format!(".kimi/tasks/{}.md", slug(&skill.name)),
                content: task_md,
            });
        }

        // -- .kimi/review-gates.yaml -----------------------------------
        let gates = serde_json::json!({
            "review_gates": {
                "pre_execution": {
                    "schema_validation": true,
                    "policy_compliance": true,
                    "authority_check": true,
                },
                "post_execution": {
                    "output_schema_check": true,
                    "side_effect_audit": true,
                },
                "escalation": ir.agents.iter().flat_map(|a| &a.escalation_rules).map(|e| {
                    serde_json::json!({
                        "condition": &e.condition,
                        "action": &e.action,
                        "notify": &e.notify,
                    })
                }).collect::<Vec<_>>(),
            }
        });
        files.push(EmittedFile {
            path: ".kimi/review-gates.yaml".to_string(),
            content: serde_yaml::to_string(&gates).unwrap_or_default(),
        });

        Ok(files)
    }
}

fn classify_mode(agent: &crate::domain::Agent) -> &'static str {
    // Classify based on memory/isolation policy as a heuristic
    if agent.isolation_policy.contains("review") {
        "review"
    } else if agent.isolation_policy.contains("human") || agent.memory_policy.contains("supervised")
    {
        "supervised"
    } else {
        "autonomous"
    }
}

fn slug(s: &str) -> String {
    s.to_lowercase()
        .replace(' ', "-")
        .replace(|c: char| !c.is_alphanumeric() && c != '-', "")
}
