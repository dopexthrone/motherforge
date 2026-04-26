# Pack Format

A generated pack must contain:

- manifest
- runtime instructions
- governance rules
- verification rules
- permission policy
- agent economic authority policy
- testbench
- memory units
- integrity report

Every generated artifact must include a generated notice.

## Tool Policy

Every tool policy must define:

- tool name
- tool kind
- allowed/denied state
- permission level
- scope
- human approval requirement
- audit requirement
- network access
- filesystem access
- rationale
- denial message

High-risk permissions without scope must be rejected.

## Testbench

Every executable pack must define at least one testbench.

Every testbench must define:

- name
- target
- positive fixtures
- negative fixtures
- replay cases
- permission gates
- performance gates
- proof contract
- external check requirement

A testbench must not allow agent self-report to count as proof.

## Memory Units

Memory units classify durable context before it can be recalled, forgotten, or promoted.

Every memory unit must define:

- name
- memory type
- source role
- trust level
- source reference
- recall trigger
- forget policy
- promotion target
- status

Memory types are:

- working
- episodic
- semantic
- procedural
- entity

Memory is not deleted by default. It is demoted, archived, superseded, or rejected.

## Agent Economic Authority Policy

Economic authority is a policy surface, not a payment integration.

Every authority policy must define:

- action type
- allowed/denied state
- spend limit
- merchant or counterparty trust level
- scope
- human approval requirement
- audit requirement
- denial message
- failure behavior
- dispute evidence
- review cadence

Allowed economic authority must be approval-gated, audited, scoped, reviewed,
and limited. Denied policies may document future boundaries without granting
live authority.
