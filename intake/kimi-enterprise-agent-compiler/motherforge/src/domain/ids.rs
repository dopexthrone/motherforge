use serde::{Deserialize, Serialize};
use std::fmt;
use uuid::Uuid;

/// Wrapper around a UUID string that provides deterministic v5 generation.
#[derive(Clone, PartialEq, Eq, Hash, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(transparent)]
pub struct EntityId(pub String);

impl EntityId {
    /// Generate a random UUID v4.
    pub fn new() -> Self {
        EntityId(Uuid::new_v4().to_string())
    }

    /// Deterministic UUID v5 from a namespace and content name.
    pub fn from_content(namespace: &str, name: &str) -> Self {
        let ns = Uuid::new_v5(&Uuid::NAMESPACE_OID, namespace.as_bytes());
        let id = Uuid::new_v5(&ns, name.as_bytes());
        EntityId(id.to_string())
    }
}

impl Default for EntityId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for EntityId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl fmt::Debug for EntityId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "EntityId({})", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic_v5() {
        let a = EntityId::from_content("agents", "checkout");
        let b = EntityId::from_content("agents", "checkout");
        assert_eq!(a, b);
    }

    #[test]
    fn display_trait() {
        let id = EntityId::from_content("test", "foo");
        let s = format!("{}", id);
        assert_eq!(s, id.0);
    }
}
