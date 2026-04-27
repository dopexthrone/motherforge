# Task Report

Branch: codex/github-agent-calibration
Worktree: /Users/motherlabs/Desktop/motherforge
Status: PASS

## Goal

Add the GitHub governance layer that lets humans and AI agents collaborate without bypassing MotherForge admission.

## Owned Files

- .github/
- CONTRIBUTING.md
- Cargo.toml
- docs/github-agent-calibration.md
- src/validators/security.rs
- reports/tasks/github-agent-calibration.md

## Changed Files

- .github/workflows/ci.yml: adds the remote verification workflow for formatting, clippy, tests, and final verification.
- .github/PULL_REQUEST_TEMPLATE.md: requires PR-level admission evidence and forbidden-surface checks.
- .github/ISSUE_TEMPLATE/config.yml: disables blank issues so work enters through structured intake.
- .github/ISSUE_TEMPLATE/agent-task.yml: adds structured intake for governed compiler and agent-system tasks.
- .github/ISSUE_TEMPLATE/validator-failure.yml: adds structured intake for failure classes that should become validators or ledger entries.
- .github/CODEOWNERS: assigns current repository ownership to `@alexrozex`.
- CONTRIBUTING.md: documents branch, worktree, admission, dependency, and PR rules.
- Cargo.toml: aligns repository metadata to the canonical GitHub remote.
- docs/github-agent-calibration.md: explains how GitHub supports, but does not replace, MotherForge admission.
- src/validators/security.rs: collapses a local-only marker match guard so the remote Rust toolchain's clippy gate admits the validator code.
- reports/tasks/github-agent-calibration.md: records admission evidence for this branch.

## Testbench

- Positive path: GitHub workflow and issue forms parse as YAML, local verification passes, and admission checks find the task manifest and report.
- Failure class: GitHub becoming a bypass around local admission, missing forbidden-surface checks, or missing validation evidence in PR/task intake.
- Proof output: `./scripts/final-verify.sh` ends with `FINAL_VERIFY_PASS`.

## Commands Run

- ruby -e 'require "yaml"; %w[.github/workflows/ci.yml .github/ISSUE_TEMPLATE/config.yml .github/ISSUE_TEMPLATE/agent-task.yml .github/ISSUE_TEMPLATE/validator-failure.yml].each { |f| YAML.load_file(f); puts "YAML_OK #{f}" }'
- ./scripts/final-verify.sh
- ./scripts/admit-task.sh

## Validation Result

PASS. The branch is expected to admit only after YAML parsing, repository verification, and task admission complete.

## Forbidden Surface Check

- secrets: no
- production: no
- deployment: no
- DNS: no
- billing/payment: no
- client/public messages: no

## Known Gaps

- GitHub branch protection cannot be fully enforced until a default branch exists and the remote CI check is visible to GitHub.
- This setup does not add deployment, cloud runtime behavior, marketplace behavior, or external LLM behavior.

## Carrying Forward

Push this branch, observe the GitHub Actions run, then configure default-branch protection around the `motherforge-verification` check.
