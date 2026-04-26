---
name: compile-agent-system
description: Use when implementing or modifying MotherForge compiler behavior that turns agent-system specs into generated runtime pack artifacts.
---

# Compile Agent System Skill

Use this skill when the task touches:
- IR parsing
- normalization
- pack compilation
- generated Markdown/YAML artifacts
- manifest generation
- deterministic output

## Rules

1. Do not mutate source specs during compile.
2. Keep compiler logic separate from TUI.
3. Keep engine-specific output inside emitters.
4. Preserve context roles: law, instruction, evidence, taste, hypothesis, residue.
5. Generated artifacts must include a generated notice.
6. Output order must be deterministic.

## Required checks

Run:

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## Final evidence

Report:
- input files affected
- generated files affected
- determinism risks
- tests added
