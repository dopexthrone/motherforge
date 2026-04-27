# Architecture Memory

MotherForge v0 is a local-first Rust compiler kernel.

MotherForge is one component inside the Motherlabs ecosystem. It must not be
drawn or reasoned about as the whole ecosystem.

The load-bearing flow is:

```text
domain -> IR -> compiler -> validators -> emitters -> reports -> audit
```

Hard boundaries:

- domain types do not depend on TUI
- compiler does not depend on TUI
- validators do not mutate source specs
- emitters do not define core semantics
- engine-specific concepts must not leak into core IR
- generated artifacts must pass validation before admission

TUI is an inspector over the kernel, not the kernel.

The control-room graph is an inspector over the ecosystem. It is not
MotherForge, not Motherlabs, and not the internal operating system.
