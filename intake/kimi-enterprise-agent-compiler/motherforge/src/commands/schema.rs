use anyhow::Result;

/// Run the `schema` command: output JSON schemas for domain types.
pub fn run() -> Result<()> {
    println!("JSON Schemas for MotherForge domain types\n");

    let agent_system_schema = schemars::schema_for!(crate::domain::AgentSystem);
    let pack_schema = schemars::schema_for!(crate::domain::Pack);
    let validation_report_schema = schemars::schema_for!(crate::domain::ValidationReport);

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

    Ok(())
}
