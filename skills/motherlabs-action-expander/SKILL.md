---
name: motherlabs-action-expander
description: Use for every Motherlabs or MotherForge task where Codex should turn a request into grounded, routed, verified, and reusable work instead of a one-step action.
---

# Motherlabs Action Expander

## Root Law

No consequential Motherlabs task is a single step.

Every task must use the surrounding system knowledge before execution:

```text
intent -> memory lookup -> law check -> task graph -> branch -> execution -> verification -> evidence -> promotion
```

Codex is the execution engine.
Ada / MotherForge is the compiler authority.
Repo law, AXIOMS, validators, tests, and audit evidence are the source of truth.

## Required Expansion

For every task, perform these moves:

1. Ground
   Read relevant repo law, memory, docs, decisions, prior failures, and current files.
   If local-only notes exist under local/, use them for alignment without copying private details into tracked docs or emitted packs.

2. Shape
   Classify the work as build, validation, research, proof, governance, product, revenue, automation, or operations.

3. Route
   Select the smallest matching lane, skill, tool, or command path.

4. Execute
   Work on the smallest vertical slice. Use a branch or worktree when implementation is involved.

5. Verify
   Run the strongest local proof available: tests, validators, build checks, schema checks, smoke runs, source citations, or artifact review.

6. Promote
   Convert the result into durable system residue: evidence, decisions, canon, cases, validators, outputs, or automation candidates.
   Promote only public-safe summaries from local-only notes.

## Routing Table

Use these routes before inventing a new one:

- Build work -> Build Operator, compiler skill, Rust tests
- Validator work -> add-validator or validate-agent-system skill
- Emitter work -> add-emitter skill
- Runtime-pack work -> compile-agent-system skill
- Self-hosting work -> self-host-improvement skill
- Governance work -> motherforge-compiler-governance skill
- Product/public-surface work -> proof and instant-value cookbook recipes
- Revenue work -> Revenue Operator with approval gates
- Ambient check-in or system-generated intent -> ambient-build-loop skill
- Raw or newly captured intent -> compile-intent skill
- Repeated work -> automation candidate
- Skill routing work -> coordinate-skills skill
- Missing method pressure -> skill-excavator skill
- Approved skill candidate -> create-skill-system skill
- Overlap or conflict -> merge-skills skill
- Confusing work -> distill into a cookbook recipe or decision record first

## Stop Conditions

Stop and report when:

- source truth is missing or contradictory
- user intent cannot be compiled without a semantic question
- the task would touch production, email, payment, deployment, secrets, DNS, or live business surfaces
- verification cannot distinguish real success from fake success
- a new law would be needed
- implementation would expand v0 beyond compiler scope

## Final Report

Every final report must include:

- what was grounded
- route chosen
- files changed
- commands run
- pass/fail status
- promotion target or known gap
- carrying forward

## Communication Rule

End with continuation language, not optionality language.

Do not use permission-asking endings, passive handoff endings, or the old optional next-action label.

Say:

- carrying forward
- the next move is
- I am treating this as
- this now becomes
- I am locking the next slice as
