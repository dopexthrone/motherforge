use clap::{Parser, Subcommand, ValueEnum};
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

    /// Inspect or update structure proposal lifecycle records
    Proposal {
        #[command(subcommand)]
        command: ProposalCommands,
    },

    /// Export or serve the local control-room graph
    Graph {
        #[command(subcommand)]
        command: GraphCommands,
    },

    /// Preview admitted MotherForge visual artifacts
    Artifacts {
        #[command(subcommand)]
        command: ArtifactCommands,
    },

    /// Output JSON schemas for domain types
    Schema,
}

#[derive(Subcommand, Debug)]
pub enum ArtifactCommands {
    /// Render a local text preview of the visual vocabulary
    Preview,
}

#[derive(Subcommand, Debug)]
pub enum GraphCommands {
    /// Export the local control-room graph artifacts
    Export,

    /// Emit ranked build surfaces from graph pressure
    Tasks,

    /// Serve the local control-room viewer on 127.0.0.1
    Serve {
        /// Localhost port
        #[arg(long, default_value_t = 4177)]
        port: u16,
    },
}

#[derive(Subcommand, Debug)]
pub enum ProposalCommands {
    /// List structural edges, proposals, decisions, and promotion events
    List {
        /// Pack name
        pack: String,
    },

    /// Record an accept, deny, or defer decision for a structure proposal
    Decide {
        /// Pack name
        pack: String,
        /// Structure proposal name
        proposal: String,
        /// Decision status
        #[arg(long)]
        status: ProposalDecisionArg,
        /// Decision reason
        #[arg(long)]
        reason: String,
        /// Deciding authority
        #[arg(long, default_value = "alex")]
        decided_by: String,
    },

    /// Record that an accepted proposal became a concrete artifact
    Promote {
        /// Pack name
        pack: String,
        /// Structure proposal name
        proposal: String,
        /// Promoted artifact path or identifier
        #[arg(long)]
        artifact: String,
        /// Validation report reference proving promotion
        #[arg(long)]
        validation_report: String,
        /// Audit event reference proving promotion
        #[arg(long)]
        audit_event: String,
    },
}

#[derive(Clone, Debug, ValueEnum)]
pub enum ProposalDecisionArg {
    Accepted,
    Denied,
    Deferred,
}
