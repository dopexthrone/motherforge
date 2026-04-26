---
name: branch-and-worktree-safety
description: Use when multiple Codex chats, branches, commits, task isolation, worktrees, or task admission are involved.
---

# Branch And Worktree Safety

## Purpose

Prevent parallel Codex chats from corrupting the same checkout.

## Law

One implementation chat gets one task branch and one worktree.

Do not run multiple implementation chats in the same checkout.

## Required Flow

```text
baseline -> start-task -> manifest -> testbench -> implementation -> final-verify -> task report -> admit-task -> commit
```

## Commands

Start isolated work:

```bash
scripts/start-task.sh <short-task-name> "<goal>"
```

Verify:

```bash
./scripts/final-verify.sh
```

Admit:

```bash
scripts/admit-task.sh
```

## Rules

- Branch names must use `codex/<short-task-name>`.
- Worktrees live under `../motherforge-worktrees/<short-task-name>`.
- Every branch needs `.codex/tasks/<short-task-name>.md`.
- Every admitted branch needs `reports/tasks/<short-task-name>.md`.
- Broad implementation needs a testbench before editing.
- Do not overlap owned files with another active branch without stopping to coordinate.

## Stop Conditions

Stop when:

- no baseline commit exists
- checkout is dirty before starting a task
- current branch is not `codex/<task>`
- task has no manifest
- final verification fails
- task report is missing
- secrets, production, deploy, DNS, billing, payment, public publishing, or client messaging are touched without approval

## Final Evidence

Report:

- branch
- worktree
- task manifest
- task report
- verification result
- commit hash if committed
