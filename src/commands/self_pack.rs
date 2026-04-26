use crate::audit::create_event;
use crate::emitters::dispatch_emitter;
use crate::self_host::generate::build_self_pack_ir;
use crate::storage::fs::FilesystemStorage;
use crate::storage::Storage;
use anyhow::Result;
use std::path::Path;

/// Run the `self-pack` command: generate MotherForge's own agent system pack.
pub fn run(workspace: &Path) -> Result<()> {
    println!("Generating self-pack for MotherForge...\n");

    let storage = FilesystemStorage::new(workspace)?;

    // 1. Build the self-pack IR programmatically
    let ir = build_self_pack_ir();

    // 2. Emit for all supported engines
    let engines = vec!["codex", "claude", "kimi", "cursor", "generic"];
    let pack_name = "motherforge-self";
    let mut total_files = 0usize;

    for engine_str in &engines {
        println!("Emitting for engine: {engine_str}");

        let emitter = dispatch_emitter(engine_str)?;
        let emitted = emitter.emit(&ir)?;

        let prefixed: Vec<(String, String)> = emitted
            .iter()
            .map(|f| (format!("{}/{}", engine_str, f.path), f.content.clone()))
            .collect();

        storage.write_pack(pack_name, &prefixed)?;
        total_files += emitted.len();
        println!("  -> {} files", emitted.len());
    }

    // 3. Write the self-pack system spec for reference
    let system_yaml = serde_yaml::to_string(&ir.system)?;
    storage.write_pack(pack_name, &[("specs/system.yaml".to_string(), system_yaml)])?;

    // 4. Audit
    let event = create_event(
        "self-pack",
        "motherforge",
        pack_name,
        "self",
        format!("packs/{pack_name}"),
        "admitted",
        format!("engines={}, total_files={}", engines.len(), total_files),
    );
    storage.write_audit_event(&event)?;

    println!(
        "\nSelf-pack complete: {total_files} files across {} engines",
        engines.len()
    );
    println!("Output: packs/{pack_name}/");

    Ok(())
}
