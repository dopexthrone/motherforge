# Structure Proposal Engine

## Purpose

The Structure Proposal Engine prevents useful system edges from becoming chat
residue or unreviewed scope creep.

It captures emerging structure, classifies it, routes it through explicit
decision, and promotes only validated artifacts.

## Grammar

```text
observation -> structural edge -> proposal -> decision -> promotion -> recompile -> validation -> audit
```

This engine does not grant live autonomy. It is local-first compiler machinery.

## Terms

Structural edge: a candidate implication discovered from intent, reports,
failures, tests, automations, docs, or emitted packs.

Structure proposal: the concrete change suggested by an edge.

Promotion decision: the accept, deny, defer, supersede, or promote decision.

Promotion event: evidence that an accepted proposal became a real system artifact.

## Lifecycle

```text
proposed -> accepted -> promoted
proposed -> denied
proposed -> deferred
accepted -> superseded
```

Accepted is not promoted.

Accepted means the structure belongs in the system.

Promoted means it became a schema, validator, test, skill, recipe, report,
emitter behavior, memory unit, automation candidate, or decision record.

## Required Evidence

Every structural edge records:

- source reference
- source role
- trust level
- observed pattern
- proposed structure
- affected system
- risk level
- evidence
- status

Every accepted proposal records:

- rationale
- promotion target
- validation gate
- required evidence
- recompile requirement

Every denied proposal records:

- denial reason

Every promotion decision records:

- decision reason
- deciding authority
- audit requirement
- evidence

Every promotion event records:

- promoted artifact
- validation report reference
- audit event reference
- evidence

## Safety

Untrusted or unknown edges cannot become law.

High-risk promotion targets require approval.

Promotion decisions require audit.

Generated structure is not successful until validation admits it.

## V0 Storage

Pack-local proposals live in:

```text
specs/<pack>/proposals.yaml
```

The compiler parses:

- `structural_edges`
- `structure_proposals`
- `promotion_decisions`
- `promotion_events`

## CLI Surface

The local v0 command shape is:

```bash
motherforge proposal list <pack>
motherforge proposal decide <pack> <proposal> --status accepted --reason "<reason>"
motherforge proposal decide <pack> <proposal> --status denied --reason "<reason>"
motherforge proposal promote <pack> <proposal> --artifact <path> --validation-report <ref> --audit-event <ref>
```

The commands mutate only `specs/<pack>/proposals.yaml` and write audit events.

Promotion requires an accepted decision first.

## Later Surface

Later work may add:

```bash
motherforge proposal ingest <pack> <source>
motherforge proposal recompile <pack>
```

Those are not part of the v0 executable slice.
