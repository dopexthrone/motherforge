# Headless Agent Interface

## Purpose

Ada must be usable by AI agents without a visual UI.

The headless interface is the contract that lets Codex, Claude Code, Kimi, OpenClaw, CI jobs, and future Motherlabs agents compile, validate, emit, audit, and continue work safely.

## Interface Rule

Every command that matters must have:

- stable input path
- stable output path
- machine-readable report
- human-readable summary
- audit event
- admission state
- next action

## Required Command Contracts

### `ada compile <pack>`

Input:

- `specs/<pack>/`

Output:

- `packs/<pack>/compilation-report.yaml`
- generated artifacts
- audit event

### `ada validate <pack>`

Input:

- `specs/<pack>/`
- generated artifacts if present

Output:

- `packs/<pack>/validation-report.yaml`
- one of `PACK_ADMITTED`, `PACK_REJECTED`, `PACK_ADMITTED_WITH_WARNINGS`
- audit event

### `ada emit <engine> <pack>`

Input:

- admitted or warning-admitted pack

Output:

- `packs/<pack>/.emitted/<engine>/`
- engine compatibility report
- audit event

### `ada next-action <pack>`

Input:

- validation report
- audit log
- failure ledger
- roadmap

Output:

- one machine-readable next action
- approval requirement
- expected evidence
- stop condition

Implemented in the current kernel as:

```bash
motherforge next-action <pack>
```

It writes:

- `packs/<pack>/next-action-report.yaml`

## Report Shape

Every agent-readable report should include:

- `schema_version`
- `pack_name`
- `state`
- `inputs`
- `outputs`
- `findings`
- `approval_required`
- `next_action`
- `evidence`
- `created_at`

Reports may include timestamps, but deterministic comparisons must either freeze timestamps or ignore explicitly volatile fields.

## Agent UX

An agent should never need to guess:

- what changed
- whether validation passed
- what is allowed
- what is forbidden
- what evidence exists
- what to do next
- when to stop and ask Alex

If an agent must infer those from prose, the interface is not ready.
