# Failure Ledger

## Failure: invented feature outside v0

Correction: add no-scope-creep rule to AGENTS.md and validator backlog.

## Failure: validator returned pass too easily

Correction: add fixture that must fail.

## Failure: scaffold admitted hollow pack

Correction: default scaffolds must include agents, skills, tool policies, verification rules, governance rules, and classified context. Validation command must use the shared validator framework, not a weaker private checklist.

## Failure: high-risk permission had no scope field

Correction: tool policy domain must include `scope`, default scaffolds must populate it, and validation must reject high-risk permissions with empty scope.

## Failure: emitter dropped governance rule

Correction: add snapshot test for governance preservation.
