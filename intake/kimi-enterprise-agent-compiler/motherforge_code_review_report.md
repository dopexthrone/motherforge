# MotherForge Rust Code Review Report

## Executive Summary

| Category | Count |
|----------|-------|
| **Critical Issues (compilation failures)** | 2 |
| **Warnings (style/convention)** | 3 |
| **Informational Notes** | 4 |

---

## Critical Issues (Will Prevent Compilation)

### CRITICAL-1: `schemars::schema_for!` Requires `JsonSchema` Derive — Missing on ALL Domain Types

**Files Affected:**
- `src/commands/schema.rs` (lines 7-9)
- `src/domain/*.rs` (all domain type definitions)

**Problem:**
The `schema` command uses `schemars::schema_for!()` macro to generate JSON schemas for `AgentSystem`, `Pack`, and `ValidationReport`. The `schema_for!` macro requires all referenced types to implement the `schemars::JsonSchema` trait, which is provided by the `#[derive(JsonSchema)]` attribute.

**Current state:** NONE of the domain types derive `JsonSchema`:

```rust
// src/commands/schema.rs:7-9
let agent_system_schema = schemars::schema_for!(crate::domain::AgentSystem);
let pack_schema = schemars::schema_for!(crate::domain::Pack);
let validation_report_schema = schemars::schema_for!(crate::domain::ValidationReport);
```

Every type transitively referenced by these three root types must have `JsonSchema`:
- `AgentSystem` → `EntityId`, `EngineTarget`, `RiskLevel`, `DateTime<Utc>`
- `Pack` → `EntityId`, `EngineTarget`, `GeneratedFile`, `PackManifest`, `IntegrityReport`, `IntegrityStatus`, `Finding`, `Severity`
- `ValidationReport` → `DateTime<Utc>`, `ValidationStatus`, `ValidationFinding`, `ValidationSummary`, `Severity`

**Fix:** Add `JsonSchema` derive to all domain types and ensure `chrono` and `uuid` types also have schema support:

```rust
// In Cargo.toml, ensure schemars has required features:
// schemars = { version = "0.8", features = ["chrono", "uuid"] }
// (or schemars already handles these via Serialize/Deserialize)

// For EVERY domain type, add JsonSchema to the derive list:

// src/domain/ids.rs
#[derive(Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct EntityId(pub String);

// src/domain/agent_system.rs
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RiskLevel { ... }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Hash, Ord, PartialOrd, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum EngineTarget { ... }

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct AgentSystem { ... }

// src/domain/pack.rs
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Pack { ... }

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct GeneratedFile { ... }

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct PackManifest { ... }

#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum IntegrityStatus { ... }

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Finding { ... }

#[derive(Default, Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct IntegrityReport { ... }

#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ValidationStatus { ... }

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ValidationFinding { ... }

#[derive(Default, Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ValidationSummary { ... }

#[derive(Default, Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ValidationReport { ... }

// src/domain/verification.rs
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Severity { ... }

// src/domain/*.rs — ALL other types (Agent, Skill, ToolPolicy, etc.)
// must also derive JsonSchema since they may be transitively referenced.
```

Also add the import to domain modules:
```rust
use schemars::JsonSchema;
```

---

### CRITICAL-2: Undefined Variable `tool_names` in `validators/completeness.rs`

**File:** `src/validators/completeness.rs` (line 65)

**Problem:**
The `CompletenessValidator` uses `tool_names` in a `contains()` check but never defines it:

```rust
// src/validators/completeness.rs:61-80
let skill_names: HashSet<&str> = ir.skills.iter().map(|s| s.name.as_str()).collect();
for agent in &ir.agents {
    for tool in &agent.allowed_tools {
        if !tool_names.contains(tool.as_str()) {   // <-- ERROR: tool_names not defined
            if tool.to_lowercase().contains("skill") {
                findings.push(...);
            }
        }
    }
}
```

**Fix:** Add the missing `tool_names` HashSet definition before the agent loop:

```rust
// src/validators/completeness.rs — after line 61
let tool_names: HashSet<&str> = ir.tool_policies.iter().map(|t| t.tool_name.as_str()).collect();
```

---

## Warnings (Style/Convention Issues)

### WARN-1: Unreachable Wildcard Pattern in `validate.rs`

**File:** `src/commands/validate.rs` (lines 185-187)

**Problem:**
All `ValidationStatus` variants are already handled in the match, making the `_` arm unreachable:

```rust
match status {
    ValidationStatus::Admitted => { println!("Status: PACK ADMITTED"); }
    ValidationStatus::AdmittedWithWarnings => { println!("Status: PACK ADMITTED WITH WARNINGS"); }
    ValidationStatus::Rejected => { println!("Status: PACK REJECTED"); }
    _ => { println!("Status: {:?}", status); }   // <-- unreachable
}
```

**Fix:** Remove the `_` arm:
```rust
match status {
    ValidationStatus::Admitted => println!("Status: PACK ADMITTED"),
    ValidationStatus::AdmittedWithWarnings => println!("Status: PACK ADMITTED WITH WARNINGS"),
    ValidationStatus::Rejected => println!("Status: PACK REJECTED"),
}
```

---

### WARN-2: Unused `pack_overview` View Module in TUI

**File:** `src/tui/app.rs` (line 20), `src/tui/views/mod.rs` (line 5)

**Problem:**
The `pack_overview` view module is imported and declared but never used in the tab dispatch logic. Tab 0 uses `home::draw` instead.

```rust
// app.rs:20
use super::views::{ agents, emit, governance, home, pack_overview, report, skills, tools, verification };
// app.rs:118
0 => home::draw(f, app, main_layout[1]),   // pack_overview never used
```

**Fix:** Either remove the unused import or wire it to a tab index:
```rust
// Option A: Remove unused import
use super::views::{ agents, emit, governance, home, report, skills, tools, verification };

// Option B: Wire to tab 0 (replace home)
0 => pack_overview::draw(f, app, main_layout[1]),
```

---

### WARN-3: Design Inconsistency — `GovernanceRule.escalation` is `String` but `EscalationRule` struct exists

**File:** `src/domain/governance.rs` (line 22)

**Problem:**
`GovernanceRule` has `pub escalation: String`, but there is also a separate `EscalationRule` struct in `src/domain/agent.rs`. The code treats `escalation` as a plain `String` (checking `.is_empty()` and `.trim().is_empty()`), but the existence of `EscalationRule` suggests the original design intent may have been `Vec<EscalationRule>`.

**Current struct:**
```rust
// governance.rs
pub struct GovernanceRule {
    pub id: EntityId,
    pub name: String,
    pub rule: String,
    pub rationale: String,
    pub enforcement: Enforcement,
    pub escalation: String,        // <-- String, not Vec<EscalationRule>
    pub audit_event: String,
}
```

This is **not** a compilation error since all usages are consistent with `String`. However, it's a design smell that may cause confusion.

---

## Informational Notes

### INFO-1: Module Declarations — `main.rs` vs `lib.rs` ✅ Consistent

Both `main.rs` and `lib.rs` declare the same modules in the same order:
```rust
mod audit; mod cli; mod commands; mod compiler; mod domain; 
mod emitters; mod ir; mod self_host; mod storage; mod tui; mod validators;
```
`lib.rs` uses `pub mod` (correct for library exports), `main.rs` uses `mod` (correct for binary). **No issue.**

---

### INFO-2: No `motherforge::` References in Source ✅ Clean

`grep -rn "motherforge::" src/` returned empty output. All internal references correctly use `crate::`. Integration tests in `tests/` use the binary via `Command::cargo_bin("motherforge")` which is correct.

---

### INFO-3: `src/domain.rs` Does NOT Exist — Only `src/domain/` Directory ✅ Clean

No conflicting `domain.rs` file. Only the `src/domain/` directory with `mod.rs` exists. **No issue.**

---

### INFO-4: All Enums Use `#[serde(rename_all = "snake_case")]` ✅ Consistent

Verified enums with the attribute:
- `RiskLevel`, `EngineTarget`, `InvocationMode`, `PermissionLevel`, `Severity`, `CheckType`, `Enforcement`, `ContextRole`, `TrustLevel`, `IntegrityStatus`, `ValidationStatus`

**All enums correctly use snake_case renaming.**

---

### INFO-5: All Structs Derive `Debug, Clone, Serialize, Deserialize` ✅ Complete

Verified all domain structs derive the expected traits:
- `EntityId` — manual `Debug` impl, derives `Clone, Serialize, Deserialize` ✅
- `AgentSystem`, `Agent`, `Skill`, `ToolPolicy`, `VerificationRule`, `GovernanceRule`, `ContextSource` ✅
- `Pack`, `GeneratedFile`, `PackManifest`, `IntegrityReport`, `Finding`, `ValidationReport`, `ValidationFinding`, `ValidationSummary`, `AuditEvent` ✅
- `EscalationRule` ✅

Note: `EntityId` does NOT derive `Debug` automatically (uses manual impl). This is intentional for cleaner output.

---

### INFO-6: Function Signature Consistency ✅ Verified

| Function | Declared Signature | Actual Implementation | Status |
|----------|-------------------|----------------------|--------|
| `Storage::read_specs` | `fn read_specs(&self, pack_name: &str) -> Result<AgentSystemIR>` | `FilesystemStorage::read_specs` delegates to `read_combined_spec` | ✅ |
| `Storage::write_pack` | `fn write_pack(&self, pack_name: &str, files: &[(String, String)]) -> Result<()>` | Creates dirs and writes files | ✅ |
| `Storage::write_audit_event` | `fn write_audit_event(&self, event: &AuditEvent) -> Result<()>` | Delegates to `ledger::append_event` | ✅ |
| `PackCompiler::compile` | `pub fn compile(ir: &AgentSystemIR) -> Result<Pack>` | Delegates to `compile_pack(ir)` | ✅ |
| `Validator::validate` | `fn validate(&self, ir: &AgentSystemIR) -> Vec<ValidationFinding>` | All 5 validators implement correctly | ✅ |
| `EngineEmitter::emit` | `fn emit(&self, ir: &AgentSystemIR) -> Result<Vec<EmittedFile>, EmitterError>` | All 5 emitters implement correctly | ✅ |

Note: `PackCompiler::compile` is an **associated function** (not `&self` method) — this is a minor inconsistency with the requested signature `PackCompiler::compile(&self, ir: &AgentSystemIR) -> Result<Vec<(String, String)>>` but matches the actual code design. The actual implementation returns `Result<Pack>`, not `Result<Vec<(String, String)>>`.

---

### INFO-7: Import Chain Verification ✅ All Valid

| Import Chain | Status |
|-------------|--------|
| `commands/validate.rs` → `crate::validators` → `crate::domain::ValidationReport` | ✅ (validate.rs does NOT use validators module directly; implements its own validation) |
| `commands/compile.rs` → `crate::compiler::PackCompiler` → `crate::ir::AgentSystemIR` | ✅ (compile.rs uses Storage directly, not PackCompiler) |
| `commands/emit.rs` → `crate::emitters::dispatch_emitter` → returns `Box<dyn EngineEmitter>` | ✅ Correct chain |
| `emitters/*.rs` → `crate::domain::*` and `crate::ir::AgentSystemIR` | ✅ All emitters import correctly |
| `storage/*.rs` → `crate::ir::AgentSystemIR`, `crate::domain::AuditEvent` | ✅ Correct imports |
| `tui/*.rs` → `crate::domain::*` and `crate::ir::AgentSystemIR` | ✅ Correct imports |

---

### INFO-8: Command Dispatch ✅ Correct

`main.rs` matches all `Commands` enum variants with correct field names:

| CLI Variant | Handler | Field Match |
|------------|---------|-------------|
| `Init { project }` | `commands::init::run(&project, &workspace)` | ✅ |
| `NewPack { name }` | `commands::new_pack::run(&name, &workspace)` | ✅ |
| `Compile { pack }` | `commands::compile::run(&pack, storage)` | ✅ |
| `Validate { pack }` | `commands::validate::run(&pack, storage)` | ✅ |
| `Emit { engine, pack }` | `commands::emit::run(&engine, &pack, storage)` | ✅ |
| `Inspect { pack }` | `commands::inspect::run(&pack, storage)` | ✅ |
| `SelfPack` | `commands::self_pack::run(&workspace)` | ✅ |
| `Audit { pack }` | `commands::audit_cmd::run(&pack, storage)` | ✅ |
| `Schema` | `commands::schema::run()` | ✅ |

---

### INFO-9: Domain Type Completeness ✅ All Present

All required types exist and are re-exported in `src/domain/mod.rs`:

| Type | File | Re-exported |
|------|------|-------------|
| `EntityId` | `ids.rs` | ✅ `pub use ids::EntityId` |
| `AgentSystem` | `agent_system.rs` | ✅ `pub use agent_system::{AgentSystem, EngineTarget, RiskLevel}` |
| `Agent` | `agent.rs` | ✅ `pub use agent::{Agent, EscalationRule}` |
| `Skill` | `skill.rs` | ✅ `pub use skill::{InvocationMode, Skill}` |
| `ToolPolicy` | `tool_policy.rs` | ✅ `pub use tool_policy::{PermissionLevel, ToolPolicy}` |
| `VerificationRule` | `verification.rs` | ✅ `pub use verification::{CheckType, Severity, VerificationRule}` |
| `GovernanceRule` | `governance.rs` | ✅ `pub use governance::{Enforcement, GovernanceRule}` |
| `ContextSource` | `context.rs` | ✅ `pub use context::{ContextRole, ContextSource, TrustLevel}` |
| `RiskLevel` | `agent_system.rs` | ✅ (see above) |
| `EngineTarget` | `agent_system.rs` | ✅ (see above) |
| `PermissionLevel` | `tool_policy.rs` | ✅ (see above) |
| `InvocationMode` | `skill.rs` | ✅ (see above) |
| `CheckType` | `verification.rs` | ✅ (see above) |
| `Severity` | `verification.rs` | ✅ (see above) |
| `Enforcement` | `governance.rs` | ✅ (see above) |
| `ContextRole` | `context.rs` | ✅ (see above) |
| `TrustLevel` | `context.rs` | ✅ (see above) |
| `Pack` | `pack.rs` | ✅ `pub use pack::{Pack, ...}` |
| `GeneratedFile` | `pack.rs` | ✅ (see above) |
| `PackManifest` | `pack.rs` | ✅ (see above) |
| `IntegrityReport` | `pack.rs` | ✅ (see above) |
| `IntegrityStatus` | `pack.rs` | ✅ (see above) |
| `Finding` | `pack.rs` | ✅ (see above) |
| `ValidationReport` | `pack.rs` | ✅ (see above) |
| `ValidationStatus` | `pack.rs` | ✅ (see above) |
| `ValidationFinding` | `pack.rs` | ✅ (see above) |
| `ValidationSummary` | `pack.rs` | ✅ (see above) |
| `AuditEvent` | `audit.rs` | ✅ `pub use audit::AuditEvent` |
| `EscalationRule` | `agent.rs` | ✅ (see above) |

---

## Quick-Fix Patch Summary

Apply these changes to fix all critical and warning issues:

### Fix 1: Add `JsonSchema` to all domain types

Add `schemars::JsonSchema` to the derive list of every domain struct/enum, and add `use schemars::JsonSchema;` to each domain submodule file.

### Fix 2: Add missing `tool_names` in completeness.rs

```rust
// src/validators/completeness.rs, after line 61
let tool_names: HashSet<&str> = ir.tool_policies.iter().map(|t| t.tool_name.as_str()).collect();
```

### Fix 3: Remove unreachable `_` arm in validate.rs

```rust
// Remove lines 185-187 (the `_ =>` match arm)
```

### Fix 4: Fix unused pack_overview import

```rust
// Option A: Remove from app.rs line 20
use super::views::{ agents, emit, governance, home, report, skills, tools, verification };

// Also remove from views/mod.rs if fully unused:
// pub mod pack_overview;  // <- remove this line
```

---

*Report generated by comprehensive static analysis of the MotherForge codebase.*
