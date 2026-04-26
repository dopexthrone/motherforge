# Security Model

## Threat Model

MotherForge is designed to compile agent systems that may run with significant autonomy. The security model addresses these threats:

1. **Over-permissioned agents** — Agents granted more access than needed
2. **Missing constraints** — Agents without defined boundaries
3. **Privilege escalation** — Agents escalating beyond their role
4. **Unauthorized actions** — Agents performing prohibited operations
5. **Audit gaps** — Operations not being logged

## Defense Layers

### Layer 1: Declarative Constraints

All agent capabilities are constrained at the specification level. The spec is the source of truth:

- `forbidden_actions` is **required** for every agent
- `forbidden_tools` defaults to all tools not in `allowed_tools`
- Tool policies are deny-by-default

### Layer 2: Tool Permission Matrix

Tools are classified by risk:

| Level | Tools | Default | Approval |
|-------|-------|---------|----------|
| Safe | read | Allowed | No |
| Caution | write, browser | Conditional | Yes |
| Dangerous | shell, network, delete | Denied | Yes |
| Critical | secret, payment, deploy | Denied | Yes + audit |

### Layer 3: Governance Enforcement

Governance rules enforce organization-wide policies:

| Enforcement | Behavior |
|-------------|----------|
| Advisory | Log only, non-blocking |
| Warn | Warning message, allows proceed |
| Block | Prevents the operation |
| Escalate | Routes to human reviewer |

### Layer 4: Verification Rules

Automated checks catch security issues at compile time:

- Every agent has forbidden_actions (Error severity)
- Shell access requires explicit approval (Error severity)
- No secrets in plain text (Critical severity)
- All governance rules must be satisfiable (Error severity)

### Layer 5: Audit Trail

Every operation is logged:

```json
{
  "timestamp": "2024-01-01T00:00:00Z",
  "operation": "compile",
  "actor": "user",
  "pack": "my-pack",
  "input_hash": "sha256...",
  "output_hash": "sha256...",
  "status": "success",
  "message": "compiled successfully"
}
```

## Risk Levels

System risk level determines validation strictness:

| Risk | Forbidden Actions | Tool Approval | Governance |
|------|-------------------|---------------|------------|
| Low | Required | Minimal | Advisory |
| Medium | Required + justified | Most tools | Warn/Block |
| High | Required + comprehensive | All except read | Block |
| Critical | Required + exhaustive | All | Block + Escalate |

## Agent Isolation

Agents are isolated by:

1. **Memory policy** — Each agent has its own memory scope
2. **Tool boundaries** — Agents can only use their allowed tools
3. **Forbidden actions** — Explicitly listed prohibited behaviors
4. **Escalation rules** — Clear escalation paths for edge cases

## Compliance

For enterprise deployments:

1. All governance rules must have `rationale` documented
2. All tool permission changes require audit logging
3. Critical-risk systems require human approval for compilation
4. Validation findings must be resolved or explicitly accepted
5. Audit logs are append-only and tamper-evident
