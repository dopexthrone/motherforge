use super::{EmittedFile, EmitterError, EngineEmitter};
use crate::domain::EngineTarget;
use crate::ir::AgentSystemIR;

/// Emitter for OpenAI Codex engine.
pub struct CodexEmitter;

impl EngineEmitter for CodexEmitter {
    fn engine(&self) -> EngineTarget {
        EngineTarget::Codex
    }

    fn emit(&self, ir: &AgentSystemIR) -> Result<Vec<EmittedFile>, EmitterError> {
        let mut files = Vec::new();

        // -- AGENTS.md ------------------------------------------------
        let mut agents_md = String::new();
        agents_md.push_str("# Agent System Specification\n\n");
        agents_md.push_str(&format!("## {}\n\n", ir.system.name));
        agents_md.push_str("### Project Purpose\n\n");
        agents_md.push_str(&format!("{}\n\n", ir.system.purpose));
        agents_md.push_str("### Architecture\n\n");
        agents_md.push_str(&format!("- **Domain**: {}\n", ir.system.domain));
        agents_md.push_str(&format!(
            "- **Authority Boundary**: {}\n",
            ir.system.authority_boundary
        ));
        agents_md.push_str(&format!(
            "- **Target Engines**: {:?}\n\n",
            ir.system.target_engines
        ));

        agents_md.push_str("### Agents\n\n");
        agents_md.push_str("| Agent | Role |\n");
        agents_md.push_str("|-------|------|\n");
        for agent in &ir.agents {
            agents_md.push_str(&format!("| **{}** | {} |\n", agent.name, agent.role));
        }
        agents_md.push('\n');

        agents_md.push_str("### Forbidden Actions\n\n");
        for agent in &ir.agents {
            if !agent.forbidden_actions.is_empty() {
                agents_md.push_str(&format!("**{}**:\n", agent.name));
                for action in &agent.forbidden_actions {
                    agents_md.push_str(&format!("- {action}\n"));
                }
                agents_md.push('\n');
            }
        }

        agents_md.push_str("### Governance Rules\n\n");
        for rule in &ir.governance_rules {
            agents_md.push_str(&format!(
                "- **{}**: {} (enforcement: {:?}; rationale: {}; escalation: {}; audit_event: {})\n",
                rule.name, rule.rule, rule.enforcement, rule.rationale, rule.escalation, rule.audit_event
            ));
        }
        agents_md.push('\n');

        agents_md.push_str("### Verification Rules\n\n");
        for rule in &ir.verification_rules {
            agents_md.push_str(&format!(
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
        agents_md.push('\n');

        agents_md.push_str("### Tool Policies\n\n");
        for policy in &ir.tool_policies {
            let status = if policy.allowed { "allowed" } else { "denied" };
            agents_md.push_str(&format!(
                "- **{}** ({}): {} | permission={:?} | scope={} | approval={} | audit={} | rationale={} | denial={}\n",
                policy.tool_name,
                policy.tool_kind,
                status,
                policy.permission_level,
                policy.scope,
                policy.human_approval_required,
                policy.audit_required,
                policy.rationale,
                policy.denial_message
            ));
        }
        agents_md.push('\n');

        agents_md.push_str("### Agent Economic Authority Policies\n\n");
        if ir.authority_policies.is_empty() {
            agents_md.push_str(
                "- No economic authority policies defined. Economic actions remain denied.\n",
            );
        }
        for policy in &ir.authority_policies {
            let status = if policy.allowed { "allowed" } else { "denied" };
            agents_md.push_str(&format!(
                "- **{}** ({}): action={:?} | spend_limit={} | merchant_trust={:?} | scope={} | approval={} | audit={} | denial={} | failure={} | dispute_evidence={} | review={}\n",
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
        agents_md.push('\n');

        agents_md.push_str("### Context Sources\n\n");
        for ctx in &ir.context_sources {
            agents_md.push_str(&format!(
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
        agents_md.push('\n');

        files.push(EmittedFile {
            path: "AGENTS.md".to_string(),
            content: agents_md,
        });

        // -- .codex/pack.yaml ------------------------------------------
        let pack_yaml = format!(
            "system:\n  name: {}\n  purpose: {}\n  domain: {}\n  authority_boundary: {}\n  target_engines: {:?}\n  agent_count: {}\n  skill_count: {}\n  tool_policy_count: {}\n  authority_policy_count: {}\n  verification_rule_count: {}\n  governance_rule_count: {}\n  context_source_count: {}\n",
            ir.system.name,
            ir.system.purpose,
            ir.system.domain,
            ir.system.authority_boundary,
            ir.system.target_engines,
            ir.agents.len(),
            ir.skills.len(),
            ir.tool_policies.len(),
            ir.authority_policies.len(),
            ir.verification_rules.len(),
            ir.governance_rules.len(),
            ir.context_sources.len(),
        );
        files.push(EmittedFile {
            path: ".codex/pack.yaml".to_string(),
            content: pack_yaml,
        });

        // -- prompts/build.md ------------------------------------------
        let build_md = format!(
            "# Build Prompt\n\n## System\n- **Name**: {}\n- **Domain**: {}\n\n## Build Instructions\n\n1. Review all agent specifications in `AGENTS.md`\n2. Verify forbidden actions are respected\n3. Confirm tool policies align with domain constraints\n4. Apply governance rules before code generation\n5. Emit artifacts to the appropriate engine directory\n",
            ir.system.name, ir.system.domain,
        );
        files.push(EmittedFile {
            path: "prompts/build.md".to_string(),
            content: build_md,
        });

        // -- prompts/review.md -----------------------------------------
        let review_md = format!(
            "# Review Prompt\n\n## System\n- **Name**: {}\n\n## Review Checklist\n\n- [ ] All forbidden actions are documented and enforced\n- [ ] Tool policies match declared permission levels\n- [ ] Governance rules are applied consistently\n- [ ] No unauthorized scope escalation\n- [ ] Audit trail is complete for all privileged operations\n- [ ] Verification rules pass before admission\n",
            ir.system.name,
        );
        files.push(EmittedFile {
            path: "prompts/review.md".to_string(),
            content: review_md,
        });

        Ok(files)
    }
}
