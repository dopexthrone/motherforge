# MotherForge

MotherForge is the current Rust kernel for Ada, the Motherlabs intent-to-system compiler.

It turns human intent and governance specs into validated runtime packs for coding-agent environments. The first milestone is not a TUI. The first milestone is a working compiler kernel: initialize, scaffold, compile, validate, emit, audit.

Motherlabs is the company and ecosystem. Ada is the compiler. Mother is the future local app and graph workbench.

## v0 command chain

```bash
cargo run -- init demo
cargo run -- new-pack software-factory
cargo run -- compile software-factory
cargo run -- validate software-factory
cargo run -- emit codex software-factory
cargo run -- self-pack
./scripts/final-verify.sh
```

## Product boundary

Generation is not success. Admission is success.

## Current implementation state

The imported Kimi implementation package lives under `intake/` and is not admitted until it passes the repository verification gates.

Start with:

- [Master Roadmap](docs/master-roadmap.md)
- [System Cookbook](docs/system-cookbook.md)
- [Automation Candidates](docs/automation-candidates.md)
- [Automation Spine](docs/automation-spine.md)
- [Intent Compiler](docs/intent-compiler.md)
- [Check-In Report Protocol](docs/check-in-report-protocol.md)
- [Alex Intent Constitution](memory/alex-intent-constitution.md)
- [Decision 001: Agent-Native Motherlabs](docs/decision-001-agent-native-motherlabs.md)
- [Headless Agent Interface](docs/headless-agent-interface.md)
- [Agent Economic Authority](docs/agent-economic-authority.md)
- [Public Instant-Value Surface](docs/public-instant-value-surface.md)
- [System Lineage](docs/system-lineage.md)
- [Operator Lanes](docs/operator-lanes.md)
- [Revenue Automation](docs/revenue-automation.md)
- [Admission Report](docs/admission-report.md)
