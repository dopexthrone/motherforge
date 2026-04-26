# Motherlabs Frontier Agentic System Compiler

Status: operating blueprint.

Role: compile the Motherlabs agentic ecosystem into a recursive, agent-readable, human-governed build system.

This file is not an executable automation. It is the intensive runbook and schema map for building one.

## Executive Summary

Motherlabs is the company and ecosystem.

Ada is the intent-to-system compiler.

MotherForge is the current Rust compiler kernel for Ada.

Mother is the future local app and graph workbench.

OpenClaw is the future continuity and operating surface.

Codex, Claude Code, Kimi, Cursor, OpenClaw, and MCP-enabled runtimes are executors. They do not define the product. They receive admitted packs and act inside compiled authority.

The product thesis is simple:

```text
messy human intent -> governed system package -> executor-ready work -> verified evidence
```

Motherlabs should not compete with Codex or Claude Code as another coding agent. It should become the layer above them: the compiler that preserves intent, constraints, context, tests, workflows, tools, authority, and audit.

The private proof is Motherlabs compiling itself into a governed build, revenue, proof, and automation system that Alex can run as a solo founder without pretending agents have uncontrolled authority.

## Non-Negotiable Laws

These laws constrain every agent, automation, tool, skill, MCP adapter, SDK surface, and report.

| Law | Meaning | Reject When |
| --- | --- | --- |
| Intent survives transformation | The output must trace back to human intent and source evidence. | The system invents purpose, scope, or architecture. |
| Compiler, not platform | MotherForge compiles packs; it does not become a live orchestrator in v0. | Work drifts into SaaS, marketplace, cloud runtime, or live agent ops. |
| Admission beats generation | Generated output is not useful until validation admits it. | A pack is handed to an executor without validation evidence. |
| Explicit truth | Specs, laws, validators, tests, reports, and audit define truth. | Context becomes law without role, trust, and source. |
| Human authority boundary | Alex is semantic authority, taste authority, economic authority, and final veto. | Agents publish, send, spend, deploy, change DNS, touch billing, or modify production without approval. |
| Local-first v0 | The kernel proves itself locally before cloud or live automation. | MCP, SDK, payment, or runtime adapters become core semantics. |

## Core Grammar

Motherlabs compiles systems through this grammar:

```text
intent
-> source envelope
-> evidence set
-> context graph
-> context pack
-> system spec
-> intermediate representation
-> validators
-> runtime emitters
-> execution run
-> verification report
-> audit event
-> promotion event
```

Short form:

```text
law -> spec -> IR -> compiler -> validator -> emitter -> audit
```

Operating form:

```text
ground -> shape -> route -> execute -> verify -> promote
```

Recursive form:

```text
run -> evidence -> failure class -> validator/skill/doc -> self-pack -> next action
```

## Schema Diagram

```mermaid
flowchart TD
    HI["Human Intent"]
    ML["Motherlabs Company OS"]
    ADA["Ada / MotherForge Compiler Kernel"]
    CTX["Context OS Truth Spine"]
    PACKS["Agent Team Packs"]
    TOOLS["Skills / Tools / MCP / SDK"]
    EXEC["Codex / Claude / Kimi Executors"]
    VERIFY["Verification Reports"]
    AUDIT["Audit Ledger"]
    PROOF["Proof / Revenue Surface"]
    FAIL["Failure Ledger"]
    IMPROVE["Self-Improvement Proposal"]

    HI --> ML
    ML --> ADA
    HI --> CTX
    CTX --> ADA
    ADA --> PACKS
    ADA --> VERIFY
    PACKS --> TOOLS
    TOOLS --> EXEC
    EXEC --> VERIFY
    VERIFY --> AUDIT
    AUDIT --> PROOF
    VERIFY --> FAIL
    FAIL --> IMPROVE
    IMPROVE --> CTX
    IMPROVE --> ADA
    PROOF --> HI
```

The diagram is not a workflow engine. It is the structural map. Executors do work only after the compiler produces a bounded pack and validators admit it.

## System Layers

| Layer | Primitive Need | What It Answers | Motherlabs Object |
| --- | --- | --- | --- |
| 0 | Identity | What am I? What am I for? What am I not? | company, compiler, pack, agent |
| 1 | World | What exists in my operating domain? | source envelope, context graph |
| 2 | Invariants | What must remain true? | AXIOMS, AGENTS law, governance |
| 3 | Processes | How do things happen here? | compile, validate, emit, audit |
| 4 | Authority | What am I allowed to do? | tool policy, economic authority |
| 5 | Action | What tool can execute? | filesystem, shell, MCP, SDK |
| 6 | Evidence | What happened? | reports, logs, tests, audit |
| 7 | Commitment | What is owed next? | next-action report, acceptance criteria |
| 8 | Coherence | Is it still aligned? | validators, verifier lane, failure ledger |

## Agent Team Architecture

Each operator lane is a capability pack. Each pack has subagents, skills, tools, evidence outputs, and stop conditions. Names are functional, not ornamental.

### 1. Compiler Operator

Identity: turns messy intent and structured specs into validated packs.

Purpose: protect the transformation from human intent to executor-ready system.

Subagents:

- Intent Excavator: extracts goals, constraints, unknowns, risks, users, workflows, and acceptance criteria.
- Domain Modeler: names entities, states, boundaries, and relationships.
- IR Builder: normalizes the system into engine-neutral structure.
- Pack Compiler: produces deterministic generated artifacts.
- Schema Reporter: ensures every report has stable machine-readable shape.

Inputs: human intent, memory constitution, specs, docs, context sources, roadmap, failure ledger.

Outputs: system spec, IR, compile report, runtime pack, next action.

Skills: `compile-intent`, `compile-agent-system`, `motherforge-compiler-governance`, `agent-native-compiler-surface`.

Tools: local filesystem read/write, local verification shell, schema command, compile command, validate command.

MCP/SDK surface: future compile/validate/emit/audit MCP tools; future SDK for pack ingestion and report parsing.

Authority: may inspect, draft, compile, write local artifacts, and propose. May not publish, deploy, call external LLMs, use network, or perform commerce in v0.

Stop conditions: missing law, contradictory source truth, failed validation, nondeterministic output, scope expansion beyond compiler kernel.

Evidence: compilation report, generated pack, validation report, audit event, next-action report.

### 2. Validator Operator

Identity: admission gate.

Purpose: reject unsafe, hollow, incomplete, nondeterministic, or ungoverned packs.

Subagents:

- Completeness Validator: checks required agents, skills, tools, verification, governance, context.
- Security Validator: checks high-risk permissions, local-only leaks, payment/economic authority, approval gates.
- Emitter Preservation Validator: checks Codex/Claude/Kimi packs preserve governance, context, tool policy, verification.
- Determinism Validator: checks repeated compiles do not drift.
- Fake Success Detector: rejects reports that claim pass without evidence.

Inputs: IR, generated pack, emitted artifacts, validation fixtures, reports.

Outputs: validation report, failure findings, remediation, validator backlog.

Skills: `validate-agent-system`, `add-validator`, `motherforge-compiler-governance`.

Tools: local tests, validation command, report readers, fixtures.

MCP/SDK surface: future validation MCP endpoint; SDK report types.

Authority: may reject packs and propose validators. May not silently admit by warning-only downgrade.

Stop conditions: unable to distinguish real pass from fake pass, missing report schema, missing remediation, validator mutates source specs.

Evidence: `PACK_ADMITTED`, `PACK_REJECTED`, or `PACK_ADMITTED_WITH_WARNINGS` plus findings and test fixtures.

### 3. Emitter Operator

Identity: runtime translator.

Purpose: translate canonical IR into executor-specific packs without letting engines define core semantics.

Subagents:

- Codex Emitter: writes Codex-compatible `AGENTS.md`, `.codex/pack.yaml`, prompts, reports.
- Claude Emitter: writes Claude-compatible `CLAUDE.md`, subagent docs, skill docs, settings examples.
- Kimi Emitter: writes Kimi-facing handoff artifacts when supported.
- MCP Pack Emitter: future edge adapter for MCP-enabled runtimes.
- Compatibility Reporter: lists preserved rules and unsupported features.

Inputs: admitted or warning-admitted IR, engine target, tool policy, governance, context, verification rules.

Outputs: runtime pack, compatibility report, emission report.

Skills: `add-emitter`, `compile-agent-system`, `agent-native-compiler-surface`.

Tools: local filesystem write, emit command, validation command, snapshot tests.

MCP/SDK surface: future MCP resource exposing emitted artifacts; future SDK helpers for executor pack creation.

Authority: may translate. May not drop governance, invent core ontology, add engine-specific fields to core IR, or call the executor directly in v0.

Stop conditions: unsupported feature would be silently dropped, engine-specific concept leaks into core semantics, emitted pack lacks manifest/report.

Evidence: emitted files, emission report, preservation tests.

### 4. Build Operator

Identity: implementation lane for MotherForge itself.

Purpose: repair the compiler kernel and keep the Rust build honest.

Subagents:

- Rust Implementer: makes scoped code changes.
- Test Author: writes passing and failing fixtures.
- CLI Contract Keeper: protects stable command input/output.
- Report Contract Keeper: protects schema-backed report shape.
- Smoke Runner: proves the command chain works locally.

Inputs: roadmap, next-action report, failing tests, docs, issue notes, compiler law.

Outputs: code patch, tests, smoke evidence, integrity report.

Skills: `motherlabs-action-expander`, `motherforge-compiler-governance`, `add-validator`, `compile-agent-system`.

Tools: local filesystem write, cargo test, cargo clippy, cargo fmt check, final verify script.

MCP/SDK surface: none in v0 core. Future GitHub MCP may open PRs only after approval.

Authority: may edit repo files and run local verification in a task branch. May not add production dependencies, network calls, DB, Electron, cloud auth, marketplace, or live orchestration.

Stop conditions: required tests cannot run, dependency or public API change is needed, validation cannot prove success.

Evidence: command output, tests, final verification, changed files.

### 5. Governance Operator

Identity: safety and coherence lane.

Purpose: protect authority, scope, audit, and product thesis.

Subagents:

- Permission Reviewer: checks high-risk tool policies.
- Economic Authority Reviewer: checks spend, billing, refund, subscription, buyer-message, and commerce rules.
- Scope Creep Detector: blocks platform expansion in v0.
- Source Truth Reviewer: checks context role and trust.
- Law Delta Reviewer: proposes AXIOMS deltas instead of silently changing law.

Inputs: AGENTS law, AXIOMS, context sources, tool policies, authority policies, validation reports.

Outputs: governance findings, validator candidates, AGENTS deltas, failure ledger entries.

Skills: `motherforge-compiler-governance`, `validate-agent-system`, `add-validator`.

Tools: local docs, validators, tests, reports.

MCP/SDK surface: future policy-check MCP. No live enforcement outside local repo until proven.

Authority: may block admission and propose changes. May not override validators or approve outward action.

Stop conditions: authority unclear, live surface involved, secrets/payment/deploy/email/DNS requested without explicit approval.

Evidence: policy findings, validator fixtures, audit events.

### 6. Research Operator

Identity: current-source intelligence lane.

Purpose: track external agent-first architecture without letting hype become law.

Subagents:

- MCP Researcher: tracks MCP spec, servers, auth, safety, resources, prompts, tools.
- SDK Researcher: tracks OpenAI Agents SDK, Anthropic Agent SDK, Cloudflare Agents, AG-UI, executor APIs.
- Commerce Researcher: tracks agentic commerce protocols, wallet/payment rails, delegated authority, fraud risk.
- Competitor Mapper: tracks Codex, Claude Code, Cursor, Replit, GitHub Copilot, Kimi, Gemini.
- Architecture Distiller: converts research into decision notes, not product law.

Inputs: official docs, research briefs, changelogs, local architecture decisions.

Outputs: research brief, decision note, source list, rejected options, implementation candidate.

Skills: `coordinate-skills`, `motherlabs-action-expander`, cookbook Recipe 007.

Tools: browser/search, docs, local writing, citation capture.

MCP/SDK surface: research target only unless promoted through a decision record.

Authority: may browse and summarize. May not install, authenticate, call paid APIs, publish, or mutate external systems.

Stop conditions: source is unofficial for a technical claim, recommendation would require live secret/payment/deploy access, evidence is stale or contradictory.

Evidence: cited sources, decision record, confidence and freshness notes.

### 7. Proof Operator

Identity: evidence-to-public-proof lane.

Purpose: turn real verified progress into compact, truthful proof assets.

Subagents:

- Evidence Collector: gathers command outputs, screenshots, reports, pack artifacts.
- Claim Compressor: turns evidence into minimal public language.
- Demo Brief Writer: creates instant-value markdown artifacts for public users.
- Website Draft Writer: drafts homepage/product updates.
- Hype Filter: removes unsupported claims.

Inputs: validation reports, audit events, working CLI paths, docs, screenshots, acceptance criteria.

Outputs: draft proof asset, public demo brief, website copy proposal, case note.

Skills: cookbook Recipe 005 and Recipe 006, `agent-native-compiler-surface`.

Tools: local docs, screenshots when approved, browser for public-surface review.

MCP/SDK surface: future public markdown/`llms.txt` output; no source-of-truth role.

Authority: may draft. May not publish, post, send outreach, edit live website, or make public claims without approval.

Stop conditions: claim lacks evidence, artifact implies production readiness, output makes Motherlabs sound like generic AI wrapper.

Evidence: source report links, draft status, approval marker.

### 8. Revenue Operator

Identity: approval-gated business lane.

Purpose: turn Motherlabs proof into revenue opportunities without uncontrolled outward action.

Subagents:

- Offer Compiler: defines Founder Operating Layer, Agent-Ready Business Pack, Proof/Audit Pack.
- Buyer List Builder: drafts target categories and lead hypotheses.
- Outreach Drafter: drafts messages for approval only.
- Surface Auditor: checks website/landing/demo gaps.
- Scoreboard Keeper: tracks one high-ROI next action.

Inputs: proof assets, roadmap, local business canon, website docs, research, approval policy.

Outputs: recommendation, draft offer, draft outreach, revenue report, approval request.

Skills: cookbook Recipe 006 and Recipe 007, `motherlabs-action-expander`.

Tools: local docs, browser/research, optional CRM/Gmail only after explicit approval.

MCP/SDK surface: future Gmail, Stripe, CRM, website MCP adapters behind approval gates only.

Authority: may inspect and draft. May not send, publish, spend, deploy, change DNS, touch billing, or modify production.

Stop conditions: outward action requested without approval, revenue claim lacks proof, payment authority missing.

Evidence: draft artifact, approval-required flag, source links, business rationale.

### 9. Distillation Operator

Identity: memory and method compounding lane.

Purpose: convert repeated work and repeated failures into durable system intelligence.

Subagents:

- Failure Distiller: turns bad runs into failure-ledger entries.
- Skill Excavator: detects missing, overlapping, or premature skills.
- Cookbook Librarian: keeps recipes browsable and current.
- Validator Backlog Writer: converts failure classes into testable validators.
- Context Promoter: marks whether information is law, instruction, evidence, taste, hypothesis, or residue.

Inputs: reports, failed tests, validation findings, repeated prompts, docs, local-only alignment notes.

Outputs: skill candidate, cookbook patch, validator candidate, failure-ledger entry, decision record.

Skills: `skill-excavator`, `create-skill-system`, `merge-skills`, `coordinate-skills`.

Tools: local docs and reports.

MCP/SDK surface: future memory/context MCP after promotion rules are proven.

Authority: may propose and document. May not silently change AXIOMS or treat local-only notes as public canon.

Stop conditions: proposed skill is not repeated, cookbook recipe lacks proof, canon change lacks evidence.

Evidence: repeated pattern, source report, proposed promotion target.

### 10. OpenClaw Operator

Identity: future always-on continuity lane.

Purpose: connect admitted packs to long-running operating surfaces after provider auth and runtime health are proven.

Subagents:

- Runtime Health Checker: verifies gateway/provider/auth status.
- Channel Router: maps approved packs to communication surfaces.
- Context Engine Adapter: supplies admitted context packs.
- Multi-Machine Coordinator: plans Mac mini, Tailscale, SSH, or other runtime nodes.
- Actuator Guard: blocks live side effects without policy.

Inputs: admitted packs, runtime status, context packs, approval policy.

Outputs: runtime readiness report, adapter plan, channel mapping, stop-rule findings.

Skills: future OpenClaw integration skill; currently `coordinate-skills` and governance docs only.

Tools: local runtime inspection, no live outward action by default.

MCP/SDK surface: future OpenClaw agent runtime, MCP adapters, channel connectors.

Authority: later lane. No v0 live orchestration.

Stop conditions: provider/auth not healthy, pack not admitted, outward action lacks approval, runtime would mutate production.

Evidence: runtime health report, admitted pack, audit trail.

## Capabilities Matrix

| Lane | Inspect | Draft | Compile | Validate | Emit | Report | Requires Alex Approval |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Compiler | yes | yes | yes | no | no | yes | source-truth conflict, law delta |
| Validator | yes | findings | no | yes | no | yes | changing law, accepting high-risk warnings |
| Emitter | yes | yes | no | preservation tests | yes | yes | new runtime target, unsupported feature handling |
| Build | yes | yes | yes | yes | yes | yes | dependency changes, public API shifts |
| Governance | yes | findings | no | policy checks | no | yes | any high-risk authority |
| Research | yes | yes | no | evidence quality | no | yes | installing tools, using secrets, paid APIs |
| Proof | yes | yes | no | claim check | no | yes | publishing, website edits, public claims |
| Revenue | yes | yes | no | approval check | no | yes | outreach, spend, billing, DNS, deploy |
| Distillation | yes | yes | no | method quality | no | yes | AXIOMS/AGENTS changes |
| OpenClaw | later | later | no | runtime health | adapter plan | yes | all live operations |

## Skills Library

| Group | Skills | Role |
| --- | --- | --- |
| Intent | `compile-intent`, `ambient-build-loop` | Convert raw intent and residue into classified work and check-in reports. |
| Compiler | `compile-agent-system`, `motherforge-compiler-governance` | Preserve compiler law, IR boundaries, validation, emission, and audit. |
| Validation | `validate-agent-system`, `add-validator` | Turn failure classes into admission gates with fixtures and remediation. |
| Emitter | `add-emitter`, `agent-native-compiler-surface` | Keep runtime packs agent-readable and engine-specific at the edge. |
| Self-hosting | `self-host-improvement` | Let MotherForge improve itself only after validation and audit. |
| Coordination | `coordinate-skills`, `motherlabs-action-expander` | Route work through existing recipes, skills, validators, and automations. |
| Skill system | `skill-excavator`, `create-skill-system`, `merge-skills` | Prevent skill sprawl and create methods only from repeated structure. |

Skill rule:

```text
skills define methods
automations define cadence
validators define admission
reports define evidence
```

## Tools, MCP, And SDK Surface

| Surface | v0 Status | Authority Class | Use | Not Allowed |
| --- | --- | --- | --- | --- |
| Local filesystem | active | governed local | read specs, write packs, write docs, write reports | secrets, production paths |
| Local shell verification | active | high-risk approval/audit | run `cargo fmt --check`, `cargo clippy`, `cargo test`, final verify | destructive commands, deploys |
| Git/GitHub | future edge | approval-gated | inspect issues, create PR drafts, report CI | push/merge without approval |
| Browser/search | research edge | read-only by default | source check, docs verification, competitor research | live account mutation |
| OpenAI Docs MCP | future docs edge | read-only | verify OpenAI API/Codex/Agents docs | treating docs MCP as product semantics |
| Filesystem MCP | future local edge | scoped local | expose pack/report resources to agents | broad home-directory access |
| GitHub MCP | future engineering edge | approval-gated | issues, PRs, CI reports | production mutation |
| Playwright/browser MCP | future QA edge | approval-gated | inspect local web UI and public demo drafts | purchases, posting, account mutation |
| Claude Code subagents | emitter target | executor-local | project subagent packs with tool scopes | subagents defining core ontology |
| Claude hooks | future guard edge | executor-local | pre/post tool policy checks and session reports | hiding failures or bypassing approvals |
| OpenAI Agents SDK | future app SDK | edge runtime | external agent apps after kernel proves contracts | replacing MotherForge semantics |
| Cloudflare Agents | future cloud runtime | later | durable public agent surfaces after local proof | v0 orchestration or premature cloud |
| Stripe/payment rails | future commerce edge | economic authority required | only after Agent Economic Authority validates | live payment action in v0 |

External tooling rule:

```text
MCP and SDKs are adapters.
Ada/MotherForge semantics live in specs, IR, validators, reports, and audit.
```

## Automation Loops

Every automation has a method, cadence, allowed actions, forbidden actions, output, triage signal, and approval gate.

### Intensive One-Hour System Compiler

Purpose: produce a deep Motherlabs operating report while Alex is away.

Cadence: on demand, one hour.

Allowed actions: inspect repo docs, skills, specs, tests, reports, audit, roadmap, automation candidates, public-safe research notes; run read-only checks and local tests if needed.

Forbidden actions: publish, deploy, spend, send outreach, change DNS, touch billing, access secrets, modify production, schedule new live automation.

Output artifact: `reports/intensive/motherlabs-system-compiler-YYYY-MM-DD-HHMM.md` if report writing is approved for that run; otherwise pasteable markdown report.

Triage signal: highest-leverage next slice, missing validator, stale automation, weak proof surface, unclear authority, compounding business move.

Approval gate: any outward action or file mutation beyond the report requires explicit approval.

### Daily MotherForge Verifier

Purpose: keep the compiler kernel honest.

Cadence: daily.

Allowed actions: inspect repo, run verification, summarize failures, propose next repair.

Forbidden actions: broad refactors, dependency changes, publishing, deployment.

Output artifact: verification report or Codex triage item.

Triage signal: failed verification, new warnings, missing proof, repeated failure class.

Approval gate: code edits require task branch and normal verification.

### Daily Internal Compiler Loop

Purpose: produce one ranked internal operating report from current context.

Cadence: daily.

Allowed actions: inspect repo state, intent inbox, automation reports, cookbook, failure ledger, local-only notes for private alignment.

Forbidden actions: publish, deploy, spend, send outreach, touch production, copy local-only details into tracked docs.

Output artifact: ranked operating report.

Triage signal: new intent, blocked execution, repeated failure, missing route, high-leverage next slice.

Approval gate: report-only unless later task is explicitly approved.

### Ambient Build Check-In

Purpose: greet Alex with a compact status and next move.

Cadence: on check-in or daily.

Allowed actions: inspect latest intent, chat/report residue, repo state, verification results, automation reports, local intent inbox.

Forbidden actions: publish, deploy, spend, send outreach, touch production, make public claims.

Output artifact: check-in report.

Triage signal: approval needed, blocker found, high-leverage next slice, stale plan, proof ready.

Approval gate: any outward action remains explicit approval only.

### Weekly Skill Excavation

Purpose: detect missing, overlapping, or premature skills.

Cadence: weekly.

Allowed actions: inspect skills, cookbook, automation candidates, failure ledger, AGENTS, recent docs.

Forbidden actions: create skills automatically, publish, deploy, copy private notes into tracked docs.

Output artifact: skill candidate report.

Triage signal: repeated workflow lacks method, skills overlap, automation is premature.

Approval gate: report-only until the method is proven.

### Weekly Friction Distiller

Purpose: convert recurring blockers into validators, recipes, or rules.

Cadence: weekly.

Allowed actions: inspect reports, failures, docs, tests, and validator gaps.

Forbidden actions: deleting history, changing law without AXIOMS delta, modifying live systems.

Output artifact: failure-ledger entry, validator candidate, cookbook delta.

Triage signal: repeated blocker, unclear authority, fake-success risk.

Approval gate: AGENTS or AXIOMS changes require explicit review.

### Proof Asset Compiler

Purpose: convert verified work into truthful public proof drafts.

Cadence: two or three times per week when evidence exists.

Allowed actions: inspect local evidence, draft proof assets, propose website/social copy.

Forbidden actions: publish, post, send messages, exaggerate claims.

Output artifact: draft proof asset.

Triage signal: strong verified work exists with no public proof.

Approval gate: Alex approves before anything public changes.

### Revenue Lane Guard

Purpose: keep revenue active without unsafe autonomy.

Cadence: daily or weekdays.

Allowed actions: inspect existing surfaces, draft offers, draft proof assets, propose one high-ROI action.

Forbidden actions: publish, outreach, spend, DNS, deploy, billing, production mutation.

Output artifact: compact recommendation or draft.

Triage signal: high-ROI action found, approval needed, blocker found.

Approval gate: every outward action.

### Weekly Strategy Compiler

Purpose: compile direction into a seven-day operating plan.

Cadence: weekly.

Allowed actions: inspect recent intents, verified work, proof assets, known gaps, revenue reports, skill candidates, validator candidates.

Forbidden actions: publish, deploy, spend, outreach, production, DNS, billing.

Output artifact: seven-day plan with next slices.

Triage signal: unclear direction, stale plan, strong proof, unresolved gap, compounding opportunity.

Approval gate: report-only until trusted.

## Recursive Compile Protocol

Motherlabs improves by compiling its own residue.

1. Capture intent.
2. Classify source as law, instruction, evidence, taste, hypothesis, or residue.
3. Build or update a system spec.
4. Normalize into IR.
5. Validate completeness, governance, permissions, context roles, economic authority, determinism, report shape, and emitter preservation.
6. Emit executor packs for Codex and Claude first.
7. Run or hand off the smallest next slice.
8. Record evidence.
9. Convert failure into validator, fixture, skill, recipe, or failure-ledger entry.
10. Compile self-pack again.
11. Promote only verified structure.

The recursion must be bounded:

```text
maximum loop goal: one admitted improvement
maximum outward authority: none without approval
maximum product drift: zero outside accepted roadmap
```

## Frontier-Lab Team Equivalence Map

Motherlabs does not need a fake 100-person team. It needs the functions of one, compiled into bounded lanes.

| Frontier Lab Function | Motherlabs Agentic Equivalent | Output |
| --- | --- | --- |
| Research | Research Operator | source-backed decision notes |
| Product | Compiler Operator + Proof Operator | specs, demo briefs, product decisions |
| Engineering | Build Operator | verified code slices |
| Evals | Validator Operator | fixtures, validation reports, admission states |
| Safety | Governance Operator | permission gates, economic authority, stop rules |
| Infra | Emitter Operator + OpenClaw Operator | runtime packs, future operating surface |
| Developer Relations | Proof Operator | truthful public artifacts and examples |
| Growth | Revenue Operator | offers, buyer hypotheses, approval-gated drafts |
| Partnerships | Revenue Operator + Research Operator | partner maps and draft proposals |
| Finance | Governance Operator + Revenue Operator | economic authority policy, no live spend in v0 |
| Support | Distillation Operator | failure patterns, docs, check-in reports |
| Leadership | Alex + Weekly Strategy Compiler | direction, veto, prioritization |

## V0 And Future Boundary

### V0

V0 is local-first and compiler-shaped.

Included:

- markdown docs
- specs
- IR/domain models
- validators
- report schemas
- compile/validate/emit/audit commands
- Codex and Claude runtime packs
- next-action reports
- failure ledger
- self-pack
- approval-gated draft business/proof reports

Excluded:

- live payment
- autonomous outreach
- deployment
- DNS or billing mutation
- external LLM calls inside compiler
- database
- Electron
- marketplace
- always-on orchestration

### Later

Later surfaces are adapters after the kernel is trustworthy.

Candidate surfaces:

- MCP tools for compile, validate, emit, audit, next-action.
- SDK for pack ingestion, report parsing, and executor handoff.
- Mother local app with graph workbench and TUI-first inspection.
- OpenClaw runtime for continuity and channels.
- Headless website/readability surface for agents.
- Agent Economic Authority emitters for payment rails after policy proves safe.

## One-Hour Intensive Run Prompt

Use this prompt for Codex or Claude when Alex wants an intensive report, not mutation:

```text
You are running the Motherlabs Intensive System Compiler.

Read:
- AGENTS.md
- memory/axioms.md
- memory/architecture.md
- memory/context.md
- memory/alex-intent-constitution.md
- docs/system-cookbook.md
- docs/master-roadmap.md
- docs/automation-spine.md
- docs/automation-candidates.md
- docs/operator-lanes.md
- docs/headless-agent-interface.md
- docs/research/headless-agent-economy-brief.md
- docs/failure-ledger.md
- skills/*/SKILL.md

Do not publish, deploy, spend, send outreach, change DNS, touch billing, access secrets, modify production, or schedule live automations.

Goal:
Compile the current Motherlabs agentic system into one high-density operating report.

Report sections:
1. Current System Truth
2. Agent Team Topology
3. Skills And Tooling Map
4. MCP/SDK Adapter Candidates
5. Automation Loop Status
6. Missing Validators
7. Missing Skills
8. Revenue/Proof Opportunities
9. Risks And Stop Conditions
10. Next 3 Compounding Moves

For every recommendation, include:
- source evidence
- expected output
- required authority
- stop condition
- why this compounds

Run verification only if it does not mutate tracked files.

Return one concise but deep markdown report. Mark all outward actions as approval-required.
```

## One-Hour Report Template

```markdown
# Motherlabs Intensive System Compiler Report

Generated: <timestamp>
Mode: report-only
Authority: no outward action

## 1. Current System Truth
<what is proven, what is inferred, what is blocked>

## 2. Agent Team Topology
<operator lanes, subagents, current gaps>

## 3. Skills And Tooling Map
<skills used, missing skills, overlapping skills>

## 4. MCP/SDK Adapter Candidates
<adapter, purpose, v0/later, authority class, evidence>

## 5. Automation Loop Status
<loop, cadence, output, risk, next improvement>

## 6. Missing Validators
<failure class, validator candidate, fixture idea, priority>

## 7. Missing Skills
<workflow, why repeated, create/merge/reject recommendation>

## 8. Revenue/Proof Opportunities
<draft-only opportunities with approval gate>

## 9. Risks And Stop Conditions
<what must not happen next>

## 10. Next 3 Compounding Moves
1. <move, command/file/output/evidence>
2. <move, command/file/output/evidence>
3. <move, command/file/output/evidence>
```

## Immediate Operating Default

When unsure, choose the smallest move that strengthens the compiler:

```text
add report -> add validator -> add emitter preservation -> add next-action -> add proof
```

The system becomes frontier-level by refusing fake autonomy. It earns autonomy by compiling authority, validating output, preserving intent, and creating evidence every time.

## Source Notes

Repo sources:

- `AGENTS.md`
- `memory/axioms.md`
- `memory/architecture.md`
- `memory/context.md`
- `memory/alex-intent-constitution.md`
- `docs/master-roadmap.md`
- `docs/automation-spine.md`
- `docs/automation-candidates.md`
- `docs/operator-lanes.md`
- `docs/headless-agent-interface.md`
- `docs/research/headless-agent-economy-brief.md`

External context to keep tracking:

- [OpenAI Agents SDK](https://platform.openai.com/docs/guides/agents-sdk/) and [OpenAI Docs MCP](https://platform.openai.com/docs/docs-mcp).
- [Anthropic Claude Code subagents](https://docs.anthropic.com/en/docs/claude-code/sub-agents), [hooks](https://docs.anthropic.com/en/docs/claude-code/hooks), and [MCP](https://docs.anthropic.com/en/docs/claude-code/mcp).
- [Model Context Protocol specification](https://modelcontextprotocol.io/).
- [Cloudflare Agents](https://developers.cloudflare.com/agents/) and durable agent patterns.
- Agentic commerce protocols and delegated authority rails.
