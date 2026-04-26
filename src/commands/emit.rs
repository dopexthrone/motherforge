use crate::audit::create_event;
use crate::domain::EmissionReport;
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

    let emitted_paths: Vec<String> = emitted_files.iter().map(|f| f.path.clone()).collect();
    let report = EmissionReport {
        schema_version: "motherforge.emission_report/v0".to_string(),
        pack_name: pack_name.to_string(),
        engine: engine_str.clone(),
        state: "EMITTED".to_string(),
        inputs: vec![format!("specs/{pack_name}/")],
        outputs: vec![
            format!("packs/{pack_name}/.emitted/{engine_subdir}/"),
            format!("packs/{pack_name}/emission-report-{engine_subdir}.yaml"),
        ],
        emitted_files: emitted_paths.clone(),
        preserved_governance_rules: ir.governance_rules.len(),
        preserved_verification_rules: ir.verification_rules.len(),
        preserved_tool_policies: ir.tool_policies.len(),
        preserved_authority_policies: ir.authority_policies.len(),
        preserved_context_sources: ir.context_sources.len(),
        approval_required: false,
        evidence: vec![
            format!("engine={engine_str}"),
            format!("files={}", emitted_paths.len()),
            format!("governance_rules={}", ir.governance_rules.len()),
            format!("verification_rules={}", ir.verification_rules.len()),
            format!("tool_policies={}", ir.tool_policies.len()),
            format!("authority_policies={}", ir.authority_policies.len()),
            format!("context_sources={}", ir.context_sources.len()),
        ],
        created_at: chrono::Utc::now(),
    };
    let report_yaml = serde_yaml::to_string(&report)?;

    let mut output_files = prefixed_files;
    output_files.push((format!("emission-report-{engine_subdir}.yaml"), report_yaml));
    storage.write_pack(pack_name, &output_files)?;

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
