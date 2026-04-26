use crate::audit::create_event;
use crate::emitters::dispatch_emitter;
use crate::storage::Storage;
use anyhow::Result;

/// Run the `emit` command: produce engine-specific files for a pack.
pub fn run(engine_str: &str, pack_name: &str, storage: impl Storage) -> Result<()> {
    let engine_str = engine_str.to_lowercase();
    println!("Emitting pack '{pack_name}' for engine: {engine_str}");

    // 1. Read specs
    let ir = storage.read_specs(pack_name)?;

    // 2. Dispatch emitter by string
    let emitter =
        dispatch_emitter(&engine_str).map_err(|e| anyhow::anyhow!("Emitter error: {e}"))?;
    let emitted_files = emitter.emit(&ir)?;

    // 3. Write emitted files to engine-specific subdirectory
    let engine_subdir = engine_str.clone();
    let prefixed_files: Vec<(String, String)> = emitted_files
        .iter()
        .map(|f| {
            (
                format!(".emitted/{}/{}", engine_subdir, f.path),
                f.content.clone(),
            )
        })
        .collect();

    storage.write_pack(pack_name, &prefixed_files)?;

    // 4. Audit
    let event = create_event(
        "emit",
        "motherforge",
        pack_name,
        format!("specs/{pack_name}"),
        format!("packs/{pack_name}/.emitted/{engine_subdir}/"),
        "admitted",
        format!("engine={engine_str}, files={}", emitted_files.len()),
    );
    storage.write_audit_event(&event)?;

    println!(
        "\nEmitted {} files to packs/{pack_name}/.emitted/{}/",
        emitted_files.len(),
        engine_subdir
    );
    for file in &emitted_files {
        println!("  - {}", file.path);
    }

    Ok(())
}
