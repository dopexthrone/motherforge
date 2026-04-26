pub mod app;
pub mod views;

use crate::ir::AgentSystemIR;
use anyhow::Result;

/// Run the TUI application with the given IR.
pub fn run_tui(ir: &AgentSystemIR) -> Result<()> {
    app::run_app(ir)
}
