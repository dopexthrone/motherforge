use super::ids::EntityId;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// An auditable event in the system lifecycle.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct AuditEvent {
    #[serde(default)]
    pub id: EntityId,
    pub timestamp: DateTime<Utc>,
    pub action: String,
    pub actor: String,
    pub subject: String,
    pub input_hash: String,
    pub output_hash: String,
    pub decision: String,
    pub reason: String,
}
