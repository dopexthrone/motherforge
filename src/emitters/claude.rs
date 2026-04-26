use super::{EmittedFile, EmitterError, EngineEmitter};
use crate::domain::EngineTarget;
use crate::ir::AgentSystemIR;

/// Emitter for Claude Code engine.
pub struct ClaudeEmitter;

impl EngineEmitter for ClaudeEmitter {
    fn engine(&self) -> EngineTarget {
        EngineTarget::Claude
    }

    fn emit(&self, ir: &AgentSystemIR) -> Result<Vec<EmittedFile>, EmitterError> {
        let mut files = Vec::new();

        // -- CLAUDE.md ------------------------------------------------
        let mut claude_md = String::new();
        claude_md.push_str("# Claude Code Configuration\n\n");
        claude_md.push_str(&format!("## {}\n\n", ir.system.name));

        claude_md.push_str("### Authority Boundary\n\n");
        claude_md.push_str(&format!("- **Domain**: {}\n", ir.system.domain));
        claude_md.push_str(&format!(
            "- **Authority Boundary**: {}\n",
            ir.system.authority_boundary
        ));
        claude_md.push_str(&format!(
            "- **Target Engines**: {:?}\n\n",
            ir.system.target_engines
        ));

        claude_md.push_str("### Subagents\n\n");
        for agent in &ir.agents {
            claude_md.push_str(&format!("- **{}**: {}\n", agent.name, agent.role));
        }
        claude_md.push('\n');

        claude_md.push_str("### Tool Restrictions\n\n");
        for policy in &ir.tool_policies {
            let status = if policy.allowed { "allowed" } else { "denied" };
            claude_md.push_str(&format!(
                "- **{}**: {} (level: {:?})\n  - Scope: {}\n  - Rationale: {}\n  - Denial: {}\n",
                policy.tool_name,
                status,
                policy.permission_level,
                policy.scope,
                policy.rationale,
                policy.denial_message
            ));
            if policy.audit_required {
                claude_md.push_str("  - *Audit required*\n");
            }
            if policy.human_approval_required {
                claude_md.push_str("  - *Human approval required*\n");
            }
        }
        claude_md.push('\n');

        claude_md.push_str("### Agent Economic Authority Policies\n\n");
        if ir.authority_policies.is_empty() {
            claude_md.push_str(
                "- No economic authority policies defined. Economic actions remain denied.\n",
            );
        }
        for policy in &ir.authority_policies {
            let status = if policy.allowed { "allowed" } else { "denied" };
            claude_md.push_str(&format!(
                "- **{}**: {} (action: {:?})\n  - Spend Limit: {}\n  - Merchant Trust: {:?}\n  - Scope: {}\n  - Human Approval Required: {}\n  - Audit Required: {}\n  - Denial: {}\n  - Failure Behavior: {}\n  - Dispute Evidence: {}\n  - Review Cadence: {}\n",
                policy.name,
                status,
                policy.action_type,
                policy.spend_limit,
                policy.merchant_trust_level,
                policy.scope,
                policy.human_approval_required,
                policy.audit_required,
                policy.denial_message,
                policy.failure_behavior,
                policy.dispute_evidence.join(", "),
                policy.review_cadence
            ));
        }
        claude_md.push('\n');

        claude_md.push_str("### Memory Policy\n\n");
        claude_md.push_str("- Session state is scoped to the active pack only\n");
        claude_md.push_str("- Cross-pack context requires explicit context source declarations\n");
        claude_md.push_str(&format!(
            "- Governance rules ({}) are always loaded first\n",
            ir.governance_rules.len()
        ));
        claude_md.push('\n');

        claude_md.push_str("### Governance Rules\n\n");
        for rule in &ir.governance_rules {
            claude_md.push_str(&format!(
                "- **{}**: {} (enforcement: {:?}; rationale: {}; escalation: {}; audit_event: {})\n",
                rule.name, rule.rule, rule.enforcement, rule.rationale, rule.escalation, rule.audit_event
            ));
        }
        claude_md.push('\n');

        claude_md.push_str("### Verification Rules\n\n");
        for rule in &ir.verification_rules {
            claude_md.push_str(&format!(
                "- **{}** [{:?}; severity: {:?}; deterministic: {}]: {}\n  - Failure: {}\n  - Remediation: {}\n  - Evidence: {}\n",
                rule.name,
                rule.check_type,
                rule.severity,
                rule.deterministic,
                rule.instruction,
                rule.failure_message,
                rule.remediation,
                rule.required_evidence.join(", ")
            ));
        }
        claude_md.push('\n');

        claude_md.push_str("### Context Sources\n\n");
        for ctx in &ir.context_sources {
            claude_md.push_str(&format!(
                "- **{}**: {} | kind={} | role={:?} | trust={:?} | freshness={} | admission={}\n",
                ctx.name,
                ctx.path_or_uri,
                ctx.kind,
                ctx.role,
                ctx.trust_level,
                ctx.freshness_policy,
                ctx.admission_policy
            ));
        }
        claude_md.push('\n');

        files.push(EmittedFile {
            path: "CLAUDE.md".to_string(),
            content: claude_md,
        });

        // -- .claude/agents/<name>.md ----------------------------------
        for agent in &ir.agents {
            let mut agent_md = String::new();
            agent_md.push_str(&format!("# {}\n\n", agent.name));
            agent_md.push_str(&format!("**Role**: {}\n\n", agent.role));
            agent_md.push_str(&format!("**Purpose**: {}\n\n", agent.purpose));

            if !agent.responsibilities.is_empty() {
                agent_md.push_str("### Responsibilities\n\n");
                for r in &agent.responsibilities {
                    agent_md.push_str(&format!("- {r}\n"));
                }
                agent_md.push('\n');
            }

            if !agent.allowed_tools.is_empty() {
                agent_md.push_str("### Allowed Tools\n\n");
                for t in &agent.allowed_tools {
                    agent_md.push_str(&format!("- {t}\n"));
                }
                agent_md.push('\n');
            }

            if !agent.forbidden_tools.is_empty() {
                agent_md.push_str("### Forbidden Tools\n\n");
                for t in &agent.forbidden_tools {
                    agent_md.push_str(&format!("- {t}\n"));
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

            if !agent.required_inputs.is_empty() {
                agent_md.push_str("### Required Inputs\n\n");
                for inp in &agent.required_inputs {
                    agent_md.push_str(&format!("- {inp}\n"));
                }
                agent_md.push('\n');
            }

            if !agent.emitted_outputs.is_empty() {
                agent_md.push_str("### Emitted Outputs\n\n");
                for out in &agent.emitted_outputs {
                    agent_md.push_str(&format!("- {out}\n"));
                }
                agent_md.push('\n');
            }

            agent_md.push_str(&format!("### Memory Policy\n{}\n\n", agent.memory_policy));
            agent_md.push_str(&format!(
                "### Isolation Policy\n{}\n\n",
                agent.isolation_policy
            ));

            if !agent.escalation_rules.is_empty() {
                agent_md.push_str("### Escalation Rules\n\n");
                for esc in &agent.escalation_rules {
                    agent_md.push_str(&format!(
                        "- **Condition**: {} | **Action**: {} | **Notify**: {}\n",
                        esc.condition,
                        esc.action,
                        esc.notify.join(", ")
                    ));
                }
                agent_md.push('\n');
            }

            files.push(EmittedFile {
                path: format!(".claude/agents/{}.md", slug(&agent.name)),
                content: agent_md,
            });
        }

        // -- .claude/skills/<name>/SKILL.md ----------------------------
        for skill in &ir.skills {
            let mut skill_md = String::new();
            skill_md.push_str(&format!("# {}\n\n", skill.name));
            skill_md.push_str(&format!("{}\n\n", skill.description));
            skill_md.push_str(&format!("**Trigger**: {}\n\n", skill.trigger));
            skill_md.push_str(&format!(
                "**Invocation Mode**: {:?}\n\n",
                skill.invocation_mode
            ));
            skill_md.push_str("### Instructions\n\n");
            skill_md.push_str(&format!("{}\n\n", skill.instructions));
            if !skill.expected_outputs.is_empty() {
                skill_md.push_str("### Expected Outputs\n\n");
                for out in &skill.expected_outputs {
                    skill_md.push_str(&format!("- {out}\n"));
                }
                skill_md.push('\n');
            }
            if !skill.failure_modes.is_empty() {
                skill_md.push_str("### Failure Modes\n\n");
                for fm in &skill.failure_modes {
                    skill_md.push_str(&format!("- {fm}\n"));
                }
                skill_md.push('\n');
            }
            if !skill.supporting_files.is_empty() {
                skill_md.push_str("### Supporting Files\n\n");
                for sf in &skill.supporting_files {
                    skill_md.push_str(&format!("- {sf}\n"));
                }
                skill_md.push('\n');
            }
            files.push(EmittedFile {
                path: format!(".claude/skills/{}/SKILL.md", slug(&skill.name)),
                content: skill_md,
            });
        }

        // -- .claude/settings.example.json -----------------------------
        let settings_json = serde_json::json!({
            "read_only_default": true,
            "auto_approve": {
                "shell": false,
                "write": false,
                "network": false,
                "delete": false,
                "read": true
            },
            "require_approval": ["shell", "write", "network", "delete"],
            "mcp_context": {
                "load_agents": true,
                "load_skills": true,
                "load_governance": true
            }
        });
        files.push(EmittedFile {
            path: ".claude/settings.example.json".to_string(),
            content: serde_json::to_string_pretty(&settings_json).unwrap_or_default(),
        });

        // -- .claude/hooks/.gitkeep ------------------------------------
        files.push(EmittedFile {
            path: ".claude/hooks/.gitkeep".to_string(),
            content: String::new(),
        });

        // -- .claude/commands/.gitkeep ---------------------------------
        files.push(EmittedFile {
            path: ".claude/commands/.gitkeep".to_string(),
            content: String::new(),
        });

        Ok(files)
    }
}

fn slug(s: &str) -> String {
    s.to_lowercase()
        .replace(' ', "-")
        .replace(|c: char| !c.is_alphanumeric() && c != '-', "")
}
