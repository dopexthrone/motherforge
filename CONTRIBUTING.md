# Contributing To MotherForge

MotherForge is a local-first agent-system compiler. Contributions are admitted by proof, not by confidence.

## Operating Law

Read these before implementation:

- `AGENTS.md`
- `memory/axioms.md`
- `memory/architecture.md`
- `memory/context.md`
- `docs/system-cookbook.md`

The active compiler grammar is:

```text
law -> spec -> IR -> compiler -> validator -> emitter -> audit
```

## Branch And Worktree Protocol

Use one narrow task branch:

```text
codex/<short-task-name>
```

Do not implement directly on `main`. If another Codex chat or agent is already active in the checkout, create a separate worktree with:

```bash
scripts/start-task.sh <short-task-name>
```

Each branch owns one slice. Broad changes need a testbench or plan before editing.

## Admission Protocol

Before a branch is ready, create:

- `.codex/tasks/<task>.md`
- `reports/tasks/<task>.md`

Use `docs/task-report-template.md` for the report shape.

Then run:

```bash
./scripts/final-verify.sh
./scripts/admit-task.sh
```

Do not claim success unless the relevant command passes.

## Forbidden Surfaces

No contribution may access or mutate these without explicit approval:

- secrets
- production systems
- deployment
- DNS
- billing or payment
- email or outreach
- public publishing

## Dependency Rule

Do not add a production dependency unless the task report explains:

- why existing tools are insufficient
- what risk the dependency introduces
- whether it is runtime or development-only
- how it affects portability

## Pull Requests

Every PR must name:

- goal
- owned files
- source truth
- forbidden-surface check
- commands run
- validation result
- known gaps
- carrying forward

Generation is not success. Admission is success.
