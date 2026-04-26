# Engine Adapters

## Overview

Engine adapters transform the `AgentSystemIR` into engine-specific output formats. Each adapter optimizes for its target engine's capabilities and conventions.

## Supported Engines

### Codex (OpenAI)

**Format:** JSON with function calling schema

**Features:**
- Structured function definitions for each skill
- Tool schemas for allowed tools
- System prompt with governance rules
- Deterministic output mode enabled

**Output:**
```json
{
  "system_prompt": "...",
  "tools": [...],
  "agents": [...],
  "governance": [...]
}
```

**Adapter:** `emitters::codex::CodexEmitter`

### Claude (Anthropic)

**Format:** Markdown with XML tags

**Features:**
- Rich system instructions in markdown
- Agent definitions with XML structure
- Tool descriptions with permission context
- Governance rules as instruction preamble

**Output:**
```markdown
# Agent System: <name>

## Purpose
...

## Agents
...

## Tools
...

## Governance
...
```

**Adapter:** `emitters::claude::ClaudeEmitter`

### Kimi (Moonshot)

**Format:** JSON with Moonshot-specific extensions

**Features:**
- Optimized context window usage
- Kimi-native tool definitions
- Chinese/English bilingual support
- Structured skill definitions

**Output:**
```json
{
  "system": "...",
  "agents": [...],
  "skills": [...],
  "tools": [...]
}
```

**Adapter:** `emitters::kimi::KimiEmitter`

### Cursor (IDE)

**Format:** Markdown with Cursor-specific rules

**Features:**
- `.cursorrules` compatible output
- IDE-integrated agent hints
- File-level governance annotations

**Output:**
```markdown
# Cursor Rules

## Agent: <name>
- Role: ...
- Allowed: ...
- Forbidden: ...
```

**Adapter:** `emitters::cursor::CursorEmitter`

### Generic

**Format:** YAML — engine-agnostic

**Features:**
- Complete IR export
- Human-readable YAML
- Suitable for manual editing or custom adapters

**Output:**
```yaml
system:
  name: ...
agents:
  - name: ...
skills:
  - name: ...
```

**Adapter:** `emitters::generic::GenericEmitter`

## Adapter Interface

All adapters implement the `Emitter` trait:

```rust
pub trait Emitter {
    fn emit(&self, ir: &AgentSystemIR, pack: &Pack) -> Result<Vec<GeneratedFile>>;
}
```

The `emit` method receives the compiled IR and pack metadata, returning a vector of files to write.

## Adding a New Adapter

1. Create `src/emitters/<engine>.rs`
2. Implement the `Emitter` trait
3. Register in `src/emitters/mod.rs`
4. Add engine variant to `EngineTarget` enum
5. Add CLI support for the new engine
6. Write tests in `tests/emit_<engine>.rs`
7. Update documentation

## Compatibility Matrix

| Feature | Codex | Claude | Kimi | Cursor | Generic |
|---------|-------|--------|------|--------|---------|
| Tools | Yes | Yes | Yes | Partial | Yes |
| Governance | Yes | Yes | Yes | Yes | Yes |
| Skills | Yes | Yes | Yes | Yes | Yes |
| Context | Partial | Yes | Partial | No | Yes |
| Audit | Yes | Yes | Yes | Yes | Yes |
