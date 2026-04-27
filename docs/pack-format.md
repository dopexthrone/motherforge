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
- semantic authority interface
- structure proposal engine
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

## Semantic Authority Interface

Semantic authority is the human-level source of direction.

The human does not need to write technical task specs. The pack must preserve
compressed intent through excavation, action routing, validation, reporting, and
promotion.

Every semantic authority interface must define:

- semantic intents
- excavated meanings
- action graphs

Every semantic intent must define:

- raw intent
- source
- semantic authority
- desired outcome
- authority boundary
- ambiguity level
- confidence

Every excavated meaning must define:

- referenced intent
- inferred meaning
- assumptions
- non-goals
- semantic questions
- confidence
- promotion target

Every action graph must define:

- referenced meaning
- action nodes
- stop condition
- report contract

Every action node must define:

- action
- skill route
- authority class
- approval requirement
- audit requirement
- validation gate
- required evidence
- promotion target

High-risk action nodes require approval and audit. Low-confidence inferred
meaning cannot become law.

## Structure Proposal Engine

The structure proposal engine captures edges before they become lost residue or
unreviewed scope creep.

Every proposal engine surface must define:

- structural edges
- structure proposals
- promotion decisions
- promotion events

Every structural edge must define:

- source reference
- source role
- trust level
- edge type
- observed pattern
- proposed structure
- affected system
- risk level
- value
- evidence
- status

Every accepted proposal must define:

- rationale
- promotion target
- validation gate
- required evidence
- recompile requirement

Every denied proposal must define a denial reason.

Every promotion decision must define:

- decided by
- reason
- audit requirement
- evidence

Every promotion event must define:

- promoted artifact
- validation report reference
- audit event reference
- evidence

Accepted is not promoted. Only validated artifacts become promoted structure.

The local CLI surface for proposal lifecycle is:

```bash
motherforge proposal list <pack>
motherforge proposal decide <pack> <proposal> --status accepted --reason "<reason>"
motherforge proposal promote <pack> <proposal> --artifact <path> --validation-report <ref> --audit-event <ref>
```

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
