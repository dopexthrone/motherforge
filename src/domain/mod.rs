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

pub mod memory_unit;
pub use memory_unit::{MemoryStatus, MemoryType, MemoryUnit};

pub mod testbench;
pub use testbench::Testbench;

pub mod semantic_authority;
pub use semantic_authority::{
    ActionAuthorityClass, ActionGraph, ActionNode, AmbiguityLevel, ConfidenceLevel,
    ExcavatedMeaning, SemanticIntent,
};

pub mod structure_proposal;
pub use structure_proposal::{
    PromotionDecision, PromotionEvent, ProposalStatus, StructuralEdge, StructuralEdgeType,
    StructureProposal,
};

pub mod system_graph;
pub use system_graph::{
    BuildSurfaceRecommendation, GraphEdge, GraphGauge, GraphHealthState, GraphNode, HealthSignal,
    SystemGraph,
};

pub mod economic_authority;
pub use economic_authority::{
    AgentEconomicAuthorityPolicy, EconomicActionType, MerchantTrustLevel,
};

pub mod pack;
pub use pack::{
    AuditQueryReport, CompileReport, EmissionReport, Finding, GeneratedFile, IntegrityReport,
    IntegrityStatus, NextAction, NextActionReport, Pack, PackManifest, ValidationFinding,
    ValidationReport, ValidationStatus, ValidationSummary,
};

pub mod audit;
pub use audit::AuditEvent;
