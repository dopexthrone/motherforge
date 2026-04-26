use super::ids::EntityId;
use serde::{Deserialize, Serialize};

/// The role a context source plays in the system.
/// This is the key innovation of the MotherForge context model.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ContextRole {
    /// Immutable constraint — must always be respected.
    Law,
    /// Direct task guidance.
    Instruction,
    /// Observable data or prior output.
    Evidence,
    /// Aesthetic / style constraint.
    Taste,
    /// Tentative statement requiring validation.
    Hypothesis,
    /// Leftover context that no longer applies.
    Residue,
}

/// Trust level assigned to a context source.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum TrustLevel {
    Trusted,
    Internal,
    External,
    Untrusted,
    Unknown,
}

/// A source of context (file, URL, database, etc.) fed into the system.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ContextSource {
    #[serde(default)]
    pub id: EntityId,
    pub name: String,
    pub kind: String,
    pub path_or_uri: String,
    pub trust_level: TrustLevel,
    pub role: ContextRole,
    pub freshness_policy: String,
    pub admission_policy: String,
}
