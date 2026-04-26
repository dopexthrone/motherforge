pub mod fs;
pub mod project;

use crate::domain::AuditEvent;
use crate::ir::AgentSystemIR;
use anyhow::Result;
use std::path::Path;

/// Abstract storage backend for MotherForge workspaces.
pub trait Storage: Send + Sync {
    /// Read agent system specs for the named pack and produce the intermediate representation.
    fn read_specs(&self, pack_name: &str) -> Result<AgentSystemIR>;

    /// Write generated pack files to storage.
    fn write_pack(&self, pack_name: &str, files: &[(String, String)]) -> Result<()>;

    /// List all available pack names.
    fn list_packs(&self) -> Result<Vec<String>>;

    /// Write a single audit event.
    fn write_audit_event(&self, event: &AuditEvent) -> Result<()>;

    /// Read all audit events for a given pack.
    fn read_audit_events(&self, pack_name: &str) -> Result<Vec<AuditEvent>>;

    /// Return the workspace root path.
    fn workspace_root(&self) -> &Path;
}
