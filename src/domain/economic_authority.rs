use super::ids::EntityId;
use serde::{Deserialize, Serialize};

/// Economic actions an agent may request authority for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum EconomicActionType {
    Spend,
    Subscribe,
    Renew,
    Refund,
    Bill,
    MessageBuyer,
    ChangeCommerce,
}

/// Trust classification for a merchant, buyer, or commerce counterparty.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum MerchantTrustLevel {
    Trusted,
    Known,
    Unknown,
    Untrusted,
}

/// Future-facing local policy for delegated economic authority.
///
/// This is intentionally a spec and validator surface only. It must not initiate
/// payment, billing, refund, subscription, or commerce mutation behavior in v0.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct AgentEconomicAuthorityPolicy {
    #[serde(default)]
    pub id: EntityId,
    pub name: String,
    pub action_type: EconomicActionType,
    pub allowed: bool,
    pub spend_limit: String,
    pub merchant_trust_level: MerchantTrustLevel,
    pub scope: String,
    pub human_approval_required: bool,
    pub audit_required: bool,
    pub denial_message: String,
    pub failure_behavior: String,
    pub dispute_evidence: Vec<String>,
    pub review_cadence: String,
}
