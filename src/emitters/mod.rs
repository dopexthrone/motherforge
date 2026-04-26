pub mod claude;
pub mod codex;
pub mod cursor;
pub mod generic;
pub mod kimi;
pub mod mcp;

use crate::domain::EngineTarget;
use crate::ir::AgentSystemIR;
use thiserror::Error;

/// A single emitted file with path (relative to pack root) and content.
pub struct EmittedFile {
    pub path: String,
    pub content: String,
}

/// Errors that can occur during emission.
#[derive(Debug, Error)]
pub enum EmitterError {
    #[error("Unsupported engine: {0}")]
    UnsupportedEngine(String),
    #[error("Missing required field: {0}")]
    MissingField(String),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

/// Trait for engine-specific emitters.
pub trait EngineEmitter: Send + Sync {
    /// Return the engine target this emitter handles.
    fn engine(&self) -> EngineTarget;

    /// Emit all engine-specific files for the given IR.
    fn emit(&self, ir: &AgentSystemIR) -> Result<Vec<EmittedFile>, EmitterError>;
}

/// Parse an engine string and return the corresponding emitter.
pub fn dispatch_emitter(engine_str: &str) -> Result<Box<dyn EngineEmitter>, EmitterError> {
    match engine_str.to_lowercase().as_str() {
        "codex" => Ok(Box::new(codex::CodexEmitter)),
        "claude" => Ok(Box::new(claude::ClaudeEmitter)),
        "kimi" => Ok(Box::new(kimi::KimiEmitter)),
        "cursor" => Ok(Box::new(cursor::CursorEmitter)),
        "generic" => Ok(Box::new(generic::GenericEmitter)),
        _ => Err(EmitterError::UnsupportedEngine(engine_str.to_string())),
    }
}
