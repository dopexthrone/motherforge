use anyhow::{bail, Context, Result};
use std::fs;
use std::path::{Path, PathBuf};

/// Locate the MotherForge workspace root by searching upward for `.motherforge/`.
/// If no marker directory is found, returns the given starting directory as the workspace.
pub fn find_workspace(start: &Path) -> Result<PathBuf> {
    let mut current = start;
    loop {
        let marker = current.join(".motherforge");
        if marker.is_dir() {
            return Ok(current.to_path_buf());
        }
        match current.parent() {
            Some(parent) => current = parent,
            None => {
                // No marker found; use starting directory.
                return Ok(start.to_path_buf());
            }
        }
    }
}

/// Initialize a new MotherForge workspace at the given path with the given project name.
pub fn init_workspace(path: &Path, project_name: &str) -> Result<()> {
    let mf_dir = path.join(".motherforge");
    fs::create_dir_all(&mf_dir)
        .with_context(|| format!("Failed to create .motherforge at {}", path.display()))?;

    let config = mf_dir.join("config.yaml");
    let config_content = format!(
        "project: {project_name}\nversion: \"0.1.0\"\ncreated: \"{now}\"\n",
        now = chrono::Utc::now().to_rfc3339()
    );
    fs::write(&config, config_content)
        .with_context(|| format!("Failed to write config to {}", config.display()))?;

    let packs_dir = path.join("packs");
    fs::create_dir_all(&packs_dir)
        .with_context(|| format!("Failed to create packs dir at {}", packs_dir.display()))?;

    let specs_dir = path.join("specs");
    fs::create_dir_all(&specs_dir)
        .with_context(|| format!("Failed to create specs dir at {}", specs_dir.display()))?;

    // Ensure audit ledger file exists
    let audit_file = mf_dir.join("audit.jsonl");
    if !audit_file.exists() {
        fs::write(&audit_file, "")
            .with_context(|| format!("Failed to create audit file: {}", audit_file.display()))?;
    }

    println!("Workspace initialized: {}", path.display());
    println!("Project: {project_name}");
    Ok(())
}

/// Create the standard directory structure for a new pack under `specs/<name>/`.
pub fn create_pack_scaffold(workspace: &Path, name: &str) -> Result<()> {
    let pack_dir = workspace.join("specs").join(name);
    if pack_dir.exists() {
        bail!("Pack '{name}' already exists at {}", pack_dir.display());
    }

    fs::create_dir_all(&pack_dir)
        .with_context(|| format!("Failed to create pack dir: {}", pack_dir.display()))?;

    // Write a minimal system.yaml template
    let system_yaml = pack_dir.join("system.yaml");
    fs::write(
        &system_yaml,
        format!(
            "id: \"{name}-system\"\nname: \"{name}\"\npurpose: \"Agent system: {name}\"\ndomain: \"general\"\ntarget_engines: [\"generic\"]\nauthority_boundary: \"TBD\"\nsuccess_criteria: []\noperators: []\n",
        ),
    )
    .with_context(|| format!("Failed to write system.yaml to {}", system_yaml.display()))?;

    // Write empty agents.yaml
    let agents_yaml = pack_dir.join("agents.yaml");
    fs::write(&agents_yaml, "agents: []\n")
        .with_context(|| format!("Failed to write agents.yaml to {}", agents_yaml.display()))?;

    // Write empty tools.yaml
    let tools_yaml = pack_dir.join("tools.yaml");
    fs::write(&tools_yaml, "tool_policies: []\n")
        .with_context(|| format!("Failed to write tools.yaml to {}", tools_yaml.display()))?;

    println!("Created pack scaffold: specs/{name}/");
    println!("  - system.yaml");
    println!("  - agents.yaml");
    println!("  - tools.yaml");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_workspace_finds_marker() {
        let temp = std::env::temp_dir().join(format!("mf-ws-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&temp);
        fs::create_dir_all(temp.join(".motherforge")).unwrap();

        let found = find_workspace(&temp).unwrap();
        assert_eq!(found, temp);

        let _ = fs::remove_dir_all(&temp);
    }

    #[test]
    fn test_find_workspace_fallback() {
        let temp = std::env::temp_dir().join(format!("mf-fallback-{}", std::process::id()));
        let _ = fs::remove_dir_all(&temp);
        fs::create_dir_all(&temp).unwrap();

        let found = find_workspace(&temp).unwrap();
        assert_eq!(found, temp);

        let _ = fs::remove_dir_all(&temp);
    }
}
