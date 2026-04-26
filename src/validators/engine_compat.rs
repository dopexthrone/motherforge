//! Engine compatibility validator.

use crate::domain::{EngineTarget, Severity, ValidationFinding};
use crate::ir::AgentSystemIR;
use crate::validators::Validator;
use std::collections::HashSet;

pub struct EngineCompatValidator;

impl Validator for EngineCompatValidator {
    fn name(&self) -> &'static str {
        "engine_compat"
    }

    fn validate(&self, ir: &AgentSystemIR) -> Vec<ValidationFinding> {
        let mut findings = Vec::new();

        let system_engines: HashSet<&EngineTarget> = ir.system.target_engines.iter().collect();

        // 1. System has no engines
        if system_engines.is_empty() {
            findings.push(ValidationFinding {
                path: "system.target_engines".into(),
                problem: "System has no target engines".into(),
                severity: Severity::Critical,
                remediation: "Add at least one target engine".into(),
            });
        }

        // 2. Skill has engine_compatibility that doesn't overlap with system targets
        for skill in &ir.skills {
            if !skill.engine_compatibility.is_empty() {
                let has_overlap = skill
                    .engine_compatibility
                    .iter()
                    .any(|e| system_engines.contains(e));
                if !has_overlap {
                    findings.push(ValidationFinding {
                        path: format!("skills.{}.engine_compatibility", skill.name),
                        problem: format!(
                            "Skill '{}' has engine_compatibility ({:?}) disjoint from system targets ({:?})",
                            skill.name, skill.engine_compatibility, ir.system.target_engines
                        ),
                        severity: Severity::Warning,
                        remediation: "Align skill engine compatibility with system targets".into(),
                    });
                }
            }
        }

        // 3. Skill with shell/CLI instructions may not be compatible with all engines
        for skill in &ir.skills {
            let instr_lower = skill.instructions.to_lowercase();
            if instr_lower.contains("shell")
                || instr_lower.contains("bash")
                || instr_lower.contains("#!/")
            {
                let all_generic =
                    system_engines.len() == 1 && system_engines.contains(&EngineTarget::Generic);
                if all_generic {
                    findings.push(ValidationFinding {
                        path: format!("skills.{}.instructions", skill.name),
                        problem: format!(
                            "Skill '{}' contains shell instructions but targets generic engine",
                            skill.name
                        ),
                        severity: Severity::Info,
                        remediation: "Consider targeting codex or cursor for shell-heavy skills"
                            .into(),
                    });
                }
            }
        }

        // 4. Tool policy engine compatibility check
        let high_risk_tools: Vec<_> = ir
            .tool_policies
            .iter()
            .filter(|t| t.permission_level.is_high_risk())
            .collect();
        if high_risk_tools.len() > 3 {
            findings.push(ValidationFinding {
                path: "tool_policies".into(),
                problem: format!(
                    "System defines {} high-risk tools — consider reducing attack surface",
                    high_risk_tools.len()
                ),
                severity: Severity::Info,
                remediation: "Consolidate or remove unnecessary high-risk tool permissions".into(),
            });
        }

        findings
    }
}
