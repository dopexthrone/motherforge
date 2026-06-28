# MotherForge

MotherForge is the Rust kernel for compiling governed agent-system specs into validated runtime packs.

It is part of the Motherlabs spine:

- `context-world-model` defines context as world-model state.
- `mc-v2` compiles intent through semantic source into typed artifacts.
- `motherforge` turns governed specs into runtime packs.
- `alex-station` provides the QRPT interface and prompt-tree proof surface.

## Abstract

Generation is not success. Admission is success.

MotherForge receives human intent and governance specs, normalizes them into compiler IR, validates the IR against authority and completeness rules, emits runtime-specific packs, and writes audit records. The goal is not to make agents more theatrical. The goal is to make agent systems inspectable, bounded, replayable, and promotable only when they pass explicit gates.

## Kernel Graph

```mermaid
flowchart TD
  A[Intent or pack spec] --> B[IR parser]
  B --> C[Normalizer]
  C --> D[Validators]
  D --> E{Admission}
  E -->|pass| F[Runtime pack]
  E -->|fail| G[Report and residue]
  F --> H[Codex emitter]
  F --> I[Claude emitter]
  F --> J[Cursor emitter]
  F --> K[MCP emitter]
  F --> L[Audit ledger]
```

## v0 Command Chain

```bash
cargo run -- init demo
cargo run -- new-pack software-factory
cargo run -- compile software-factory
cargo run -- validate software-factory
cargo run -- emit codex software-factory
cargo run -- self-pack
./scripts/final-verify.sh
```

## What The Kernel Owns

```yaml
motherforge:
  owns:
    - pack_initialization
    - semantic_ir_normalization
    - governance_validation
    - runtime_pack_emission
    - audit_report_generation
  blocks:
    - hidden_external_action
    - unbounded_tool_authority
    - private_context_leakage
    - self-judged_success
```

## Repository Map

- `src/domain/`: canonical concepts.
- `src/ir/`: normalized compiler shape.
- `src/compiler/`: deterministic transformation.
- `src/validators/`: admission gates.
- `src/emitters/`: runtime-specific outputs.
- `src/audit/`: evidence records.
- `docs/`: public architecture and operating notes.
- `skills/`: agent-operable workflow instructions.
- `reports/`: task and intensive-run reports.
- `intake/`: imported candidate implementation material, not authoritative truth until admitted.

## Public Boundary

This repository is public so builders can inspect the architecture and code path.

It does not grant permission to commercialize, repackage, train on, or present the work as your own. It also does not publish private runtime state, credentials, or untracked local notes.

## Start Points

- [Architecture](docs/ARCHITECTURE.md)
- [Master Roadmap](docs/master-roadmap.md)
- [System Cookbook](docs/system-cookbook.md)
- [Intent Compiler](docs/intent-compiler.md)
- [Check-In Report Protocol](docs/check-in-report-protocol.md)
- [System Lineage](docs/system-lineage.md)
- [Admission Report](docs/admission-report.md)

## License

Source-available, all rights reserved. See `LICENSE`, `NOTICE`, and `PROVENANCE.md`.

The code and writing are public for reading, inspection, citation, and non-commercial evaluation. Commercial use, redistribution, model training on the contents, hosted-service reuse, and relicensing require written permission from Alex Roze / Motherlabs.
