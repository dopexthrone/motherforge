# Headless Agent Economy Brief

## Status

Research brief created on 2026-04-26.

This is evidence and strategy input, not product law. Product law must be promoted through decisions, specs, validators, and tests.

## Core Finding

The web is splitting into two surfaces:

- human-facing websites
- agent-facing operating surfaces

The important shift is not "AI chat on websites." The important shift is that products are becoming typed affordances for agents: schemas, tools, permissions, reports, policies, events, and audit trails.

## Market Pattern

Agent-first products are moving toward background execution, reviewable work, isolated environments, and durable state.

Relevant patterns:

- coding agents that create branches and pull requests
- background agents with isolated execution
- issue/PR-triggered automation
- durable agent execution
- traces, guardrails, handoffs, and checkpoints
- agent-readable commerce catalogs and policies
- machine-readable docs, markdown mirrors, and `llms.txt`

Motherlabs should copy the compiler-shaped part:

- typed specs
- explicit permissions
- context classification
- validators
- traces
- admission reports
- runtime-specific emitters
- agent-readable outputs

Motherlabs should avoid the platform-shaped trap:

- live orchestrator too early
- fake autonomy
- browser-only automation
- payments before authority
- public prompts pretending to be verified systems

## Architecture Pattern

The stable architecture shape is:

```text
spec/schema -> compile -> validate -> emit -> event log -> audit report
```

Ada/MotherForge should build a contract spine:

- `PackSpec.schema.json`
- `IR.schema.json`
- `PermissionPolicy.schema.json`
- `Event.schema.json`
- `AdmissionReport.schema.json`
- validator fixtures proving emitters preserve governance

MCP should be treated as an edge adapter, not the source of Motherlabs semantics.

## Economic Pattern

Agentic commerce is becoming:

```text
intent + identity + authority + audit
```

The non-obvious economic primitive is delegated authority. Whoever proves what the human authorized controls trust, liability, fraud routing, and margin.

Motherlabs should not become a payments company.

Motherlabs should become the governance/compiler layer for agent economic authority.

## Payment Stance

No agent may spend, subscribe, refund, renew, message, bill, or change live commerce without compiled authority and audit evidence.

Payments remain an edge policy domain, not v0 core execution.

The valuable product artifact is an `Agent Economic Authority` spec:

- allowed action
- spend limit
- merchant trust level
- human approval rule
- audit record
- failure behavior
- dispute evidence
- denial message

Later emitters may translate that spec into Stripe, PayPal, card wallet, AP2, ACP, x402, or other rail-specific integrations.

## Political And Governance Pattern

The political problem is not only regulation. It is control over the agent gateway.

Risks:

- platform capture by agent interfaces, wallets, app stores, and payment networks
- liability ambiguity when agents act incorrectly
- fraud expansion through fake storefronts, poisoned pages, spoofed merchants, and prompt injection
- small businesses losing customer ownership if they are not agent-readable
- compliance exposure around payments, subscriptions, refunds, privacy, marketing, and deceptive AI claims

Motherlabs should encode these as governance defaults:

- no outward action without approval
- no economic action without authority pack
- no source becomes law without role and trust level
- no executor handoff without validation
- no public claim without evidence
- no live integration before policy and audit exist

## Motherlabs Opportunity

The wedge is not "we run agents."

The wedge is:

```text
we compile safe, useful work for agents before they act
```

First productizable offers:

- Agent-Ready Business Pack
- Founder Operating Layer
- Headless Website Readiness Audit
- Agent Economic Authority Pack
- Codex/Claude Executor Pack
- Proof/Audit Pack for agentic companies

## Sources To Track

Primary:

- OpenAI Codex and Agents SDK
- Anthropic Claude Code, subagents, hooks, Agent SDK
- GitHub Copilot coding agent
- Cursor Background Agents
- Replit Agent
- Cloudflare Agents
- MCP specification
- AG-UI
- Shopify agentic commerce, Storefront MCP, UCP
- Vercel agent readability and `llms.txt`
- Stripe/OpenAI Agentic Commerce Protocol
- Google AP2 and UCP
- Visa Trusted Agent Protocol
- Mastercard Agent Pay
- PayPal agentic commerce
- Coinbase x402

## Decision Pressure

Do now:

- build agent-readable reports
- build schemas
- build approval and authority specs
- keep public website output as draft
- make Motherlabs public site agent-readable

Do later:

- live payments
- autonomous commerce
- marketplace
- cloud execution
- browser-based operator loops

## Next MotherForge Build Target

Implement schema-backed headless reports:

```text
compile-report
validation-report
emission-report
audit-event
next-action-report
authority-policy
```

The next command should be:

```bash
motherforge next-action <pack>
```

It should output one machine-readable next action with approval requirement, evidence, and stop condition.

