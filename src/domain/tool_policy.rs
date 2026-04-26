use super::ids::EntityId;
use serde::{Deserialize, Serialize};

/// Granular permission levels for tool access.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum PermissionLevel {
    Deny,
    Read,
    Write,
    Shell,
    Network,
    Browser,
    Delete,
    Secret,
    Database,
    Email,
    Payment,
    Deploy,
}

impl PermissionLevel {
    /// Returns true if this permission level is considered high-risk.
    pub fn is_high_risk(&self) -> bool {
        matches!(
            self,
            PermissionLevel::Shell
                | PermissionLevel::Write
                | PermissionLevel::Network
                | PermissionLevel::Delete
                | PermissionLevel::Payment
                | PermissionLevel::Deploy
        )
    }
}

/// A policy controlling access to a specific tool.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ToolPolicy {
    #[serde(default)]
    pub id: EntityId,
    pub tool_name: String,
    pub tool_kind: String,
    pub allowed: bool,
    pub permission_level: PermissionLevel,
    pub scope: String,
    pub human_approval_required: bool,
    pub audit_required: bool,
    pub network_access: bool,
    pub filesystem_access: bool,
    pub rationale: String,
    pub denial_message: String,
}
