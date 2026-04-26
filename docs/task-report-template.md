# Task Report Template

Use this report before admitting a task branch.

```markdown
# Task Report

Branch: codex/<task>
Worktree: <path>
Status: PASS | FAIL | BLOCKED

## Goal
<one sentence>

## Owned Files
- <path>

## Changed Files
- <path>: <why>

## Testbench
- Positive path:
- Failure class:
- Proof output:

## Commands Run
- ./scripts/final-verify.sh

## Validation Result
PASS | FAIL | BLOCKED

## Forbidden Surface Check
- secrets: no
- production: no
- deployment: no
- DNS: no
- billing/payment: no
- client/public messages: no

## Known Gaps
- <gap or none>

## Carrying Forward
<next concrete move>
```
