use super::Storage;
use crate::audit::ledger;
use crate::domain::AuditEvent;
use crate::ir::{self, AgentSystemIR};
use anyhow::{bail, Context, Result};
use std::fs;
use std::path::{Path, PathBuf};

/// Filesystem-backed storage implementation for MotherForge workspaces.
pub struct FilesystemStorage {
    root: PathBuf,
}

impl FilesystemStorage {
    pub fn new(root: &Path) -> Result<Self> {
        let root = root.to_path_buf();
        if !root.exists() {
            bail!("Workspace root does not exist: {}", root.display());
        }
        Ok(Self { root })
    }

    /// Path to specs directory for a given pack.
    fn specs_dir(&self, pack_name: &str) -> PathBuf {
        self.root.join("specs").join(pack_name)
    }

    /// Path to packs output directory for a given pack.
    fn packs_dir(&self, pack_name: &str) -> PathBuf {
        self.root.join("packs").join(pack_name)
    }

    /// Read a single combined spec file or merge multiple spec files.
    fn read_combined_spec(&self, pack_name: &str) -> Result<AgentSystemIR> {
        let spec_dir = self.specs_dir(pack_name);

        // Primary: read system.yaml as the base spec file
        let system_path = spec_dir.join("system.yaml");
        if !system_path.exists() {
            bail!("Missing system.yaml for pack '{pack_name}'");
        }

        let system_content = fs::read_to_string(&system_path)
            .with_context(|| format!("Failed to read {}", system_path.display()))?;

        // Build the full YAML by embedding sub-collections
        let mut full_yaml = system_content;

        // Try to read agents
        let agents_path = spec_dir.join("agents.yaml");
        if agents_path.exists() {
            let content = fs::read_to_string(&agents_path)?;
            if !content.trim().is_empty() {
                full_yaml.push('\n');
                full_yaml.push_str(&content);
            }
        }

        // Try to read skills
        let skills_path = spec_dir.join("skills.yaml");
        if skills_path.exists() {
            let content = fs::read_to_string(&skills_path)?;
            if !content.trim().is_empty() {
                full_yaml.push('\n');
                full_yaml.push_str(&content);
            }
        }

        // Try to read tools
        let tools_path = spec_dir.join("tools.yaml");
        if tools_path.exists() {
            let content = fs::read_to_string(&tools_path)?;
            if !content.trim().is_empty() {
                full_yaml.push('\n');
                full_yaml.push_str(&content);
            }
        }

        // Try to read verification rules
        let verification_path = spec_dir.join("verification.yaml");
        if verification_path.exists() {
            let content = fs::read_to_string(&verification_path)?;
            if !content.trim().is_empty() {
                full_yaml.push('\n');
                full_yaml.push_str(&content);
            }
        }

        // Try to read governance rules
        let governance_path = spec_dir.join("governance.yaml");
        if governance_path.exists() {
            let content = fs::read_to_string(&governance_path)?;
            if !content.trim().is_empty() {
                full_yaml.push('\n');
                full_yaml.push_str(&content);
            }
        }

        // Try to read context sources
        let context_path = spec_dir.join("context.yaml");
        if context_path.exists() {
            let content = fs::read_to_string(&context_path)?;
            if !content.trim().is_empty() {
                full_yaml.push('\n');
                full_yaml.push_str(&content);
            }
        }

        // Try to read economic authority policies
        let authority_path = spec_dir.join("authority.yaml");
        if authority_path.exists() {
            let content = fs::read_to_string(&authority_path)?;
            if !content.trim().is_empty() {
                full_yaml.push('\n');
                full_yaml.push_str(&content);
            }
        }

        // Try to read testbench definitions
        let testbench_path = spec_dir.join("testbench.yaml");
        if testbench_path.exists() {
            let content = fs::read_to_string(&testbench_path)?;
            if !content.trim().is_empty() {
                full_yaml.push('\n');
                full_yaml.push_str(&content);
            }
        }

        // Try to read memory unit definitions
        let memory_path = spec_dir.join("memory.yaml");
        if memory_path.exists() {
            let content = fs::read_to_string(&memory_path)?;
            if !content.trim().is_empty() {
                full_yaml.push('\n');
                full_yaml.push_str(&content);
            }
        }

        // Try to read semantic authority interface definitions
        let intent_path = spec_dir.join("intent.yaml");
        if intent_path.exists() {
            let content = fs::read_to_string(&intent_path)?;
            if !content.trim().is_empty() {
                full_yaml.push('\n');
                full_yaml.push_str(&content);
            }
        }

        let proposals_path = spec_dir.join("proposals.yaml");
        if proposals_path.exists() {
            let content = fs::read_to_string(&proposals_path)?;
            if !content.trim().is_empty() {
                full_yaml.push('\n');
                full_yaml.push_str(&content);
            }
        }

        // Parse using the existing IR parser
        ir::parser::parse_spec(&full_yaml)
            .with_context(|| format!("Failed to parse combined spec for pack '{pack_name}'"))
    }
}

impl Storage for FilesystemStorage {
    fn read_specs(&self, pack_name: &str) -> Result<AgentSystemIR> {
        self.read_combined_spec(pack_name)
    }

    fn write_pack(&self, pack_name: &str, files: &[(String, String)]) -> Result<()> {
        let pack_dir = self.packs_dir(pack_name);
        fs::create_dir_all(&pack_dir)
            .with_context(|| format!("Failed to create pack dir: {}", pack_dir.display()))?;

        for (path, content) in files {
            let file_path = pack_dir.join(path);
            if let Some(parent) = file_path.parent() {
                fs::create_dir_all(parent).with_context(|| {
                    format!("Failed to create parent dir: {}", parent.display())
                })?;
            }
            fs::write(&file_path, content)
                .with_context(|| format!("Failed to write {}", file_path.display()))?;
        }

        println!("Wrote {} files to packs/{pack_name}/", files.len());
        Ok(())
    }

    fn list_packs(&self) -> Result<Vec<String>> {
        let specs_dir = self.root.join("specs");
        if !specs_dir.exists() {
            return Ok(Vec::new());
        }
        let mut packs = Vec::new();
        for entry in fs::read_dir(&specs_dir)
            .with_context(|| format!("Failed to read specs dir: {}", specs_dir.display()))?
        {
            let entry = entry?;
            if entry.file_type()?.is_dir() {
                if let Some(name) = entry.file_name().to_str() {
                    packs.push(name.to_string());
                }
            }
        }
        packs.sort();
        Ok(packs)
    }

    fn write_audit_event(&self, event: &AuditEvent) -> Result<()> {
        ledger::append_event(&self.root, event)
    }

    fn read_audit_events(&self, pack_name: &str) -> Result<Vec<AuditEvent>> {
        ledger::read_events(&self.root, pack_name)
    }

    fn workspace_root(&self) -> &Path {
        &self.root
    }
}
