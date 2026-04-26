use crate::audit::create_event;
use crate::domain::AuditQueryReport;
use crate::storage::Storage;
use anyhow::Result;

/// Run the `audit` command: display the audit trail for a pack.
pub fn run(pack_name: &str, storage: impl Storage) -> Result<()> {
    println!("Audit trail for pack: {pack_name}\n");

    let events = storage.read_audit_events(pack_name)?;
    let report = AuditQueryReport {
        schema_version: "motherforge.audit_query_report/v0".to_string(),
        pack_name: pack_name.to_string(),
        state: "AUDIT_READ".to_string(),
        inputs: vec![".motherforge/audit.jsonl".to_string()],
        outputs: vec![format!("packs/{pack_name}/audit-query-report.yaml")],
        event_count: events.len(),
        events: events.clone(),
        approval_required: false,
        evidence: vec![format!("events={}", events.len())],
        created_at: chrono::Utc::now(),
    };
    let report_yaml = serde_yaml::to_string(&report)?;
    storage.write_pack(
        pack_name,
        &[("audit-query-report.yaml".to_string(), report_yaml)],
    )?;

    if events.is_empty() {
        println!("No audit events found for this pack.");
    } else {
        println!("Found {} event(s):\n", events.len());
        for event in &events {
            println!("  [{}] {}", event.timestamp, event.action);
            println!("    Actor:    {}", event.actor);
            println!("    Subject:  {}", event.subject);
            println!("    Decision: {}", event.decision);
            println!("    Reason:   {}", event.reason);
            println!("    Input:    {}", event.input_hash);
            println!("    Output:   {}", event.output_hash);
            println!();
        }
    }

    // Audit the audit command itself
    let event = create_event(
        "audit",
        "motherforge",
        pack_name,
        "audit-query",
        format!("{} events", events.len()),
        "admitted",
        format!("retrieved {} audit events", events.len()),
    );
    storage.write_audit_event(&event)?;

    Ok(())
}
