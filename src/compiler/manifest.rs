//! Manifest generation for compiled packs.

use crate::domain::PackManifest;
use crate::ir::AgentSystemIR;
use chrono::Utc;

/// Generate a pack manifest from the IR and file list.
pub fn generate_manifest(ir: &AgentSystemIR, file_paths: &[String]) -> PackManifest {
    PackManifest {
        pack_id: ir.system.id.to_string(),
        system_name: ir.system.name.clone(),
        version: "1.0.0".into(),
        created_at: Utc::now(),
        target_engines: ir.system.target_engines.clone(),
        files: file_paths.to_vec(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::*;

    #[test]
    fn manifest_has_correct_fields() {
        let system = AgentSystem {
            id: EntityId::from_content("test", "sys"),
            name: "TestSystem".into(),
            purpose: "testing".into(),
            domain: "test".into(),
            target_engines: vec![EngineTarget::Claude],
            risk_level: RiskLevel::Low,
            authority_boundary: "none".into(),
            success_criteria: vec![],
            operators: vec![],
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        };
        let ir = AgentSystemIR::new(system);
        let manifest = generate_manifest(&ir, &["README.md".into()]);
        assert_eq!(manifest.system_name, "TestSystem");
        assert_eq!(manifest.files.len(), 1);
        assert!(manifest.files.contains(&"README.md".into()));
    }
}
