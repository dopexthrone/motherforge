use anyhow::Result;
use clap::Parser;
use motherforge::cli::{ArtifactCommands, Cli, Commands, GraphCommands, ProposalCommands};
use motherforge::commands;
use motherforge::storage::fs::FilesystemStorage;
use motherforge::storage::project::find_workspace;

fn main() -> Result<()> {
    let args = Cli::parse();

    let workspace = match &args.workspace {
        Some(w) => w.clone(),
        None => find_workspace(&std::env::current_dir()?)?,
    };

    let storage = FilesystemStorage::new(&workspace)?;

    match args.command {
        Commands::Init { project } => commands::init::run(&project, &workspace)?,
        Commands::NewPack { name } => commands::new_pack::run(&name, &workspace)?,
        Commands::Compile { pack } => commands::compile::run(&pack, storage)?,
        Commands::Validate { pack } => commands::validate::run(&pack, storage)?,
        Commands::Emit { engine, pack } => commands::emit::run(&engine, &pack, storage)?,
        Commands::Inspect { pack } => commands::inspect::run(&pack, storage)?,
        Commands::SelfPack => commands::self_pack::run(&workspace)?,
        Commands::Audit { pack } => commands::audit_cmd::run(&pack, storage)?,
        Commands::NextAction { pack } => commands::next_action::run(&pack, storage)?,
        Commands::Proposal { command } => match command {
            ProposalCommands::List { pack } => commands::proposal::list(&pack, storage)?,
            ProposalCommands::Decide {
                pack,
                proposal,
                status,
                reason,
                decided_by,
            } => {
                commands::proposal::decide(&pack, &proposal, status, &reason, &decided_by, storage)?
            }
            ProposalCommands::Promote {
                pack,
                proposal,
                artifact,
                validation_report,
                audit_event,
            } => commands::proposal::promote(
                &pack,
                &proposal,
                &artifact,
                &validation_report,
                &audit_event,
                storage,
            )?,
        },
        Commands::Graph { command } => match command {
            GraphCommands::Export => commands::graph::export(storage)?,
            GraphCommands::Tasks => commands::graph::tasks(storage)?,
            GraphCommands::Serve { port } => commands::graph::serve(storage, port)?,
        },
        Commands::Artifacts { command } => match command {
            ArtifactCommands::Preview => commands::artifacts::preview()?,
        },
        Commands::Schema => commands::schema::run()?,
    }

    Ok(())
}
