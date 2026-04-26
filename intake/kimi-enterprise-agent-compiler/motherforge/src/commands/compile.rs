use crate::audit::create_event;
use crate::emitters::mcp::validate_safe_defaults;
use crate::storage::Storage;
use anyhow::Result;

/// Run the `compile` command: read specs, validate safe defaults, produce output.
pub fn run(pack_name: &str, storage: impl Storage) -> Result<()> {
    println!("Compiling pack: {pack_name}");

    // 1. Read specs
    let ir = storage.read_specs(pack_name)?;

    // 2. Validate safe defaults on tool policies
    let warnings = validate_safe_defaults(&ir.tool_policies);
    if !warnings.is_empty() {
        println!("\nSafety warnings:");
        for w in &warnings {
            println!("  ! {w}");
        }
    }

    // 3. Write a compilation report as a marker file
    let report = format!(
        "pack: {pack_name}\ncompiled_at: \"{now}\"\nagents: {agents}\nskills: {skills}\ntool_policies: {tools}\nverification_rules: {verif}\ngovernance_rules: {gov}\nwarnings: {warnings}\n",
        now = chrono::Utc::now().to_rfc3339(),
        agents = ir.agents.len(),
        skills = ir.skills.len(),
        tools = ir.tool_policies.len(),
        verif = ir.verification_rules.len(),
        gov = ir.governance_rules.len(),
        warnings = warnings.len(),
    );
    storage.write_pack(
        pack_name,
        &[("compilation-report.yaml".to_string(), report)],
    )?;

    // 4. Audit
    let decision = if warnings.is_empty() {
        "admitted"
    } else {
        "admitted_with_warnings"
    };
    let event = create_event(
        "compile",
        "motherforge",
        pack_name,
        format!("specs/{pack_name}"),
        format!("packs/{pack_name}"),
        decision,
        format!(
            "agents={}, skills={}, tools={}, warnings={}",
            ir.agents.len(),
            ir.skills.len(),
            ir.tool_policies.len(),
            warnings.len()
        ),
    );
    storage.write_audit_event(&event)?;

    println!("\nCompiled: {pack_name}");
    println!("  Agents:       {}", ir.agents.len());
    println!("  Skills:       {}", ir.skills.len());
    println!("  Tool Policies: {}", ir.tool_policies.len());
    println!("  Verification Rules: {}", ir.verification_rules.len());
    println!("  Governance Rules:   {}", ir.governance_rules.len());
    println!("  Warnings:     {}", warnings.len());

    Ok(())
}
