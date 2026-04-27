# Codex Operating Boundary

Status: active boundary.

Purpose: keep MotherForge software separate from Codex session setup.

## Rule

MotherForge may emit Codex-compatible runtime packs.

MotherForge must not become a Codex configuration repository.

## Product State

Product state belongs in:

- `src/`
- `tests/`
- `docs/`
- `memory/`
- `skills/`
- `Cargo.toml`
- repository scripts

These files define the compiler, its laws, its validators, its emitters, and its
audit surface.

## Codex Operator State

Codex operator state belongs in ignored local paths:

- `.codex/`
- `local/codex/`

Examples:

- Codex session configuration
- branch task manifests
- temporary coordination notes
- local agent thread metadata

Codex operator state may guide a work session, but it is not MotherForge product
truth and must not be emitted as product law.

## Allowed Crossing

The allowed product crossing is the Codex emitter:

```text
canonical IR -> src/emitters/codex.rs -> packs/<pack>/.emitted/codex/
```

That emitted output is runtime pack output. It is not repo-root Codex setup.

## Forbidden Crossing

Repo-root Codex configuration must not define:

- core semantics
- validators
- product laws
- pack format
- authority policy
- admission state
- roadmap state

If a Codex setup rule becomes durable product truth, promote it into tracked
docs, memory, skills, tests, or validators.

## Clean Boundary Test

Ask two questions:

1. Would MotherForge still compile packs without this file?
2. Is this file needed by Codex to operate this checkout?

If both are true, the file is operator state and belongs under ignored local
Codex paths.
