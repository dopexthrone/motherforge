use crate::storage::project::init_workspace;
use anyhow::Result;
use std::fs;
use std::path::Path;

/// Run the `init` command to create a new MotherForge workspace.
pub fn run(project: &str, workspace: &Path) -> Result<()> {
    let project_dir = workspace.join(project);
    fs::create_dir_all(&project_dir)?;
    init_workspace(&project_dir, project)
}
