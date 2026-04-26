//! Compilation pipeline — transforms IR into a complete Pack.

use crate::compiler::manifest::generate_manifest;
use crate::compiler::templates::*;
use crate::domain::*;
use crate::ir::AgentSystemIR;
use crate::validators;
use anyhow::Result;

/// Compile the IR into a Pack with all generated files.
pub fn compile_pack(ir: &AgentSystemIR) -> Result<Pack> {
    // 1. Run validators
    let validation_report = validators::run_all(ir);

    // 2. Compute input hash (deterministic from serialized IR)
    let input_hash = compute_input_hash(ir)?;

    // 3. Generate all content deterministically
    let mut generated_files: Vec<GeneratedFile> = Vec::new();

    // --- specs/ ---
    generated_files.push(GeneratedFile {
        path: "specs/system.yaml".into(),
        content_hash: hash_str(&serde_yaml::to_string(&ir.system)?),
        description: "System specification".into(),
    });

    for agent in &ir.agents {
        generated_files.push(GeneratedFile {
            path: format!("specs/agents/{}.yaml", slug(&agent.name)),
            content_hash: hash_str(&serde_yaml::to_string(agent)?),
            description: format!("Agent spec: {}", agent.name),
        });
    }

    for skill in &ir.skills {
        generated_files.push(GeneratedFile {
            path: format!("specs/skills/{}.yaml", slug(&skill.name)),
            content_hash: hash_str(&serde_yaml::to_string(skill)?),
            description: format!("Skill spec: {}", skill.name),
        });
    }

    for tp in &ir.tool_policies {
        generated_files.push(GeneratedFile {
            path: format!("specs/tools/{}.yaml", slug(&tp.tool_name)),
            content_hash: hash_str(&serde_yaml::to_string(tp)?),
            description: format!("Tool policy: {}", tp.tool_name),
        });
    }

    for vr in &ir.verification_rules {
        generated_files.push(GeneratedFile {
            path: format!("specs/verification/{}.yaml", slug(&vr.name)),
            content_hash: hash_str(&serde_yaml::to_string(vr)?),
            description: format!("Verification rule: {}", vr.name),
        });
    }

    for gr in &ir.governance_rules {
        generated_files.push(GeneratedFile {
            path: format!("specs/governance/{}.yaml", slug(&gr.name)),
            content_hash: hash_str(&serde_yaml::to_string(gr)?),
            description: format!("Governance rule: {}", gr.name),
        });
    }

    for ctx in &ir.context_sources {
        generated_files.push(GeneratedFile {
            path: format!("specs/context/{}.yaml", slug(&ctx.name)),
            content_hash: hash_str(&serde_yaml::to_string(ctx)?),
            description: format!("Context source: {}", ctx.name),
        });
    }

    // --- Top-level markdown ---
    let readme = render_readme(ir);
    generated_files.push(GeneratedFile {
        path: "README.md".into(),
        content_hash: hash_str(&readme),
        description: "Pack README".into(),
    });

    let agents_md = render_agents_md(ir);
    generated_files.push(GeneratedFile {
        path: "AGENTS.md".into(),
        content_hash: hash_str(&agents_md),
        description: "Agent documentation".into(),
    });

    // Engine-specific prompts
    for engine in &ir.system.target_engines {
        let filename = match engine {
            EngineTarget::Codex => "CODEX.md",
            EngineTarget::Claude => "CLAUDE.md",
            EngineTarget::Kimi => "KIMI.md",
            EngineTarget::Cursor => "CURSOR.md",
            EngineTarget::Generic => continue,
        };
        let content = render_engine_md(ir, engine);
        generated_files.push(GeneratedFile {
            path: filename.into(),
            content_hash: hash_str(&content),
            description: format!("{:?} prompt file", engine),
        });
    }

    // --- policies/ ---
    let perms = render_permissions_yaml(ir);
    generated_files.push(GeneratedFile {
        path: "policies/permissions.yaml".into(),
        content_hash: hash_str(&perms),
        description: "Tool permissions policy".into(),
    });

    let safety = render_safety_yaml(ir);
    generated_files.push(GeneratedFile {
        path: "policies/safety.yaml".into(),
        content_hash: hash_str(&safety),
        description: "Safety policy".into(),
    });

    let audit = render_audit_yaml(ir);
    generated_files.push(GeneratedFile {
        path: "policies/audit.yaml".into(),
        content_hash: hash_str(&audit),
        description: "Audit policy".into(),
    });

    // --- agents/<name>.md ---
    for agent in &ir.agents {
        let md = render_agent_md(agent);
        generated_files.push(GeneratedFile {
            path: format!("agents/{}.md", slug(&agent.name)),
            content_hash: hash_str(&md),
            description: format!("Agent doc: {}", agent.name),
        });
    }

    // --- skills/<name>/ ---
    for skill in &ir.skills {
        let skill_md = render_skill_md(skill);
        let slug_name = slug(&skill.name);
        generated_files.push(GeneratedFile {
            path: format!("skills/{}/SKILL.md", slug_name),
            content_hash: hash_str(&skill_md),
            description: format!("Skill doc: {}", skill.name),
        });
        generated_files.push(GeneratedFile {
            path: format!("skills/{}/examples/.gitkeep", slug_name),
            content_hash: hash_str(""),
            description: "Skill examples placeholder".into(),
        });
        generated_files.push(GeneratedFile {
            path: format!("skills/{}/scripts/.gitkeep", slug_name),
            content_hash: hash_str(""),
            description: "Skill scripts placeholder".into(),
        });
    }

    // --- scripts/ ---
    let validate_script = render_validate_script(ir);
    generated_files.push(GeneratedFile {
        path: "scripts/validate-pack".into(),
        content_hash: hash_str(&validate_script),
        description: "Pack validation script".into(),
    });

    let print_ctx = render_print_context_script(ir);
    generated_files.push(GeneratedFile {
        path: "scripts/print-context".into(),
        content_hash: hash_str(&print_ctx),
        description: "Context printer".into(),
    });

    for engine in &ir.system.target_engines {
        let script_name = match engine {
            EngineTarget::Codex => "scripts/emit-codex",
            EngineTarget::Claude => "scripts/emit-claude",
            EngineTarget::Kimi => "scripts/emit-kimi",
            EngineTarget::Cursor => "scripts/emit-cursor",
            EngineTarget::Generic => continue,
        };
        let content = render_emit_script(ir, engine);
        generated_files.push(GeneratedFile {
            path: script_name.into(),
            content_hash: hash_str(&content),
            description: format!("Emit {:?} script", engine),
        });
    }

    // Sort deterministically by path
    generated_files.sort_by(|a, b| a.path.cmp(&b.path));

    // --- reports/ ---
    let integrity_status = match validation_report.overall_status {
        ValidationStatus::Admitted => IntegrityStatus::Pass,
        ValidationStatus::AdmittedWithWarnings => IntegrityStatus::Warn,
        ValidationStatus::Rejected => IntegrityStatus::Fail,
        ValidationStatus::Pending => IntegrityStatus::Pending,
    };

    let integrity_report = IntegrityReport {
        status: integrity_status,
        checks_passed: validation_report.summary.passed,
        checks_failed: validation_report.summary.failed,
        checks_warned: validation_report.summary.warnings,
        input_hash: input_hash.clone(),
        output_hash: compute_output_hash(&generated_files),
        findings: validation_report
            .findings
            .iter()
            .map(|f| Finding {
                path: f.path.clone(),
                problem: f.problem.clone(),
                severity: f.severity.clone(),
                remediation: f.remediation.clone(),
            })
            .collect(),
    };

    let integrity_json = render_integrity_json(&integrity_report);
    generated_files.push(GeneratedFile {
        path: "reports/integrity.json".into(),
        content_hash: hash_str(&integrity_json),
        description: "Integrity report (JSON)".into(),
    });

    let integrity_md = render_integrity_md(&integrity_report);
    generated_files.push(GeneratedFile {
        path: "reports/integrity.md".into(),
        content_hash: hash_str(&integrity_md),
        description: "Integrity report (Markdown)".into(),
    });

    // --- manifest.yaml ---
    let file_paths: Vec<String> = generated_files.iter().map(|f| f.path.clone()).collect();
    let manifest = generate_manifest(ir, &file_paths);
    generated_files.push(GeneratedFile {
        path: "manifest.yaml".into(),
        content_hash: hash_str(&serde_yaml::to_string(&manifest)?),
        description: "Pack manifest".into(),
    });

    let pack = Pack {
        id: EntityId::new(),
        system_id: ir.system.id.clone(),
        name: ir.system.name.clone(),
        version: "1.0.0".into(),
        target_engines: ir.system.target_engines.clone(),
        generated_files,
        manifest,
        integrity_report,
    };

    Ok(pack)
}

/// Compute a hash of the IR input for integrity tracking.
fn compute_input_hash(ir: &AgentSystemIR) -> Result<String> {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(ir.system.name.as_bytes());
    hasher.update(ir.system.purpose.as_bytes());
    hasher.update(ir.system.domain.as_bytes());
    for a in &ir.agents {
        hasher.update(a.name.as_bytes());
    }
    for s in &ir.skills {
        hasher.update(s.name.as_bytes());
    }
    for t in &ir.tool_policies {
        hasher.update(t.tool_name.as_bytes());
    }
    Ok(hex::encode(hasher.finalize()))
}

/// Compute a hash of all output files for integrity tracking.
fn compute_output_hash(files: &[GeneratedFile]) -> String {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    for f in files {
        hasher.update(f.path.as_bytes());
        hasher.update(f.content_hash.as_bytes());
    }
    hex::encode(hasher.finalize())
}

/// Hash a string for content addressing.
fn hash_str(s: &str) -> String {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(s.as_bytes());
    hex::encode(hasher.finalize())
}

/// Slugify a name for filesystem-safe paths.
fn slug(s: &str) -> String {
    s.to_lowercase()
        .replace(' ', "-")
        .replace(|c: char| !c.is_alphanumeric() && c != '-', "")
}
