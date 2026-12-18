# Open DMX — Project Roadmap

**Status:** Draft; milestones and technical choices require owner discussion  
**Last updated:** 2026-12-18

This is the active planning roadmap. The more detailed initial technical outline remains in [IMPLEMENTATION-ROADMAP.md](../IMPLEMENTATION-ROADMAP.md). This document will become authoritative as milestones are agreed.

## Roadmap rules

- No phase is considered complete from mockups alone.
- Each milestone needs a deliverable, acceptance criteria and test evidence.
- Dependencies and risks must be made explicit.
- Hardware support is verified against exact models.
- Update [Feature Tracker](FEATURE-TRACKER.md), [Decision Log](DECISION-LOG.md) and [Change Log](CHANGE-LOG.md) as work progresses.

## Proposed milestones

### M0 — Product definition and discovery
**Status: In progress**

- Confirm what "recreate Daslight 5" means for the first release.
- Review the manual feature-by-feature and identify omissions/ambiguities.
- Inspect repository state and existing code (if any).
- Confirm target operating systems and initial hardware.
- Agree the primary UI/workflow priorities.
- Define a first release and explicit non-goals.

**Exit criteria:** approved product scope, prioritized feature list, repository audit, hardware target and recorded architecture decisions.

### M1 — Technical architecture and prototype
**Status: Not started**

- Choose application platform and language/framework.
- Choose project storage format and schema migration strategy.
- Design fixture profile model and patch model.
- Design the lighting engine, contribution/priority merge semantics and timing.
- Define output-driver abstraction.
- Build a small technical proof of concept.

**Exit criteria:** architecture decisions recorded; prototype demonstrates project load/save, fixture patching and deterministic virtual DMX output.

### M2 — First usable Setup workspace
**Status: Not started**

- Fixture library and profile handling.
- Universe and patch management.
- Patch grid/list and collision detection.
- Groups, selections and fixture stage layout.

**Exit criteria:** create and reopen a project containing a multi-universe fixture patch with groups and no invalid overlaps.

### M3 — Output engine and first real output
**Status: Not started**

- Stable frame scheduler and simulator.
- Output monitor and diagnostics.
- First selected physical or network output driver.
- Device loss/recovery and safe output state.

**Exit criteria:** verified, repeatable output to a specifically named device/protocol and simulator regression tests.

### M4 — Programmer, scenes and live playback
**Status: Not started**

- Profile-driven attributes and raw channels.
- Programmer state and scene banks.
- Static/Steps scenes.
- Priority/merge and fades.
- Edit, Blind and Live modes.
- Snapshot/release workflow.

**Exit criteria:** create and run a small show with multiple fixture types and predictable scene transitions.

### M5 — Effects and advanced scene types
**Status: Not started**

- Colour, Chaser, Move, Value and Curve effects.
- Mappings and Colour Mappings.
- Effect racks and scene inspector.
- Fixture-index-aware effect behavior.

**Exit criteria:** tested effects operate through the same engine and persist in saved projects.

### M6 — Synchronization and timeline
**Status: Not started**

- BPM, Tap Tempo, audio pulse and supported clocks.
- Super Scenes multitrack timeline.
- Audio tracks and automation.

**Exit criteria:** timeline show saves/reloads and plays with measured synchronization behavior.

### M7 — External mappings and Touch
**Status: Not started**

- Keyboard, MIDI and OSC mappings.
- Other input protocols where justified and supported.
- Touch editor and responsive operator client.
- Secure local pairing and permissions.

**Exit criteria:** external/remote controls invoke shared internal actions and reconnect safely.

### M8 — Advanced tools and release hardening
**Status: Not started**

- Visualizer.
- Hardware manager and compatible standalone functions.
- Performance, reliability, accessibility and security review.
- Packaging, installer, documentation and release process.

**Exit criteria:** release candidate passes the agreed test matrix and supported hardware matrix.

## First discussion agenda

We should settle these in order, because they affect architecture and effort:

1. **Target platform:** Windows only initially, or Windows + macOS + Linux from the start?
2. **Application type:** native desktop application, web app wrapped as desktop, or another approach?
3. **DMX hardware:** which exact USB-to-DMX adapter(s) must work first? Should Art-Net/sACN be first-class from day one?
4. **First usable version:** should the first milestone focus on Setup + real DMX output, or should we prioritize the Control/scene workflow?
5. **Fidelity target:** match Daslight's workflow and capabilities closely, or also pursue a very close visual recreation?
6. **Scope:** should all manual features be planned eventually, including Touch, Super Scenes, visualizer and standalone, even if they arrive much later?

Record each answer as a decision in [Decision Log](DECISION-LOG.md). Until agreed, keep the related choices marked Proposed or Open.


## Platform direction update

**Confirmed requirement:** Windows, macOS and Linux are all target platforms. Cross-platform design and CI/build validation must be considered from the beginning. Actual release support for a particular DMX adapter still depends on driver availability and testing on each OS.

**Proposed stack for discussion:** React + TypeScript UI, Tauri 2 desktop shell and Rust native backend. Keep this proposal unaccepted until the repository and target hardware are audited and the owner approves the trade-offs.

## Updated first discussion agenda

1. Confirm the proposed React + TypeScript / Tauri 2 / Rust architecture.
2. Identify the exact USB-DMX adapters and network protocols to support first.
3. Decide whether Art-Net/sACN should be available in the first usable release.
4. Prioritize Setup + output versus Control + scene programming for the first vertical slice.
5. Agree functional versus visual fidelity priorities.
6. Confirm which advanced features are long-term requirements.
