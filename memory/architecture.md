# Architecture Memory

MotherForge v0 is a local-first Rust compiler kernel.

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
