pub mod ledger;

use crate::domain::{AuditEvent, EntityId};
use chrono::Utc;
use sha2::{Digest, Sha256};

/// Create a new audit event with a unique EntityId and current timestamp.
pub fn create_event(
    action: impl Into<String>,
    actor: impl Into<String>,
    subject: impl Into<String>,
    input: impl Into<String>,
    output: impl Into<String>,
    decision: impl Into<String>,
    reason: impl Into<String>,
) -> AuditEvent {
    let action = action.into();
    let actor = actor.into();
    let subject = subject.into();
    let input = input.into();
    let output = output.into();
    let decision = decision.into();
    let reason = reason.into();

    let id_input = format!("{action}:{actor}:{subject}:{}", Utc::now().to_rfc3339());
    let id = EntityId::from_content("audit", &id_input);

    AuditEvent {
        id,
        timestamp: Utc::now(),
        action,
        actor,
        subject,
        input_hash: hash_string(&input),
        output_hash: hash_string(&output),
        decision,
        reason,
    }
}

/// Compute SHA-256 hash of input string, returning lowercase hex.
pub fn hash_string(input: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(input.as_bytes());
    hex::encode(hasher.finalize())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hash_string_is_deterministic() {
        let a = hash_string("hello");
        let b = hash_string("hello");
        assert_eq!(a, b);
        assert_eq!(a.len(), 64);
    }

    #[test]
    fn test_create_event_has_fields() {
        let ev = create_event(
            "compile",
            "motherforge",
            "my-pack",
            "specs/",
            "pack/",
            "admitted",
            "all rules passed",
        );
        assert_eq!(ev.action, "compile");
        assert_eq!(ev.actor, "motherforge");
        assert_eq!(ev.subject, "my-pack");
        assert_eq!(ev.decision, "admitted");
        assert_eq!(ev.reason, "all rules passed");
    }
}
