# Claude Code Instructions for MotherForge

This document provides Claude Code with context and instructions for working on the MotherForge project.

## Architecture Overview

MotherForge is a Rust CLI application that compiles declarative YAML agent system specifications into engine-ready packs. The codebase is organized as:

```
src/
├── main.rs              # CLI entry point with clap
├── lib.rs               # Library exports
├── cli.rs               # CLI argument definitions
├── domain/              # Core types (Agent, Skill, ToolPolicy, etc.)
├── ir/                  # Intermediate representation (parser, normalizer, resolver)
├── compiler/            # Pack compiler engine
├── validators/          # Validation engines
├── emitters/            # Engine-specific emitters (codex, claude, kimi, cursor, generic)
├── storage/             # Filesystem I/O and project management
├── tui/                 # Terminal UI (ratatui)
├── self_host/           # Self-pack generation
└── audit/               # Audit trail and ledger
```

## Build and Test Commands

```bash
# Run all tests
cargo test

# Run with output
cargo test -- --nocapture

# Check formatting
cargo fmt --check

# Run clippy (zero warnings policy)
cargo clippy --all-targets -- -D warnings

# Build release
cargo build --release

# Run the CLI
cargo run -- init test-project
cargo run -- new-pack my-pack
cargo run -- compile my-pack
cargo run -- validate my-pack
cargo run -- emit claude my-pack
cargo run -- self-pack
```

## Generated Artifact Policy

When Claude Code works on MotherForge, the following artifacts are generated:

1. **Source files** in `src/` — Rust source code
2. **Test files** in `tests/` — Integration tests using assert_cmd
3. **Documentation** in `docs/` and root markdown files
4. **Example packs** in `examples/` — YAML spec files

All generated code must:
- Compile with zero warnings under `cargo clippy --all-targets -- -D warnings`
- Pass `cargo test`
- Follow the existing module structure
- Use `anyhow::Result` for error handling
- Use the domain types from `motherforge::domain::*`

## Verification Rules

Before considering any task complete:

1. **Tests pass**: `cargo test` returns 0
2. **Clippy clean**: `cargo clippy --all-targets -- -D warnings` returns 0
3. **Format check**: `cargo fmt --check` returns 0
4. **No dead code**: All functions, structs, and modules are used
5. **Documentation**: Public items have doc comments

## Permission Expectations

### Allowed Actions (No Approval Required)
- Read any source file
- Run tests
- Write to `tests/` files
- Write to `docs/` and markdown files
- Write to `examples/` YAML files
- Write to `src/` when tests pass

### Actions Requiring Approval
- Modify `Cargo.toml`
- Delete files
- Modify `.github/` or CI configuration
- Change public API signatures
- Update dependencies

### Prohibited Actions
- Execute shell commands that modify the filesystem outside the project
- Network requests
- Commit or push to git
- Delete `src/` files without replacement

## Stop Conditions

Claude Code must STOP and ask for human input when:

1. A test fails and the cause is unclear after 3 attempts
2. A design decision affects the public API
3. A security-related change is proposed
4. A dependency needs to be added or updated
5. The task scope expands beyond the original request

## Code Style

- Use `snake_case` for functions and variables
- Use `PascalCase` for types and traits
- Use `SCREAMING_SNAKE_CASE` for constants
- Prefer `?` for error propagation
- Use `tracing` for logging (future)
- Keep functions under 50 lines
- Keep modules focused on a single responsibility

## Domain Type Conventions

```rust
use motherforge::domain::*;

// EntityId wraps UUID and is cloneable
let id = EntityId::new();

// RiskLevel is an enum with variants: Low, Medium, High, Critical
// EngineTarget: Codex, Claude, Kimi, Cursor, Generic
// PermissionLevel: Deny, Read, Write, Shell, Network, etc.
// Enforcement: Advisory, Warn, Block, Escalate
// Severity: Info, Warning, Error, Critical
```

## Testing Conventions

- Use `assert_cmd::Command` for CLI tests
- Use `tempfile::TempDir` for isolated filesystem tests
- Use `insta` for snapshot tests where output is complex
- Each test creates its own workspace with `init` + `new-pack`
- Tests should be independent and not rely on state from other tests
