//! Core domain types for MotherForge.

pub mod ids;
pub use ids::EntityId;

pub mod agent_system;
pub use agent_system::{AgentSystem, EngineTarget, RiskLevel};

pub mod agent;
pub use agent::{Agent, EscalationRule};

pub mod skill;
pub use skill::{InvocationMode, Skill};

pub mod tool_policy;
pub use tool_policy::{PermissionLevel, ToolPolicy};

pub mod verification;
pub use verification::{CheckType, Severity, VerificationRule};

pub mod governance;
pub use governance::{Enforcement, GovernanceRule};

pub mod context;
pub use context::{ContextRole, ContextSource, TrustLevel};

pub mod pack;
pub use pack::{
    Finding, GeneratedFile, IntegrityReport, IntegrityStatus, Pack, PackManifest,
    ValidationFinding, ValidationReport, ValidationStatus, ValidationSummary,
};

pub mod audit;
pub use audit::AuditEvent;
