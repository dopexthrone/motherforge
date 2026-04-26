use crate::domain::AuditEvent;
use anyhow::{Context, Result};
use std::fs::OpenOptions;
use std::io::{BufRead, Write};
use std::path::Path;

/// Append a single audit event to the JSONL ledger for the given workspace directory.
/// Events are written to `<dir>/.motherforge/audit.jsonl`.
pub fn append_event(dir: &Path, event: &AuditEvent) -> Result<()> {
    let audit_dir = dir.join(".motherforge");
    std::fs::create_dir_all(&audit_dir)
        .with_context(|| format!("Failed to create audit dir: {}", audit_dir.display()))?;

    let ledger_path = audit_dir.join("audit.jsonl");
    let line = serde_json::to_string(event).with_context(|| "Failed to serialize audit event")?;

    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&ledger_path)
        .with_context(|| format!("Failed to open ledger: {}", ledger_path.display()))?;

    writeln!(file, "{line}")
        .with_context(|| format!("Failed to write to ledger: {}", ledger_path.display()))?;

    Ok(())
}

/// Read all audit events from the JSONL ledger, optionally filtering by pack name.
/// If `pack_name` is empty, returns all events.
pub fn read_events(dir: &Path, pack_name: &str) -> Result<Vec<AuditEvent>> {
    let ledger_path = dir.join(".motherforge").join("audit.jsonl");

    if !ledger_path.exists() {
        return Ok(Vec::new());
    }

    let file = std::fs::File::open(&ledger_path)
        .with_context(|| format!("Failed to open ledger: {}", ledger_path.display()))?;
    let reader = std::io::BufReader::new(file);
    let mut events = Vec::new();

    for (idx, line) in reader.lines().enumerate() {
        let line = line.with_context(|| format!("Failed to read line {} from ledger", idx + 1))?;
        if line.trim().is_empty() {
            continue;
        }
        let event: AuditEvent = serde_json::from_str(&line)
            .with_context(|| format!("Failed to parse audit event on line {}", idx + 1))?;

        if pack_name.is_empty() || event.subject == pack_name {
            events.push(event);
        }
    }

    Ok(events)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audit::create_event;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

    fn temp_dir() -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let counter = TEMP_COUNTER.fetch_add(1, Ordering::SeqCst);
        std::env::temp_dir().join(format!(
            "motherforge-test-{}-{nanos}-{counter}",
            std::process::id()
        ))
    }

    #[test]
    fn test_append_and_read_roundtrip() {
        let dir = temp_dir();
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let ev = create_event("compile", "test", "my-pack", "in", "out", "ok", "test");
        append_event(&dir, &ev).unwrap();

        let events = read_events(&dir, "my-pack").unwrap();
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].action, "compile");

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_read_filter_by_pack() {
        let dir = temp_dir();
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let ev1 = create_event("a", "test", "pack-a", "in", "out", "ok", "test");
        let ev2 = create_event("b", "test", "pack-b", "in", "out", "ok", "test");
        append_event(&dir, &ev1).unwrap();
        append_event(&dir, &ev2).unwrap();

        let events = read_events(&dir, "pack-a").unwrap();
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].subject, "pack-a");

        let _ = std::fs::remove_dir_all(&dir);
    }
}
