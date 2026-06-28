# Architecture

MotherForge compiles governed agent-system specs into runtime packs.

## Kernel

```yaml
kernel:
  input: intent_or_pack_spec
  normalized_form: semantic_ir
  gate: validators
  output: runtime_pack
  proof: audit_report
```

## Compile Graph

```mermaid
flowchart TD
  A[Pack spec] --> B[Domain parser]
  B --> C[IR normalizer]
  C --> D[Completeness validator]
  C --> E[Security validator]
  C --> F[Structural validator]
  C --> G[Engine compatibility validator]
  D --> H{Admission}
  E --> H
  F --> H
  G --> H
  H -->|pass| I[Runtime pack]
  H -->|fail| J[Validation report]
  I --> K[Emitter]
  K --> L[Target runtime files]
  L --> M[Audit ledger]
```

## Layer Ownership

```yaml
domain:
  owns: canonical_concepts
ir:
  owns: normalized_shape
compiler:
  owns: deterministic_transform
validators:
  owns: admission_decisions
emitters:
  owns: runtime_specific_outputs
reports:
  owns: human_readable_proof
audit:
  owns: evidence_records
tui:
  owns: inspection_only
```

## Admission Rule

```text
generated output is not accepted output
until validators admit it
and the audit layer records the evidence.
```

## Runtime Pack Shape

```yaml
runtime_pack:
  manifest:
    function: entrypoint_and_inventory
  agents:
    function: bounded_roles
  tools:
    function: permission_contracts
  memory:
    function: scoped_recall_and_forget_policy
  governance:
    function: stop_conditions_and_human_gates
  tests:
    function: promotion_checks
  report:
    function: human_and_agent_inspection
```

## v0 Forbidden Surface

MotherForge v0 does not own live execution authority.

Blocked until separately authorized:

- deployment
- DNS
- billing
- payment
- email or outreach
- credential access
- production mutation
- hidden external actions
