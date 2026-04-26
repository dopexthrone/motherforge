use crate::storage::project::create_pack_scaffold;
use anyhow::Result;
use std::path::Path;

/// Run the `new-pack` command to create a new pack scaffold.
pub fn run(name: &str, workspace: &Path) -> Result<()> {
    create_pack_scaffold(workspace, name)
}
