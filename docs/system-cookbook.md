# Motherlabs System Cookbook

This cookbook is the browsing surface for agents.

Agents use it to choose an existing system pattern before inventing a new workflow.

## Local Private Layer

Some operating knowledge is intentionally local-only and must not be exposed through git, public docs, emitted packs, or website copy.

Local-only knowledge belongs under:

```text
local/
.codex/
```

These folders are ignored by git.

Agents may use local-only notes for alignment, but must only promote public-safe summaries into tracked docs.

## How To Use This Cookbook

1. Match the user request to a recipe.
2. Read the required law and memory.
3. Run the listed route.
4. Verify using the proof gate.
5. Promote the result into evidence, decisions, canon, cases, validators, outputs, or automation candidates.

## Recipe 001: Action Expansion

Purpose: Turn a request into system-leveraged work instead of a one-step action.

When to use: Every Motherlabs or MotherForge task.

Inputs:

- user intent
- AGENTS.md
- memory/axioms.md
- memory/architecture.md
- memory/context.md
- relevant docs, skills, tests, and prior decisions

Route:

```text
ground -> shape -> route -> execute -> verify -> promote
```

Proof gate:

- final report names what was grounded
- route was chosen
- verification ran or blocker was named
- promotion target or gap is explicit

Output: implemented change, research brief, decision record, proof asset, validator, or automation candidate.

Promotion rule: repeated patterns become skills or automation; repeated failures become validators or failure-ledger entries; durable choices become decision records.

## Recipe 002: Compiler Slice

Purpose: Add or repair one vertical compiler capability.

When to use: CLI, domain, IR, compiler, validator, emitter, audit, or self-pack work.

Route:

```text
law -> spec -> IR/domain change -> compiler/validator/emitter -> test -> audit note
```

Proof gate:

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Output: deterministic Rust change with tests.

Promotion rule: if the slice closes a repeated failure, update the failure ledger or add a validator fixture.

## Recipe 003: Validator From Failure

Purpose: Convert a failure class into an admission gate.

When to use: A bad pack, fake success, unsafe permission, missing rule, nondeterminism, or dropped context appears.

Route:

```text
failure -> law mapping -> failing fixture -> validator -> passing fixture -> admission report
```

Proof gate:

- failing fixture fails before the validator or is represented as a regression test
- passing fixture still passes
- full verification passes

Output: validator rule with evidence-backed test.

Promotion rule: update docs/failure-ledger.md if the class can recur.

## Recipe 004: Runtime Pack Emission

Purpose: Emit a pack for Codex, Claude Code, Kimi, Cursor, or MCP without leaking engine semantics into core IR.

When to use: Any runtime target change.

Route:

```text
IR -> target emitter -> manifest -> compatibility report -> validation
```

Proof gate:

- emitted files preserve AXIOMS, governance, permissions, context roles, verification, and audit requirements
- target-specific tests pass

Output: runtime pack and compatibility report.

Promotion rule: unsupported runtime features become explicit warnings, not silent drops.

## Recipe 005: Public Instant-Value Brief

Purpose: Turn messy public-user intent into a useful Markdown system brief.

When to use: Website demo, lead magnet, onboarding, or public proof surface.

Route:

```text
intent -> excavation -> system brief -> acceptance criteria -> next action
```

Proof gate:

- brief is useful without claiming implementation
- assumptions are marked
- next action is concrete

Output: Markdown brief the user would be glad to receive.

Promotion rule: strong examples become cases; repeated prompt shapes become templates.

## Recipe 006: Proof Asset Compiler

Purpose: Turn real work into compact public proof without hype.

When to use: Website copy, social proof, case study, or investor/operator update.

Route:

```text
evidence -> claim -> compact asset -> approval gate
```

Proof gate:

- every claim traces to evidence
- no fake authority
- no generic AI hype
- no publish/send/deploy without approval

Output: draft proof asset.

Promotion rule: approved assets become outputs; reusable framing becomes canon or cookbook recipe.

## Recipe 007: Research To Decision

Purpose: Use current sources to make one practical decision.

When to use: Tools, SDKs, providers, competitor behavior, or external platform choices.

Route:

```text
question -> source check -> compare -> decision -> action plan
```

Proof gate:

- sources are cited
- decision is explicit
- non-chosen options are rejected with reason

Output: decision note or implementation plan.

Promotion rule: stable decisions become decision records; recurring research becomes an automation.

## Recipe 008: Automation Candidate

Purpose: Convert repeated work into a governed recurring loop.

When to use: The same task appears more than once or should run on a cadence.

Route:

```text
task -> skill/method -> sandbox -> cadence -> triage report -> promotion
```

Proof gate:

- automation has a clear prompt
- authority is bounded
- output location is known
- approval gates are explicit

Output: automation specification.

Promotion rule: stable automations can be scheduled; unsafe automations stay as manual runbooks.

## Recipe 009: Internal Agent Team Pack

Purpose: Compile internal team capability without creating random agents.

When to use: Build, research, product, proof, marketing, revenue, governance, or operations lanes.

Route:

```text
lane -> spec -> pack -> validator -> emitter -> audit
```

Proof gate:

- each agent has identity, authority, tools, outputs, stop conditions, and evidence requirements
- pack validates before use

Output: admitted internal team pack.

Promotion rule: useful packs become reusable cases; general patterns become canon.

## Recipe 010: Decision Architecture Review

Purpose: Surface better decisions and architectures for internal agents.

When to use: Before broad implementation, after confusing work, or when multiple paths exist.

Route:

```text
goal -> options -> invariants -> tradeoffs -> recommendation -> decision record
```

Proof gate:

- recommendation preserves AXIOMS
- tradeoffs are named
- next implementation slice is small

Output: decision record or architecture note.

Promotion rule: accepted decision becomes docs/decision-*.md.

## Recipe 018: Agentic Testbench Compilation

Purpose: Turn intent into executable pressure before agent execution.

When to use: Before broad implementation, parallel agents, self-hosted loops, or high-throughput code generation.

Route:

```text
intent -> law -> failure classes -> positive fixtures -> negative fixtures -> replay -> proof gate
```

Proof gate:

- acceptance criteria are externally checkable
- at least one failure case is named
- proof output shape is defined
- agent cannot satisfy the task by self-report alone

Output: testbench brief, validator backlog item, or fixture plan.

Promotion rule: repeated testbench shapes become validators or compiler IR.

## Recipe 021: Parallel Codex Branch Admission

Purpose: Keep multiple Codex chats safe when they work on the same repo.

When to use: Before starting implementation in any concurrent Codex session,
before committing agent work, or when branch/worktree state is confusing.

Route:

```text
baseline -> worktree -> task branch -> manifest -> testbench -> verify -> task report -> admit -> commit
```

Proof gate:

- repo has a baseline commit
- implementation happens on `codex/<task>`
- task worktree is isolated from other chats
- task manifest names owned files and forbidden surfaces
- final verification passes
- task report names changed files, commands, pass/fail, gaps, and next move

Output: isolated task worktree, admitted task branch, or stop report.

Promotion rule: repeated branch conflicts become ownership rules, validators,
or task-manifest schema work.

## Recipe 019: Memory Unit Classification

Purpose: Classify context before it becomes memory or law.

When to use: Transcripts, reports, notes, source material, cookbook updates, skill creation, or pack context.

Route:

```text
artifact -> memory type -> trust level -> source role -> recall trigger -> forget rule -> promotion target
```

Memory types:

- working
- episodic
- semantic
- procedural
- entity

Proof gate:

- no unclassified context becomes law
- private/local details stay local-only
- stale or contradicted memory has a demotion path
- deletion is replaced by forget/archive/supersede/reject

Output: memory unit record, cookbook recipe, skill candidate, validator candidate, or decision record draft.

Promotion rule: stable memory classes become schema or validator work.

## Recipe 020: Evidence To Procedure Distillation

Purpose: Transform podcasts, transcripts, reports, and research into usable system machinery.

When to use: Dense external material, long chatlogs, research reports, or repeated operational lessons.

Route:

```text
source -> claims -> implications -> functions -> recipes -> automations -> validators
```

Proof gate:

- claims are marked as source-derived, not law
- each action maps to a Motherlabs surface
- outward actions remain approval-gated
- no hype is promoted without evidence

Output: research brief, cookbook patch, automation candidate, skill candidate, or validator backlog item.

Promotion rule: one-off insight stays research; repeated method becomes recipe or skill.

## Recipe 021: Semantic Intent Excavation

Purpose: Turn compressed founder-level direction into validated work without asking for technical task specs.

When to use: Vague intent, CEO-style steering, chatlog instructions, ambient build requests, OpenClaw teaching, or product direction.

Route:

```text
raw intent -> semantic intent -> excavated meaning -> action graph -> testbench -> validation -> report -> promotion
```

Proof gate:

- desired outcome is explicit
- assumptions and non-goals are named
- action nodes have skill routes and validation gates
- high-risk actions are approval-gated and audited
- output returns evidence to semantic authority

Output: `intent.yaml`, action graph, report, skill candidate, validator candidate, or automation candidate.

Promotion rule: repeated action graphs become skills, validators, automations, or graph-control-room nodes.

## Recipe 022: Structure Proposal Admission

Purpose: Capture emerging structure without turning every idea into law or losing it as chat residue.

When to use: New system edges, repeated friction, validator candidates, skill candidates, automation candidates, memory candidates, promotion decisions, or recursive self-improvement proposals.

Route:

```text
observation -> structural edge -> proposal -> decision -> promotion -> recompile -> validation -> audit
```

Proof gate:

- edge has source role, trust level, observed pattern, proposed structure, and evidence
- accepted proposal has promotion target, validation gate, and required evidence
- denied proposal has denial reason
- promotion decision is audited
- high-risk promotion target requires approval

Output: `proposals.yaml`, validator finding, decision record, promoted artifact, or audit evidence.

Promotion rule: accepted is not promoted; only validated artifacts become promoted structure.

## Recipe 011: Local Operating Knowledge

Purpose: Preserve how Motherlabs works internally without exposing private operating notes.

When to use: A pattern is useful for agents but should not become public repo knowledge, product copy, or emitted pack content.

Route:

```text
private observation -> local note -> public-safe summary -> recipe/validator/automation when stable
```

Proof gate:

- private details stay in local/
- tracked docs contain only public-safe summaries
- stable patterns are promoted intentionally
- local notes are not emitted into runtime packs

Output: local-only operating note plus optional public-safe cookbook summary.

Promotion rule: private notes may inform canon, but canon must contain only stable, general, non-sensitive rules.

## Recipe 012: Skill System Creation

Purpose: Turn repeated work into a governed skill system without creating prompt clutter.

When to use: A workflow appears repeatedly, has clear triggers, and needs a reusable method stronger than a cookbook recipe.

Route:

```text
repeated workflow -> route check -> trigger contract -> authority -> proof gate -> skill -> cookbook pointer
```

Proof gate:

- existing skills and recipes were checked first
- new skill has trigger and non-trigger conditions
- allowed and forbidden actions are explicit
- stop conditions are explicit
- verification ran or blocker is named

Output: governed skill, rejected skill proposal, or cookbook-only recipe.

Promotion rule: create skills after repetition, not after first inspiration.

## Recipe 013: Skill Merge

Purpose: Prevent skill sprawl by merging, composing, or deprecating overlapping methods.

When to use: Skills or recipes have overlapping triggers, contradictory law, duplicate workflows, or confusing routing.

Route:

```text
inventory -> compare triggers -> compare authority -> compare proof gates -> keep/compose/merge/deprecate
```

Proof gate:

- stricter law is preserved
- unique value is not lost
- public/private boundaries stay intact
- cookbook and routing tables are updated

Output: merge decision and patch.

Promotion rule: compose related skills with a coordinator unless one merged skill is clearly safer.

## Recipe 014: Skill Coordination

Purpose: Decide which skill, recipe, validator, automation, or operator lane should run and in what order.

When to use: A request touches multiple methods or the right route is unclear.

Route:

```text
intent -> classify -> check law -> browse cookbook -> inspect skills -> select route -> execute -> verify -> promote
```

Proof gate:

- classification is explicit
- selected route is named
- rejected routes are named when relevant
- verification ran or blocker is named

Output: routed work plan, implemented slice, or stop report.

Promotion rule: coordination owns timing; specialist skills own execution.

## Recipe 015: Skill Excavation

Purpose: Detect missing skills from repeated structure before creating new methods.

When to use: A workflow creates pressure for a new skill, but the need has not been proven.

Route:

```text
structure -> repeated pressure -> missing method -> candidate report -> create / merge / recipe / automation / reject
```

Proof gate:

- existing skills and recipes were inspected
- structural pressure is named
- overlap is identified
- recommendation is one of create, merge, recipe, automation, or reject
- confidence is low, medium, or high

Output: skill candidate report.

Promotion rule: create skills from repeated structure, not inspiration.

## Recipe 016: Intent Compilation

Purpose: Convert raw intent into classified context and routed work without executing it directly.

When to use: New intent appears from Alex, automation reports, verifier failures, skill excavation, cookbook reviews, friction reviews, or local-only notes.

Route:

```text
raw intent -> classified context -> action plan -> routed skill -> verification -> promotion
```

Proof gate:

- source is named
- role and trust level are assigned
- authority boundary is explicit
- route goes through action-expander and coordinate-skills
- verification and promotion target are named

Output: action candidate, skill candidate, validator backlog item, proof draft, automation report, or stop report.

Promotion rule: only classified and admitted intent can drive execution.

## Recipe 017: Ambient Build Check-In

Purpose: Let Alex arrive, read one operating report, give rough intent, approve or veto, and leave.

When to use: A chatlog, automation report, local intent inbox, repo state, or system-generated observation must become a compact operating report.

Route:

```text
Alex intent + system-generated intent + chatlog/report residue -> intent compiler -> action planner -> skill coordinator -> verification -> check-in report
```

Proof gate:

- verified facts are separated from candidate intent
- approval-gated work is named
- blockers are explicit
- one strongest compounding move is named
- local-only details are not copied into tracked reports

Output: check-in report.

Promotion rule: repeated report items become validator backlog, cookbook recipe, skill candidate, automation candidate, proof asset, or decision record.
