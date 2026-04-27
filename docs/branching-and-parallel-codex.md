# Branching And Parallel Codex Safety

Status: active operating procedure.

Purpose: let multiple Codex chats work on MotherForge without corrupting one
checkout, overwriting each other, or mistaking unverified work for admitted
work.

## Core Rule

Do not run multiple implementation chats in the same checkout.

Use one worktree per Codex chat and one task branch per worktree:

```text
main or baseline branch
-> codex/<task-a> in ../motherforge-worktrees/<task-a>
-> codex/<task-b> in ../motherforge-worktrees/<task-b>
-> integration only after verification
```

## Branch Lifecycle

1. Start from a clean baseline.
2. Create a task worktree with `scripts/start-task.sh <task-name>`.
3. Keep the task narrow.
4. Build a testbench before broad implementation.
5. Run `./scripts/final-verify.sh`.
6. Write a task report.
7. Run `scripts/admit-task.sh`.
8. Commit only after admission passes.

## Task Manifest

Every implementation branch should keep a local task manifest at:

```text
.codex/tasks/<branch-slug>.md
```

This path is Codex operator state, not MotherForge product state. It is ignored
by git. Durable branch policy belongs in this document, task reports, tests, or
admission records.

The manifest records:

- branch
- worktree path
- task goal
- owned files
- forbidden files
- testbench
- verification command
- admission report path

## Ownership Rule

A Codex chat owns the files named in its task manifest.

If a task needs to edit files another active branch also owns, stop and
coordinate before editing. Do not silently race.

## Testbench Rule

For consequential implementation, define executable pressure before editing:

```text
intent -> law -> failure classes -> positive fixtures -> negative fixtures -> replay -> proof gate
```

The minimum testbench names:

- one passing path
- one failure class
- how success is externally checked
- proof output shape

## Admission Rule

A branch is not admitted because an agent says it is done.

A branch is admitted only when:

- `./scripts/final-verify.sh` passes
- task report exists
- changed files are understood
- no forbidden live surfaces were touched
- known gaps are named

## Forbidden Crossings

No branch may touch these without explicit Alex approval:

- secrets
- production
- deployment
- DNS
- billing
- payment
- client messages
- public publishing
- destructive git commands

## Integration Rule

The integration branch accepts only admitted branches.

If two admitted branches conflict, prefer the one with stronger tests and clearer
source-truth preservation. Re-run final verification after resolving conflicts.

## Recovery Rule

If a checkout becomes confusing:

1. Stop editing.
2. Run `git status --short --branch`.
3. Identify branch and worktree path.
4. Preserve uncommitted work with a commit or patch.
5. Resume in a clean worktree.

Do not use destructive reset or checkout commands unless Alex explicitly
approves.
