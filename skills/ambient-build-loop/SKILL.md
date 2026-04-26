---
name: ambient-build-loop
description: Use when compiling Alex intent, system-generated intent, chat/report residue, repo state, and automation findings into a check-in report and routed internal work.
---

# Ambient Build Loop

## Purpose

Make the build ambient from Alex.

Alex can arrive, check the operating report, give rough intent, approve or veto, and leave.

The system compiles its own observations into candidate intents, reports, gaps, and next slices.

## Model

```text
Alex intent + system-generated intent + chatlog/report residue
-> intent compiler
-> action planner
-> skill coordinator
-> validators
-> artifacts
-> check-in report
```

## Intent Sources

Human intent:

- what Alex wants
- what Alex feels
- what Alex sees
- what Alex changes
- what Alex vetoes

System intent:

- failures
- stale docs
- missing validators
- repeated work
- proof opportunities
- automation reports
- skill gaps

## Loop

1. Collect
   Read chat/report residue, repo state, local intent inbox, automation reports, and local-only notes for private alignment.

2. Compile
   Turn observations into classified intents.

3. Rank
   Choose what matters now.

4. Route
   Send each intent to a skill, validator, automation candidate, proof draft, or stop report.

5. Build
   Allow only safe local implementation or report-only output under current authority.

6. Report
   Produce a compact check-in report for Alex.

7. Promote
   Turn repeated patterns into cookbook, skills, validators, or automations.

## Check-In Questions

Answer:

- What happened while Alex was away?
- What matters now?
- What needs approval?
- What did the system build or verify?
- What is blocked?
- What is the strongest compounding move?

## Stop Conditions

Stop and report when:

- source truth conflicts
- authority is unclear
- local-only details would need to be copied outward
- a live outward action is required
- verification cannot be named

## Final Report

Report:

- sources read
- system-generated intents
- ranked moves
- approvals needed
- verification run
- carrying forward
