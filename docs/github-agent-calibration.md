# GitHub Agent Calibration

Status: admitted GitHub governance setup.

## Purpose

GitHub is the remote collaboration and evidence surface for MotherForge.

It is not the source of truth by itself. The source of truth remains:

- `AGENTS.md`
- `memory/axioms.md`
- `memory/architecture.md`
- `memory/context.md`
- specs, schemas, validators, tests, reports, and audit evidence

GitHub must make the governed workflow harder to bypass.

## Repository Shape

Canonical remote:

```text
https://github.com/alexrozex/motherforge
```

Default task branch shape:

```text
codex/<short-task-name>
```

Agents and humans use the same admission rule:

```bash
./scripts/final-verify.sh
./scripts/admit-task.sh
```

## GitHub Surfaces

- `.github/workflows/ci.yml` runs the Rust and MotherForge verification gates.
- `.github/PULL_REQUEST_TEMPLATE.md` forces admission evidence into every PR.
- `.github/ISSUE_TEMPLATE/agent-task.yml` captures compiler tasks with law, boundaries, validation, and evidence.
- `.github/ISSUE_TEMPLATE/validator-failure.yml` captures recurring failure classes before they become validators or failure-ledger entries.
- `.github/CODEOWNERS` keeps ownership explicit while MotherForge is Alex-owned.
- `CONTRIBUTING.md` defines the branch, worktree, and admission protocol.

## Agent Rules

Agents may:

- inspect GitHub state
- create task branches
- open PRs with admission evidence
- run local verification
- propose branch protection and repository settings
- update reports and failure ledgers

Agents may not:

- bypass `scripts/admit-task.sh`
- merge unverified work
- deploy
- publish
- mutate DNS, billing, payment, email, outreach, production, or secrets
- treat GitHub templates as stronger than repo law

## Recommended Repository Settings

After the default branch exists, protect it with:

- pull requests required before merge
- required status check: `motherforge-verification`
- conversation resolution required
- linear history preferred
- force-push disabled
- branch deletion disabled

GitHub settings support the compiler workflow. They do not replace local admission.
