use anyhow::Result;

/// Run the `schema` command: output JSON schemas for domain types.
pub fn run() -> Result<()> {
    println!("JSON Schemas for MotherForge domain types\n");

    let agent_system_schema = schemars::schema_for!(crate::domain::AgentSystem);
    let pack_schema = schemars::schema_for!(crate::domain::Pack);
    let compile_report_schema = schemars::schema_for!(crate::domain::CompileReport);
    let emission_report_schema = schemars::schema_for!(crate::domain::EmissionReport);
    let audit_query_report_schema = schemars::schema_for!(crate::domain::AuditQueryReport);
    let validation_report_schema = schemars::schema_for!(crate::domain::ValidationReport);
    let next_action_report_schema = schemars::schema_for!(crate::domain::NextActionReport);
    let authority_policy_schema =
        schemars::schema_for!(crate::domain::AgentEconomicAuthorityPolicy);
    let testbench_schema = schemars::schema_for!(crate::domain::Testbench);
    let memory_unit_schema = schemars::schema_for!(crate::domain::MemoryUnit);

    println!("--- AgentSystem ---");
    println!("{}", serde_json::to_string_pretty(&agent_system_schema)?);
    println!();

    println!("--- Pack ---");
    println!("{}", serde_json::to_string_pretty(&pack_schema)?);
    println!();

    println!("--- ValidationReport ---");
    println!(
        "{}",
        serde_json::to_string_pretty(&validation_report_schema)?
    );
    println!();

    println!("--- CompileReport ---");
    println!("{}", serde_json::to_string_pretty(&compile_report_schema)?);
    println!();

    println!("--- EmissionReport ---");
    println!("{}", serde_json::to_string_pretty(&emission_report_schema)?);
    println!();

    println!("--- AuditQueryReport ---");
    println!(
        "{}",
        serde_json::to_string_pretty(&audit_query_report_schema)?
    );
    println!();

    println!("--- NextActionReport ---");
    println!(
        "{}",
        serde_json::to_string_pretty(&next_action_report_schema)?
    );
    println!();

    println!("--- AgentEconomicAuthorityPolicy ---");
    println!(
        "{}",
        serde_json::to_string_pretty(&authority_policy_schema)?
    );
    println!();

    println!("--- Testbench ---");
    println!("{}", serde_json::to_string_pretty(&testbench_schema)?);
    println!();

    println!("--- MemoryUnit ---");
    println!("{}", serde_json::to_string_pretty(&memory_unit_schema)?);

    Ok(())
}
