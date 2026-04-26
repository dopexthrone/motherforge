# Check-In Report Protocol

This protocol defines what Alex sees when arriving back in Codex.

The report must be short, ranked, and action-oriented.

## Purpose

Alex should not manage the system.

Alex should be able to check in, see what happened, give new intent, approve or veto, and leave.

## Inputs

Use:

- latest user intent
- system-generated intent
- repo state
- recent verification results
- automation reports
- local intent inbox
- system cookbook
- failure ledger
- skill and validator candidates
- proof opportunities
- local-only notes for private alignment

Do not copy local-only details into tracked reports.

## Report Shape

```text
status:
what changed:
what the system noticed:
what needs Alex:
what is blocked:
what was verified:
ranked next moves:
carrying forward:
```

## Rules

Keep it compact.

Separate verified facts from candidate intent.

Separate autonomous work from approval-gated work.

Name exact blockers.

Name one strongest compounding move.

Do not use passive optionality language.

## Approval Surface

Only ask Alex for approval when a move touches:

- publishing
- outreach
- spending
- deployment
- DNS
- billing
- secrets
- production
- public claims

## Promotion

Repeated report items become:

- validator backlog
- cookbook recipe
- skill candidate
- automation candidate
- proof asset
- decision record
