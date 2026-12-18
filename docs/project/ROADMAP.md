# Open DMX — Project Roadmap

**Status:** Active planning; discovery in progress  
**Last updated:** 2026-12-18

This is the active planning roadmap. The more detailed functional baseline is in [DASLIGHT-5-FUNCTIONAL-SPECIFICATION.md](../DASLIGHT-5-FUNCTIONAL-SPECIFICATION.md), and the initial technical outline remains in [IMPLEMENTATION-ROADMAP.md](../IMPLEMENTATION-ROADMAP.md).

## Roadmap rules

- No phase is considered complete from mockups alone.
- Each milestone needs a deliverable, acceptance criteria and test evidence.
- Dependencies and risks must be made explicit.
- Hardware support is verified against exact models.
- Update [Feature Tracker](FEATURE-TRACKER.md), [Decision Log](DECISION-LOG.md) and [Change Log](CHANGE-LOG.md) as work progresses.

## Milestones

### M0 — Product definition and discovery
**Status: In progress**

- Review the manual feature-by-feature and identify omissions/ambiguities.
- Inspect repository state and existing code (if any).
- Identify exact target DMX hardware and available test devices.
- Prioritize first-release workflows and explicit non-goals.
- Audit cross-platform constraints and development environment.

**Exit criteria:** prioritized product scope, repository audit, initial hardware target and recorded architecture details.

### M1 — Technical architecture and prototype
**Status: Ready to begin after initial repository/hardware discovery**

- Establish the React + TypeScript UI project within Tauri 2.
- Establish the Rust native core and typed UI/backend command boundary.
- Choose project storage format and schema migration strategy.
- Design fixture profile model and patch model.
- Specify lighting-engine contribution/priority merge semantics and timing.
- Define output-driver abstraction.
- Build a cross-platform technical proof of concept.

**Exit criteria:** prototype builds on Windows, macOS and Linux; demonstrates project load/save, fixture patching and deterministic virtual DMX output.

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

## Approved technology direction

The owner approved **React + TypeScript + Tauri 2 + Rust**:
- React + TypeScript: UI and workspaces.
- Tauri 2: cross-platform desktop shell.
- Rust: native lighting engine, timing and hardware/protocol integrations.
- Optional browser Touch client: planned, but hosting/deployment and authentication details remain open.

The app targets Windows, macOS and Linux. The approval does not mean every DMX adapter is automatically supported on all three platforms; exact hardware and driver support must be tested.

## Next work sequence

1. Audit the current repository and determine whether any implementation already exists.
2. Identify available DMX adapters, exact models and network-output requirements.
3. Define the first vertical slice and initial acceptance tests.
4. Create the smallest Tauri + React + Rust prototype and verify builds on all target operating systems.
5. Add virtual DMX output before connecting physical hardware.
