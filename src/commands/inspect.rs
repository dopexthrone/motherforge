use crate::audit::create_event;
use crate::storage::Storage;
use anyhow::Result;

/// Run the `inspect` command to display pack contents and metadata.
pub fn run(pack_name: &str, storage: impl Storage) -> Result<()> {
    println!("Inspecting pack: {pack_name}\n");

    let ir = storage.read_specs(pack_name)?;

    println!("=== System ===");
    println!("  Name:        {}", ir.system.name);
    println!("  Purpose:     {}", ir.system.purpose);
    println!("  Domain:      {}", ir.system.domain);
    println!("  Authority:   {}", ir.system.authority_boundary);
    println!("  Engines:     {:?}", ir.system.target_engines);
    println!("  Risk Level:  {:?}", ir.system.risk_level);

    println!("\n=== Agents ({}) ===", ir.agents.len());
    for agent in &ir.agents {
        println!("  - {} ({})", agent.name, agent.role);
        println!("    Purpose: {}", agent.purpose);
        println!("    Memory:  {}", agent.memory_policy);
        println!("    Isolate: {}", agent.isolation_policy);
        if !agent.allowed_tools.is_empty() {
            println!("    Tools:   {}", agent.allowed_tools.join(", "));
        }
        if !agent.forbidden_actions.is_empty() {
            println!("    Forbidden: {}", agent.forbidden_actions.join(", "));
        }
    }

    println!("\n=== Skills ({}) ===", ir.skills.len());
    for skill in &ir.skills {
        println!(
            "  - {}: {} (trigger: {}, mode: {:?})",
            skill.name, skill.description, skill.trigger, skill.invocation_mode
        );
    }

    println!("\n=== Tool Policies ({}) ===", ir.tool_policies.len());
    for policy in &ir.tool_policies {
        println!(
            "  - {}: allowed={} permission={:?} audit={} approval={}",
            policy.tool_name,
            policy.allowed,
            policy.permission_level,
            policy.audit_required,
            policy.human_approval_required
        );
    }

    println!(
        "\n=== Verification Rules ({}) ===",
        ir.verification_rules.len()
    );
    for rule in &ir.verification_rules {
        println!(
            "  - {} [{:?}]: {} (severity: {:?})",
            rule.name, rule.check_type, rule.instruction, rule.severity
        );
    }

    println!("\n=== Governance Rules ({}) ===", ir.governance_rules.len());
    for rule in &ir.governance_rules {
        println!(
            "  - {}: {} (enforcement: {:?})",
            rule.name, rule.rule, rule.enforcement
        );
    }

    println!("\n=== Context Sources ({}) ===", ir.context_sources.len());
    for ctx in &ir.context_sources {
        println!(
            "  - {}: {} ({:?}, trust: {:?})",
            ctx.name, ctx.path_or_uri, ctx.role, ctx.trust_level
        );
    }

    // Audit
    let event = create_event(
        "inspect",
        "motherforge",
        pack_name,
        format!("specs/{pack_name}"),
        "display",
        "admitted",
        "inspection completed",
    );
    storage.write_audit_event(&event)?;

    Ok(())
}
