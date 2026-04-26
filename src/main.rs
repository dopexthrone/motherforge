use anyhow::Result;
use clap::Parser;
use motherforge::cli::{Cli, Commands};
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
        Commands::Schema => commands::schema::run()?,
    }

    Ok(())
}
