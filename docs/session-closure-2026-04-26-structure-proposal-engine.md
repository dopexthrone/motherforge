# Session Closure: Structure Proposal Engine

Date: 2026-04-26

Branch: `codex/motherforge-skill-governance`

Status: PASS

## Goal

Close the momentum-loss gap by turning emerging system edges into explicit
proposal, decision, promotion, validation, and audit machinery.

## What Changed

MotherForge now has a first-class structure proposal lifecycle:

```text
observation -> structural edge -> proposal -> decision -> promotion -> recompile -> validation -> audit
```

The implementation adds:

- `StructuralEdge`
- `StructureProposal`
- `PromotionDecision`
- `PromotionEvent`
- parsing from `specs/<pack>/proposals.yaml`
- deterministic normalization
- schema output
- compile report counts
- scaffolded `proposals.yaml`
- validators for weak edges, weak accepted proposals, denied proposals without reasons, unaudited decisions, and high-risk promotions without approval
- `next-action` sequencing for unresolved accepted proposals
- CLI commands for listing, deciding, and promoting proposal lifecycle records

## CLI Surface

```bash
motherforge proposal list <pack>
motherforge proposal decide <pack> <proposal> --status accepted --reason "<reason>"
motherforge proposal decide <pack> <proposal> --status denied --reason "<reason>"
motherforge proposal promote <pack> <proposal> --artifact <path> --validation-report <ref> --audit-event <ref>
```

The proposal commands mutate only:

```text
specs/<pack>/proposals.yaml
```

They also write audit events.

## Testbench

Positive path:

- default pack includes proposal lifecycle records
- proposal schema appears in `motherforge schema`
- `next-action` detects accepted proposals missing promotion evidence
- proposal CLI can list, decide, and promote records

Failure classes:

- structural edge without evidence
- accepted proposal without promotion target, validation gate, or evidence
- denied proposal without denial reason
- promotion decision without audit
- high-risk promotion without approval
- promotion attempted before an accepted decision

Proof output:

- `tests/proposal.rs`
- `tests/next_action.rs`
- `tests/validate_pack.rs`
- `tests/schema.rs`
- `tests/compile_pack.rs`

## Commands Run

```bash
cargo fmt
cargo test
cargo test --test next_action
cargo test --test proposal
./scripts/final-verify.sh
```

## Validation Result

PASS.

The latest completed full verification ended with:

```text
FINAL_VERIFY_PASS
```

## Forbidden Surface Check

- secrets: no
- production: no
- deployment: no
- DNS: no
- billing/payment: no
- client/public messages: no
- network: no
- external LLM calls: no

## Known Gaps

- Proposal ingestion from reports, failure ledger, and automation outputs is not implemented yet.
- Proposal recompilation is still expressed through validation and next-action sequencing, not a dedicated `proposal recompile` command.
- The current worktree contains adjacent dirty files from other slices; this closure report only claims the structure proposal engine work.

## Carrying Forward

The next slice is:

```text
proposal ingest -> mine reports/failures/next-action output into structural edges
```

That turns observation capture from manual YAML into a governed local compiler function.
