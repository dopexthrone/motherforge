use crate::audit::create_event;
use crate::storage::Storage;
use anyhow::Result;

/// Run the `audit` command: display the audit trail for a pack.
pub fn run(pack_name: &str, storage: impl Storage) -> Result<()> {
    println!("Audit trail for pack: {pack_name}\n");

    let events = storage.read_audit_events(pack_name)?;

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
