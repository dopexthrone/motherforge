# Architecture

MotherForge v0 proves a compiler kernel, not a full platform.

## Kernel

The kernel compiles agent-system specs into runtime packs and admits only validated packs.

## Interface Priority

Build every layer in this order:

1. Agent-readable contract.
2. CLI command.
3. Human-readable summary.
4. TUI/workbench inspection.
5. Public website preview.

Agents are primary operational users. The visual workbench must not become the source of truth.

## Boundaries

- Domain owns canonical concepts.
- IR owns normalized compiler shape.
- Compiler owns deterministic transformation.
- Validators own admission decisions.
- Emitters own runtime-specific artifacts.
- Reports own human-readable proof.
- Audit owns append-only evidence.
- TUI observes the kernel after the kernel works.
- Headless reports expose kernel truth to agents.
- Public markdown previews explain kernel value before admission.

## Forbidden in v0

- network
- external LLM calls
- database
- Electron
- cloud auth
- marketplace
- live agent orchestration

## Naming Boundary

- Ada is the compiler product.
- MotherForge is the current kernel repo.
- Mother is the future local workbench.
- Motherlabs is the company and ecosystem.
