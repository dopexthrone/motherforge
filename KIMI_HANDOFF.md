# Kimi Handoff to Codex

## Mission

Build MotherForge v0: local-first Rust TUI agent-system compiler.

## Current status

The governed build room has been created. Kimi's base package has been unpacked into `intake/kimi-enterprise-agent-compiler/` and is under admission review.

The package must stay quarantined until it passes format, clippy, and tests.

## Source of truth

- AGENTS.md
- memory/axioms.md
- memory/architecture.md
- memory/context.md
- docs/architecture.md
- specs/*.yaml
- tests/*
- scripts/final-verify.sh

## Codex task

First repair and admit the imported kernel. Then implement one vertical slice only:

```bash
cargo run -- init demo
cargo run -- new-pack software-factory
cargo run -- compile software-factory
cargo run -- validate software-factory
```

## Acceptance criteria

- cargo fmt passes
- cargo clippy passes
- cargo test passes
- generated pack contains manifest
- generated pack contains AGENTS.md
- generated pack contains CLAUDE.md
- validation report has pass/fail state
- audit event is written

## Forbidden

- no network
- no external LLM APIs
- no Electron
- no DB
- no cloud auth
- no fake integrations
- no placeholder validators
