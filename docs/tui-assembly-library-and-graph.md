# Mother UI Artifact Atlas

Status: taste excavation and assembly-library seed.

## What This Is

This is not a rulebook.

This is the first artifact atlas for a Motherlabs interface library: symbols,
motion pieces, terminal textures, graph marks, status lights, panels, and
composable display bricks.

The companion data seed is:

```text
docs/visual-vocabulary.yaml
```

That file is the tighter taste engine: admitted artifacts, rejected artifacts,
and use-case families that future code can validate.

The old TUI document had the right instinct: visible things should carry
meaning. But the taste was not sharp enough. It felt too fixed, too cute in
places, too dashboard-like, and too tied to a specific mission-control screen.

The better direction is:

```text
quiet instrument
spatial map
reactor board
compiler cockpit
evidence surface
```

Not:

```text
generic AI terminal
neon sci-fi dashboard
crypto command center
busy devops monitor
decorative glyph theme
```

## Taste Hypothesis

Alex's taste, inferred from repo memory and prior graph work:

- minimal chrome
- graph first
- strong spatial orientation
- tactical map feel
- precise symbols
- muted premium palette
- dense but calm information
- proof/evidence visible without shouting
- hierarchy stronger than ornament
- motion that helps cognition, not spectacle

The interface should feel like something used to operate a serious local machine,
not like a product demo trying to impress strangers.

## Taste Engine

The library should not expose every interesting terminal symbol.

It should expose a small admitted set and a stronger rejected set.

Good taste here means:

- the mark has a job
- the job is visible without explanation
- the mark survives terminal fallback
- motion points to change
- color never carries truth alone
- identity marks are rare
- proof state outranks brand state
- the graph remains navigable

Bad taste here means:

- decorative glyphs
- neon or candy colors
- fake sci-fi names
- boxes around everything
- animation everywhere
- brand mark on every line
- revenue or test claims without evidence
- status language that sounds like a product demo

## Reference Surfaces

Use these as structural reference, not visual copying:

- reactor operating board: valves, gauges, lights, pressure
- aviation instrument panel: state is compact, legible, trusted
- subway control map: routes and stations, not decoration
- circuit diagram: flows, gates, junctions, current
- star map: anchors, orbits, clusters, depth
- lab oscilloscope: signal, drift, pulse, measurement
- UNIX terminal lineage: box drawing, block elements, braille plots
- OpenAI-style restraint: low ornament, strong typography, quiet confidence

## Core Artifact Families

### 1. Points

Single-cell marks. Best for node identity, state, and inline status.

```text
·  small point
∙  measured point
•  solid point
○  open point
●  live point
◌  queued point
◉  warming point
⊙  focused point
⊚  inspected point
```

Taste note: circles feel calmer than emoji-like symbols. Use them for health,
presence, and focus.

### 2. Diamonds

Mother identity marks. Keep them, but make them rarer.

```text
◇  open / unresolved / possible
◈  active / selected / compiling
◆  sealed / admitted / decided
⬥  anchor / major node
⬦  alternate anchor
⋄  small inline diamond
```

Taste note: diamonds should be identity and topology marks, not everywhere.
Overuse makes the interface feel branded instead of useful.

### 3. Gates

Symbols for admission, blocking, and authority.

```text
⊢  admits
⊣  closes
⊨  satisfies
⊬  does not admit
⊘  denied / not applicable
⊕  added evidence
⊖  removed / rejected
⊗  conflict / contradiction
⊙  inspected / held in focus
```

Taste note: these feel more compiler-native than checkmark spam.

### 4. Flow

Symbols for process direction and transformation.

```text
→  next
⟶  long transformation
⇢  soft route
↻  retry / loop
↺  rewind / re-evaluate
↯  rupture / failure edge
∴  conclusion
∵  cause
≡  equivalent
≈  approximate
Δ  changed
```

Taste note: arrows should explain topology. Do not animate every edge.

### 5. Bars And Density

Terminal-native materials for pressure, progress, coverage, and confidence.

```text
▁▂▃▄▅▆▇█  sparkline
░▒▓█        density
▏▎▍▌▋▊▉█  subcell progress
⡀⡄⡆⡇⣇⣧⣷⣿  braille density
```

Taste note: use these as measurement surfaces, not decoration.

### 6. Frames

Structural containers. Use fewer than the old doc.

```text
┌ ┐ └ ┘ │ ─   normal instrument frame
╭ ╮ ╰ ╯ │ ─   soft inspection frame
┏ ┓ ┗ ┛ ┃ ━   hard alarm frame
╔ ╗ ╚ ╝ ║ ═   rare major boundary
╴ ╶ ╵ ╷       partial connectors
┄ ┆ ┈ ┊       ghost routes / provisional edges
```

Taste note: too many boxes makes it a dashboard. Most surfaces should be
unframed, with only selected objects framed.

### 7. Graph Nodes

Node shape should say what kind of thing it is.

```text
●  live system
⬥  anchor system
◇  unresolved intent
◆  admitted artifact
⊙  inspected node
⊗  contradiction
⊢  validator gate
⊕  memory/evidence added
▣  pack / bundle
▤  report / document
⌁  signal / external source
```

Taste note: the graph should feel mapped, not sprinkled. Shapes need spatial
discipline.

### 8. Edge Textures

Edges are not all the same.

```text
────  stable dependency
┄┄┄┄  hypothesis / proposed route
╍╍╍╍  weak evidence
━━━━  hard authority boundary
····  taste / low-trust context
→     execution flow
⇢     recommendation
↯     failure edge
```

Taste note: edge texture may matter more than color. It survives poor terminals
and helps cognition.

### 9. Motion Pieces

Animation should be small, sparse, and meaningful.

#### Pulse

For alive / heartbeat / active watcher.

```text
○ ◌ ● ◌
```

#### Compile

For transformation.

```text
◇ ◈ ◆ ◈
```

#### Scan

For search / indexing.

```text
◐ ◓ ◑ ◒
```

#### Gate

For validation.

```text
⊙ ⊢ ⊨ ◆
```

#### Conflict

For contradiction under inspection.

```text
⊗ ⊙ ⊗
```

#### Flow

For route traversal.

```text
· · • · ·
```

Taste note: motion should guide the eye to what changed. Constant animation
cheapens the surface.

## Palette Direction

The old palette is close but too fixed.

Better palette families:

### Graphite

```text
background: near-black graphite, not pure black
surface: charcoal
line: low-contrast grey
text: warm off-white
```

### Instrument Blue

```text
blue-grey, not electric blue
used for focus, selected route, system identity
```

### Signal Amber

```text
muted amber
used for pending, warning, pressure
```

### Admission Green

```text
desaturated green
used only when evidence passes
```

### Rejection Red

```text
oxide red
used for blocked, rejected, contradiction
```

### Evidence Cyan

```text
soft cyan
used for provenance, receipts, trace
```

Taste note: no candy colors. No neon. No rainbow status system. The palette
should feel mineral, cooled metal, signal lamps.

## Artifact Bricks

These are the library pieces worth building.

### Status Lamp

```text
● admitted
◉ warning
○ missing
⊗ contradiction
```

Can render as:

- inline terminal mark
- graph node halo
- report badge
- runtime pack status

### Gate Strip

```text
◇ intent  →  ◈ compile  →  ⊢ validate  →  ◆ admit
```

Can render as:

- compact CLI line
- graph path
- markdown progress row
- TUI top rail

### Evidence Thread

```text
source ┄ observed ── report ━━ audit
```

Can render as:

- graph edge chain
- provenance panel
- audit summary
- hover detail later

### Pressure Gauge

```text
validation ▊▊▊▊▊▊░░  62%
```

Can render as:

- terminal line
- graph side metric
- markdown summary

### System Node

```text
⬥ MotherForge
  ◆ admitted packs: 1
  ◉ stale reports: 2
  ⊢ gates: validators, audit
```

Can render as:

- graph node card
- selected-node inspector
- compact report block

### Tool Valve

```text
⊣ deploy denied
⊢ shell local audited
⊙ write scoped
```

Can render as:

- tool policy row
- graph gate
- pack permission summary

### Memory Cell

```text
⊕ semantic memory
  trust: evidence
  recall: compiler work
  promote: validator fixture
```

Can render as:

- graph node
- memory list
- agent context pack

## Use-Case Families

The better library shape is organized by use-case, not by symbol category.

### Compile Surface

Shows transformation from intent to admitted output.

Core assembly:

```text
◇ intent  →  ◈ compile  →  ⊢ validate  →  ◆ admit
```

Use:

- diamonds
- gate strip
- compile motion
- pressure gauge
- evidence thread

### Graph Surface

Shows spatial system structure and trustable navigation.

Core assembly:

```text
⬥ system ━━━━ ⊢ gate ──── ◆ artifact
       ┄┄┄┄ ◇ unresolved
```

Use:

- anchor nodes
- edge textures
- halos
- inspected-point focus
- route edges
- contradiction nodes

### Audit Surface

Shows receipts, verdicts, and stale proof.

Core assembly:

```text
source ┄ observed ── report ━━ audit
```

Use:

- evidence thread
- report node
- admitted artifact
- rejected mark
- stale signal
- no animation

### Tool Surface

Shows authority, permission, denial, and scoped action.

Core assembly:

```text
⊣ deploy denied
⊢ shell local audited
⊙ write scoped
```

Use:

- tool valves
- authority edges
- scoped-write mark
- audit-required mark
- denial mark

### Memory Surface

Shows classified context, trust, recall, and promotion pressure.

Core assembly:

```text
⊕ semantic memory ⇢ validator fixture
```

Use:

- memory cell
- weak evidence edge
- taste edge
- promotion route
- stale signal

### Signal Surface

Shows external sources, probes, searches, and low-trust context.

Core assembly:

```text
⌁ source ┄┄┄┄ scan ⇢ candidate
```

Use:

- external signal
- scan motion
- hypothesis edge
- weak evidence edge
- measured point

## Variant Families

Variants are assemblies of artifacts, not deterministic themes.

### Atlas

For maps and graph views.

Feels like: star map, subway map, circuit board.

Uses:

- nodes
- edge textures
- anchor labels
- halos
- camera/view modes

### Instrument

For live state inspection.

Feels like: aviation panel, lab instrument, reactor board.

Uses:

- lamps
- gauges
- compact rows
- sparse frames
- no decorative prose

### Ledger

For audit and reports.

Feels like: proof ledger, lab notebook, legal exhibit.

Uses:

- evidence threads
- timestamps
- verdict marks
- source references
- no animation

### Workshop

For build/compile flows.

Feels like: compiler bench, local machine, tool rack.

Uses:

- gate strips
- compile spinner
- task queue
- emitted artifacts
- next action

### Signal

For external sources and weak context.

Feels like: radar, probe, listening post.

Uses:

- scan motion
- dotted edges
- low-trust marks
- source classification

## What To Remove From The Old Doc

Remove:

- fixed mission-control persona
- fixed seven-agent pipeline as a universal object
- revenue panel as a default
- splash screen with unverified claims
- too many panel types
- too many keybinds before the surface exists
- playful verbs
- decorative animation
- brand marks on every line

Keep:

- semantic symbols
- terminal-native material
- diamond identity family
- no fake state
- fallback thinking
- compact display functions

## Library Direction

The library should expose bricks like:

```text
Artifact.Symbol
Artifact.Motion
Artifact.EdgeTexture
Artifact.NodeShape
Artifact.StatusLamp
Artifact.GateStrip
Artifact.EvidenceThread
Artifact.PressureGauge
Artifact.ToolValve
Artifact.MemoryCell
Artifact.PanelShell
Artifact.GraphHalo
```

Then a builder can assemble:

```text
Atlas + Instrument + Ledger
```

for a given pack, surface, or runtime.

The important thing: the same artifacts can become TUI, graph, markdown, or
runtime-pack output.

## First Implementation Target

Do not implement the full TUI.

First build the artifact catalogue as data:

```text
docs/visual-vocabulary.yaml
src/domain/artifacts.rs
tests/fixtures/artifacts/
src/validators/artifacts.rs
```

The first fixture should prove:

- admitted artifacts parse from `docs/visual-vocabulary.yaml`
- rejected artifacts are kept as negative taste fixtures
- symbols have names and sample uses
- motion has frames and reduced-motion fallback
- edge textures have meaning
- artifacts can be grouped into variant families
- rejected artifacts include unsupported symbols, decorative-only marks, and
  animation without fallback

The next slice is an artifact catalogue with validation, not a visual surface.
