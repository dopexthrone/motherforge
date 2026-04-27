# MotherForge TUI Idea Sketches

Status: concept sketches for later implementation.

These are not final screens. They are taste probes.

The goal is to find visual artifacts that feel native to MotherForge:
compiler, graph, evidence, gates, local machine, and semantic authority.

## 1. Compiler Cockpit

Purpose: show the current pack moving through compile, validate, emit, and audit.

Feel: local machine, proof bench, quiet cockpit.

```text
⬥ MotherForge / pack: motherlabs-website-departments

◇ intent ─── ◈ compile ─── ⊢ validate ─── ◆ admit ─── ▤ audit

state       ◆ PACK_ADMITTED
proof       source ┄ specs ── validation-report ━━ audit
pressure    validators ▊▊▊▊▊▊▊▊  100%
next        ⇢ emit claude

recent
  00:14:02  ⊨ governance preserved
  00:14:02  ⊨ tool policy scoped
  00:14:03  ◆ pack admitted
```

What is good:

- the gate strip is the spine
- proof is physical, not prose
- next action is a route, not a button

What to avoid:

- progress bars pretending to know unknown work
- too many panels
- celebratory success language

## 2. System Cartography

Purpose: inspect Motherlabs/MotherForge/OpenClaw/runtime boundaries as a map.

Feel: star map plus subway control diagram.

```text
                         ⌁ external signal
                              ┄┄┄┄

      ⬥ Motherlabs ━━━━━ ⬥ Internal OS ━━━━━ ⬥ MotherForge
            │                    │                    │
            │                    │                    ├── ◆ pack
            │                    │                    ├── ⊢ validator
            │                    │                    └── ▤ report
            │                    │
            │                    └── ⬥ OpenClaw
            │                         ◌ delivery stale
            │
            └── ⬥ Mother / workbench
                 ⇢ inspector only
```

What is good:

- hard authority edges are physically heavier
- weak external context is visibly weaker
- stale nodes are visible without shouting

What to avoid:

- force-layout randomness as the default
- every node glowing
- graph without coverage evidence

## 3. Tool Valve Board

Purpose: make permissions legible before an agent acts.

Feel: reactor valve panel.

```text
TOOLS

⊢ shell       local only      audit required      scope: repo commands
⊙ write       scoped          audit required      scope: docs/, src/
⊣ deploy      denied          approval required   denial: no v0 deploy
⊣ payment     denied          approval required   denial: no spend
⊣ email       denied          approval required   denial: no outreach

pressure
  high-risk open valves       ░░░░░░░░  0
  audited local actions       ▊▊▊▊▊▊░░  6
```

What is good:

- tools feel like controlled channels, not app buttons
- denial is first-class and calm
- high-risk authority is visible as pressure

What to avoid:

- colorful permission badges
- icons that imply action is available when it is denied
- hiding denial messages in prose

## 4. Memory Cell Table

Purpose: show classified context as living cells with trust and promotion state.

Feel: lab tray, not notes app.

```text
MEMORY CELLS

⊕ semantic   evidence   compiler work       ⇢ validator fixture
⊕ procedural instruction branch safety      ⇢ skill route
◌ episodic   stale      old TUI rules       ⇢ taste seed
⊗ residue    rejected   fake splash claim   ⊣ no promotion

thread
  old doc ···· taste
  graph work ┄ evidence
  repo law ━━━ authority
```

What is good:

- context is classified before use
- stale and rejected memory stay visible
- promotion is a route, not an assumption

What to avoid:

- dumping notes into the TUI
- treating memory as always true
- hiding source role and trust

## 5. Audit Ledger Strip

Purpose: show proof history in a compact scrollable form.

Feel: legal exhibit plus machine log.

```text
AUDIT

00:13:58  ▤ compile-report.yaml        ⊨ schema-backed
00:14:02  ▤ validation-report.yaml     ◆ PACK_ADMITTED
00:14:05  ▤ emit-codex-report.yaml     ⊨ governance preserved
00:14:09  ▤ graph-export               ◉ stale warning: OpenClaw health

seal
  source ┄ specs ── reports ━━ audit
```

What is good:

- proof is chronological
- admitted state is visually sealed
- stale warnings sit beside proof instead of replacing it

What to avoid:

- long prose summaries
- green/red domination
- “success” without artifact path

## 6. Signal Radar

Purpose: show external inputs, research, podcasts, docs, and weak context before
they become memory or proposals.

Feel: listening post, not content feed.

```text
SIGNALS

⌁ Ratatui Canvas        ┄┄┄┄  candidate: octant map marker
⌁ Unicode 1FB00         ┄┄┄┄  candidate: sextant terrain
⌁ Kitty graphics        ╍╍╍╍  optional high-fidelity layer
⌁ old TUI doc           ····  taste residue

scan
  ◐ source
  ◓ classify
  ◑ propose
  ◒ hold
```

What is good:

- external context stays weak until promoted
- hidden artifacts can be explored without becoming law
- signal scanning has its own visual language

What to avoid:

- research feed as content stream
- promoting external novelty because it looks cool
- terminal images as default dependency

## 7. Rejection Graveyard

Purpose: train the system's taste by showing what was deliberately rejected.

Feel: quiet morgue for bad UI patterns.

```text
REJECTED ARTIFACTS

⊣ emoji status             reason: inconsistent terminal tone
⊣ neon gradients           reason: generic AI dashboard
⊣ brand mark every line    reason: identity louder than state
⊣ fake test count          reason: claim without live evidence
⊣ all panels boxed         reason: dashboard chrome
⊣ animated everything      reason: motion loses meaning
```

What is good:

- bad taste becomes reusable negative data
- future agents get a stop sign
- rejection is calmer than critique prose

What to avoid:

- making the graveyard too funny or too mean
- storing personal preference as universal law
- rejecting useful artifacts because first usage was weak

## Hidden Artifact Families To Prototype

### Cartography

Artifacts:

- anchor
- orbit
- corridor
- region
- depth band
- dead zone
- coverage grid
- minimap

Best for:

- graph surface
- system topology
- corpus coverage
- pack dependency maps

### Seals

Artifacts:

- generated loose mark
- validated seal
- admitted seal
- rejected seal
- stale seal
- superseded seal

Best for:

- compile surface
- audit surface
- emitted pack status

### Valves

Artifacts:

- allowed valve
- denied valve
- scoped valve
- leaking valve
- approval-gated valve
- audited valve

Best for:

- tool surface
- economic authority
- high-risk permission review

### Cells

Artifacts:

- memory cell
- quarantined cell
- promoted cell
- stale cell
- residue cell
- contradiction cell

Best for:

- memory surface
- context graph
- source classification

### Micrographics

Artifacts:

- braille plot
- quadrant map
- sextant terrain
- octant density field
- inline sparkline
- mono heat strip

Best for:

- pressure
- coverage
- drift
- corpus shape
- validator density

### Image Layer

Artifacts:

- terminal image preview
- map snapshot
- visual diff thumbnail
- corpus thumbnail

Best for:

- optional high-fidelity terminals
- not core v0 TUI

## Best First Build

Build an artifact preview command later:

```text
motherforge artifacts preview
```

It should render:

- admitted vocabulary
- rejected vocabulary
- one compile strip
- one tool valve board
- one memory cell table
- one audit ledger strip

No live mutation. No network. No terminal image dependency.
