use super::{EmittedFile, EmitterError, EngineEmitter};
use crate::domain::EngineTarget;
use crate::ir::AgentSystemIR;

/// Emitter for Cursor IDE engine.
pub struct CursorEmitter;

impl EngineEmitter for CursorEmitter {
    fn engine(&self) -> EngineTarget {
        EngineTarget::Cursor
    }

    fn emit(&self, ir: &AgentSystemIR) -> Result<Vec<EmittedFile>, EmitterError> {
        let mut files = Vec::new();

        // -- CURSOR.md ------------------------------------------------
        let mut cursor_md = String::new();
        cursor_md.push_str("# Cursor Rules\n\n");
        cursor_md.push_str(&format!("## {}\n\n", ir.system.name));

        cursor_md.push_str("### Global Rules\n\n");
        cursor_md.push_str(&format!("- **Domain**: {}\n", ir.system.domain));
        cursor_md.push_str(&format!(
            "- **Authority Boundary**: {}\n",
            ir.system.authority_boundary
        ));
        cursor_md.push_str(&format!(
            "- **Target Engines**: {:?}\n\n",
            ir.system.target_engines
        ));

        cursor_md.push_str("### Agent Rules\n\n");
        for agent in &ir.agents {
            cursor_md.push_str(&format!("#### {}\n\n", agent.name));
            cursor_md.push_str(&format!("- Role: {}\n", agent.role));
            cursor_md.push_str(&format!("- Purpose: {}\n", agent.purpose));
            if !agent.forbidden_actions.is_empty() {
                cursor_md.push_str("- Forbidden:\n");
                for a in &agent.forbidden_actions {
                    cursor_md.push_str(&format!("  - {a}\n"));
                }
            }
            if !agent.forbidden_tools.is_empty() {
                cursor_md.push_str("- Forbidden Tools:\n");
                for t in &agent.forbidden_tools {
                    cursor_md.push_str(&format!("  - {t}\n"));
                }
            }
            cursor_md.push('\n');
        }

        cursor_md.push_str("### Governance\n\n");
        for rule in &ir.governance_rules {
            cursor_md.push_str(&format!(
                "- **{}**: {} (enforcement: {:?})\n",
                rule.name, rule.rule, rule.enforcement
            ));
        }
        cursor_md.push('\n');

        files.push(EmittedFile {
            path: "CURSOR.md".to_string(),
            content: cursor_md,
        });

        // -- .cursor/rules/<name>.mdc ----------------------------------
        for agent in &ir.agents {
            let mut mdc = String::new();
            mdc.push_str("---\n");
            mdc.push_str(&format!(
                "description: Rules for {} - {}\n",
                agent.name, agent.role
            ));
            mdc.push_str("glob: \"**/*\"\n");
            mdc.push_str("---\n\n");
            mdc.push_str(&format!("# {}\n\n", agent.name));
            mdc.push_str(&format!("**Role**: {}\n\n", agent.role));
            mdc.push_str(&format!("**Purpose**: {}\n\n", agent.purpose));

            if !agent.responsibilities.is_empty() {
                mdc.push_str("## Responsibilities\n\n");
                for r in &agent.responsibilities {
                    mdc.push_str(&format!("- {r}\n"));
                }
                mdc.push('\n');
            }

            if !agent.forbidden_actions.is_empty() {
                mdc.push_str("## Always Ignore / Forbidden\n\n");
                for a in &agent.forbidden_actions {
                    mdc.push_str(&format!("- {a}\n"));
                }
                mdc.push('\n');
            }

            if !agent.forbidden_tools.is_empty() {
                mdc.push_str("## Forbidden Tools\n\n");
                for t in &agent.forbidden_tools {
                    mdc.push_str(&format!("- {t}\n"));
                }
                mdc.push('\n');
            }

            if !agent.required_inputs.is_empty() {
                mdc.push_str("## Required Inputs\n\n");
                for inp in &agent.required_inputs {
                    mdc.push_str(&format!("- {inp}\n"));
                }
                mdc.push('\n');
            }

            if !agent.allowed_tools.is_empty() {
                mdc.push_str("## Allowed Tools\n\n");
                for t in &agent.allowed_tools {
                    mdc.push_str(&format!("- {t}\n"));
                }
                mdc.push('\n');
            }

            if !agent.escalation_rules.is_empty() {
                mdc.push_str("## Escalation\n\n");
                for esc in &agent.escalation_rules {
                    mdc.push_str(&format!(
                        "- **Condition**: {} | **Action**: {}\n",
                        esc.condition, esc.action
                    ));
                }
                mdc.push('\n');
            }

            mdc.push_str(&format!("## Memory Policy\n{}\n\n", agent.memory_policy));
            mdc.push_str(&format!(
                "## Isolation Policy\n{}\n\n",
                agent.isolation_policy
            ));

            files.push(EmittedFile {
                path: format!(".cursor/rules/{}.mdc", slug(&agent.name)),
                content: mdc,
            });
        }

        // -- prompts/cursor-build.md -----------------------------------
        let build_md = format!(
            "# Cursor Build Prompt\n\n## System\n- **Name**: {}\n- **Domain**: {}\n\n## Build Steps\n\n1. Load all `.cursor/rules/*.mdc` files\n2. Validate agent authority boundaries\n3. Check forbidden actions against tool policies\n4. Confirm governance rules are loaded\n5. Generate implementation following domain: {}\n6. Emit files to engine-specific directories\n",
            ir.system.name, ir.system.domain, ir.system.domain,
        );
        files.push(EmittedFile {
            path: "prompts/cursor-build.md".to_string(),
            content: build_md,
        });

        Ok(files)
    }
}

fn slug(s: &str) -> String {
    s.to_lowercase()
        .replace(' ', "-")
        .replace(|c: char| !c.is_alphanumeric() && c != '-', "")
}
