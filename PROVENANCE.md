# Provenance

status: public_source_available
owner: Alex Roze / Motherlabs
canonical_repo: dopexthrone/motherforge
first_public_release: 2026-06-28

## Origin

MotherForge comes from the Ada / Motherlabs intent-to-system compiler line.

It records the compiler-kernel claim:

```text
agent systems should be compiled into bounded runtime packs
before they are executed.
```

## Public Boundary

The public repository contains source code, docs, tests, skills, and admitted
reports. It does not publish private runtime state, credentials, untracked local
notes, or private operator archives.

`intake/` is candidate material. It is not canonical until the repository gates
admit it.

## Relationship To The Spine

```text
context-world-model:
  owns: thesis_and_training_prototype
mc-v2:
  owns: semantic_compiler_harness
motherforge:
  owns: governed_runtime_pack_kernel
alex-station:
  owns: local_interface_and_QRPT_surface
```

## Rights

All rights are retained by Alex Roze / Motherlabs unless a separate written
license says otherwise.
