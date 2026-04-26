use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "motherforge")]
#[command(about = "Enterprise-grade agent-system compiler")]
#[command(version = "0.1.0")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,

    /// Optional workspace directory (defaults to current dir)
    #[arg(short, long, global = true)]
    pub workspace: Option<PathBuf>,

    /// Enable verbose output
    #[arg(short, long, global = true)]
    pub verbose: bool,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Initialize a new MotherForge workspace
    Init {
        /// Project name
        project: String,
    },

    /// Create a new pack scaffold
    NewPack {
        /// Pack name
        name: String,
    },

    /// Compile a pack from specs
    Compile {
        /// Pack name
        pack: String,
    },

    /// Validate a pack against governance rules
    Validate {
        /// Pack name
        pack: String,
    },

    /// Emit a pack for a specific engine
    Emit {
        /// Target engine (codex, claude, kimi, cursor, generic)
        engine: String,
        /// Pack name
        pack: String,
    },

    /// Inspect a pack's contents and metadata
    Inspect {
        /// Pack name
        pack: String,
    },

    /// Generate self-pack for MotherForge itself
    SelfPack,

    /// Audit trail for a pack
    Audit {
        /// Pack name
        pack: String,
    },

    /// Emit a machine-readable continuation step for a pack
    NextAction {
        /// Pack name
        pack: String,
    },

    /// Output JSON schemas for domain types
    Schema,
}
