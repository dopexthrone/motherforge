//! MotherForge compiler — transforms a validated AgentSystemIR into a Pack.

use crate::domain::*;
use crate::ir::AgentSystemIR;
use anyhow::Result;

pub mod compile;
pub mod manifest;
pub mod templates;

use compile::compile_pack;
/// The pack compiler orchestrates the compilation pipeline.
pub struct PackCompiler;

impl PackCompiler {
    /// Compile an IR into a complete Pack.
    pub fn compile(ir: &AgentSystemIR) -> Result<Pack> {
        compile_pack(ir)
    }
}
