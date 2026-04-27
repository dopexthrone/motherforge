# Motherlabs Automation Candidates

These are automation candidates from the current Motherlabs / Ada / MotherForge direction.

Do not schedule any automation that can publish, send outreach, spend money, deploy, change DNS, touch billing, access secrets, or modify production without explicit approval.

## Automation Law

Skills define the method.
Automations define the schedule.

Every automation must define:

- purpose
- cadence
- project path
- skill or recipe used
- allowed actions
- forbidden actions
- output artifact
- triage signal
- approval gate

## Candidate 001: Daily MotherForge Verifier

Purpose: Keep the compiler kernel honest.

Cadence: Daily.

Skill or recipe: skills/motherlabs-action-expander/SKILL.md and Recipe 002.

Allowed actions: inspect repo, run verification, summarize failures, propose next repair, write local report if configured.

Forbidden actions: broad refactors, dependency changes, publishing, deployment.

Output artifact: local verification report or Codex triage item.

Triage signal: verification failed, new warnings, missing proof, or repeated failure class.

Approval gate: code edits require a task branch and normal verification.

## Candidate 001A: Daily Internal Compiler Loop

Purpose: Produce one ranked internal operating report from current context.

Cadence: Daily.

Skill or recipe: skills/compile-intent/SKILL.md, skills/motherlabs-action-expander/SKILL.md, and Recipe 016.

Allowed actions: inspect repo state, intent inbox, automation reports, system cookbook, failure ledger, and local-only notes for private alignment.

Forbidden actions: publish, deploy, spend, send outreach, touch production, or copy local-only details into tracked docs.

Output artifact: ranked local operating report or Codex triage summary.

Triage signal: new intent, blocked execution, repeated failure, missing route, or high-leverage next slice.

Approval gate: report-only unless a later task is explicitly approved.

## Candidate 001B: Ambient Build Check-In

Purpose: Give Alex one compact operating report when arriving back in Codex.

Cadence: On check-in or daily.

Skill or recipe: skills/ambient-build-loop/SKILL.md and Recipe 017.

Allowed actions: inspect latest intent, system-generated intent, chat/report residue, repo state, verification results, automation reports, and local intent inbox.

Forbidden actions: publish, deploy, spend, send outreach, touch production, make public claims, or copy local-only details into tracked reports.

Output artifact: check-in report.

Triage signal: approval needed, blocker found, high-leverage next slice, stale plan, or verified work ready for proof.

Approval gate: any outward action remains explicit approval only.

## Candidate 002: Weekly Friction Distiller

Purpose: Convert repeated blockers into validators, cookbook recipes, or AGENTS deltas.

Cadence: Weekly.

Skill or recipe: skills/motherlabs-action-expander/SKILL.md and Recipe 008.

Allowed actions: inspect recent reports, failures, and docs; propose validators; propose cookbook additions; propose branch or skill policy improvements.

Forbidden actions: modifying live systems, deleting history, changing law without AXIOMS delta.

Output artifact: docs or report patch proposal.

Triage signal: same blocker repeated, unclear authority, or fake-success risk.

Approval gate: AGENTS or AXIOMS changes require explicit review.

## Candidate 003: Proof Asset Compiler

Purpose: Turn verified Motherlabs work into compact proof assets.

Cadence: Two or three times per week.

Skill or recipe: Recipe 006.

Allowed actions: inspect local evidence, draft proof assets, propose website or social copy.

Forbidden actions: publish, post, send messages, exaggerate claims.

Output artifact: draft proof asset.

Triage signal: strong verified work exists with no public proof.

Approval gate: Alex approves before anything public changes.

## Candidate 004: Public Demo Brief Evaluator

Purpose: Improve the instant-value Markdown artifact that public users receive.

Cadence: Weekly during product shaping.

Skill or recipe: Recipe 005.

Allowed actions: generate test prompts, compile sample briefs, score usefulness, clarity, assumptions, and next action, propose template improvements.

Forbidden actions: claim the demo is the admitted compiler, call external APIs in v0, deploy.

Output artifact: sample briefs and template improvement notes.

Triage signal: brief feels generic, assumptions are hidden, or next action is weak.

Approval gate: public surface changes require review.

## Candidate 005: Internal Team Pack Auditor

Purpose: Ensure internal agent packs stay governed.

Cadence: Weekly after internal team specs exist.

Skill or recipe: Recipe 009.

Allowed actions: inspect specs and emitted packs, run validators, report missing identity, authority, tools, stop conditions, or evidence.

Forbidden actions: inventing new team members without need, admitting packs without validation.

Output artifact: admission report.

Triage signal: pack rejected, rule dropped by emitter, or permission policy missing.

Approval gate: new high-risk authority requires explicit approval.

## Candidate 006: Decision Architecture Review

Purpose: Improve architecture quality before broad implementation.

Cadence: On demand before major build branches.

Skill or recipe: Recipe 010.

Allowed actions: inspect current architecture, compare options, recommend one small slice, draft decision record.

Forbidden actions: broad rewrite, speculative platform expansion.

Output artifact: decision record draft.

Triage signal: multiple viable paths, unclear boundary, or repeated architecture churn.

Approval gate: accepted decision becomes durable docs.

## Candidate 007: Revenue Lane Guard

Purpose: Keep revenue work active without violating approval boundaries.

Cadence: Daily or every weekday.

Skill or recipe: Revenue Operator, Recipe 006, and Recipe 007.

Allowed actions: inspect existing surfaces, draft offers, draft proof assets, propose one high-ROI action, write local reports.

Forbidden actions: publish, send outreach, spend money, change DNS, deploy risky public changes, modify billing.

Output artifact: one compact recommendation or draft.

Triage signal: high-ROI action found, approval needed, or blocker found.

Approval gate: all outward actions require Alex approval.

## Candidate 008: Cookbook Librarian

Purpose: Keep the system cookbook browsable and useful for agents.

Cadence: Weekly.

Skill or recipe: skills/motherlabs-action-expander/SKILL.md.

Allowed actions: inspect recent decisions, failures, outputs, and repeated prompts; add or refine cookbook recipes; propose stale recipe removals.

Forbidden actions: turning cases into canon without evidence, adding recipes that are not used.

Output artifact: cookbook patch.

Triage signal: repeated work lacks recipe, or recipe is too vague to execute.

Approval gate: canon changes require review.

## Candidate 009: Weekly Skill Excavation

Purpose: Surface missing, overlapping, or premature skills from existing structure.

Cadence: Weekly, after the candidate report format proves useful.

Skill or recipe: skills/skill-excavator/SKILL.md and Recipe 015.

Allowed actions: inspect skills, cookbook, automation candidates, failure ledger, AGENTS.md, recent docs, and local-only notes for private alignment.

Forbidden actions: create skills automatically, copy local-only details into tracked docs, publish, send outreach, deploy, or authorize live outward actions.

Output artifact: skill candidate report.

Triage signal: repeated workflow lacks method, skills overlap, automation is premature, or a proposed skill should be rejected.

Approval gate: report-only until the excavation output is stable and reviewed.

## Candidate 010: Weekly Strategy Compiler

Purpose: Compile Motherlabs direction into a seven-day operating plan.

Cadence: Weekly.

Skill or recipe: skills/compile-intent/SKILL.md, Recipe 016, and Recipe 010.

Allowed actions: inspect recent intents, verified work, proof assets, gaps, revenue lane reports, skill candidates, validator candidates, and automation candidates.

Forbidden actions: publish, deploy, spend, send outreach, touch production, change DNS, modify billing, or claim production readiness without proof.

Output artifact: seven-day operating plan plus skill, validator, and automation candidates.

Triage signal: unclear direction, stale plan, strong proof asset, unresolved gap, or new compounding opportunity.

Approval gate: report-only until trusted.

## Candidate 011: Agentic SDLC Distiller

Purpose: Keep Motherlabs work shaped around harnesses, tests, replay, and admission instead of old ticket/review SDLC.

Cadence: Weekly, and after intensive build loops.

Skill or recipe: Recipe 018 and Recipe 020.

Allowed actions: inspect recent runs, reports, tests, validators, emitted packs, failure ledger entries, and automation outputs; propose one testbench, validator, replay, or promotion improvement.

Forbidden actions: broad rewrites, live deployment, public claims, publishing, outreach, billing, DNS, production mutation, or granting new autonomous authority.

Output artifact: agentic SDLC distillation report.

Triage signal: large generated output with weak tests, vague acceptance criteria, self-judged success, or missing replay/proof gate.

Approval gate: report-only until the recommendation is explicitly selected for implementation.

## Candidate 012: Memory Architecture Auditor

Purpose: Prevent context residue from becoming false law.

Cadence: Weekly.

Skill or recipe: Recipe 019 and Recipe 003.

Allowed actions: inspect docs, reports, cookbook recipes, skills, decision records, and local-only notes for private alignment; classify memory units and propose demotion, archive, supersession, rejection, or promotion.

Forbidden actions: copying local-only details into tracked docs, deleting history, changing AXIOMS, publishing, deployment, outreach, secrets, billing, DNS, or production mutation.

Output artifact: memory architecture audit report.

Triage signal: unclassified context, stale truth, missing provenance, destructive deletion assumption, weak recall trigger, or contradiction.

Approval gate: law/canon changes require explicit review.

## Candidate 013: Testbench Gap Finder

Purpose: Find places where agents could pass by reward-hacking vague tests or self-reporting success.

Cadence: After major compiler, validator, emitter, or agent-pack work.

Skill or recipe: Recipe 018.

Allowed actions: inspect specs, tests, validators, emitted packs, and admission reports; propose positive fixtures, negative fixtures, replay cases, permission gates, and proof-output contracts.

Forbidden actions: changing tests directly, weakening validators, approving packs, broad refactors, live actions, public claims, or production mutation.

Output artifact: fixture and validator backlog.

Triage signal: missing failure case, missing replay, missing proof contract, or acceptance criteria that depend on agent self-report.

Approval gate: implementation requires a normal task branch and verification.

## Candidate 014: System Graph Health Exporter

Purpose: Compile MotherForge, Ada, OpenClaw, worker agents, skills, validators, memory, reports, tools, and external surfaces into one machine-readable system graph.

Cadence: After major compiler, skill, automation, or architecture changes.

Skill or recipe: Recipe 021 and docs/system-closure-and-control-room.md.

Allowed actions: inspect repo specs, docs, emitted packs, validators, automation candidates, reports, and public-safe external surface references; emit a local graph artifact.

Forbidden actions: reading secrets, calling live APIs, mutating production, publishing, deployment, outreach, billing, DNS, or granting new autonomous authority.

Output artifact: local system graph JSON plus compact graph health report.

Triage signal: missing node ownership, missing validation gate, stale proof, broken runtime bridge, unclassified external dependency, or disconnected action graph.

Approval gate: report and local artifact only until graph schema and health rules are admitted.

## Candidate 015: Control Room Health Auditor

Purpose: Turn the system graph into reactor-board health signals: lights, pressure gauges, valve states, endpoint status, proof age, and build-surface recommendations.

Cadence: Weekly, and before intensive build loops.

Skill or recipe: docs/system-closure-and-control-room.md and Recipe 021.

Allowed actions: inspect the local system graph, verification reports, automation reports, failure ledger, validator results, OpenClaw health notes, and emitted pack integrity reports.

Forbidden actions: changing live systems, restarting services, touching secrets, publishing, deployment, outreach, billing, DNS, or production mutation.

Output artifact: control-room health report with green/yellow/red node states and ranked build surfaces.

Triage signal: red node, pressure spike, stale verification, missing endpoint contract, failed automation, or high-leverage next build surface.

Approval gate: report-only until the health evaluator is validated against known-good and known-bad fixtures.

## Candidate 016: Daily Control Room Build Surface Compiler

Purpose: Turn the local system graph into ranked build surfaces for the next operating day.

Cadence: Daily, before Alex check-in.

Skill or recipe: docs/system-closure-and-control-room.md and Recipe 021.

Allowed actions: run local graph export, read `.motherforge/control-room/system-graph.json`, emit `.motherforge/control-room/build-surfaces.json`, and summarize the top red/yellow nodes.

Forbidden actions: executing the recommended tasks, changing live systems, restarting services, touching secrets, publishing, deployment, outreach, billing, DNS, or production mutation.

Output artifact: ranked build-surface report and local build-surfaces JSON.

Triage signal: new red node, new yellow node, missing evidence, stale report, unverified OpenClaw bridge, or repeated unresolved build surface.

Approval gate: report-only until a task is selected and run through normal branch and verification gates.
