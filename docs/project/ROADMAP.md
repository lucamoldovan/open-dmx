# Open DMX — Roadmap

**Last updated:** 2026-12-18

This is the active roadmap. The Daslight feature inventory is a long-term reference, not a promise that every feature ships in the first release.

## M0 — Repository and desktop foundation
**Status:** In progress
- [x] Audit GitHub repository and documentation.
- [x] Add React + TypeScript/Vite application shell.
- [x] Add Tauri 2 shell and diagnostic Rust command.
- [x] Add Rust workspace and 512-slot frame / patch-address primitives.
- [x] Add output driver API and in-memory virtual output backend.
- [x] Add a test for more than four universes (16 independent virtual universes).
- [x] Add cross-platform CI workflow.
- [ ] Validate latest frontend, Rust tests and Tauri native builds on Windows, macOS and Linux.
- [ ] Validate frontend-to-Rust bridge in a running desktop app.
- [ ] Add a deterministic output scheduler, monitor and diagnostics.
- [ ] Add a committed npm lockfile and full developer setup.
- [ ] Decide repository license before public distribution.

**Exit criteria:** desktop shell launches on all target platforms; frontend invokes native Rust; domain and virtual-output tests pass; no physical output is advertised until a real backend is tested.

## M1 — Domain model and project persistence
**Status:** Not started
- Canonical fixture profiles, personalities and channel functions.
- Fixture patching and overlap validation.
- Dynamic universe registry and protocol mapping.
- Project schema, validation, versioning and migrations.
- Atomic save, autosave and recovery.

## M2 — Setup workspace
**Status:** Not started
- Fixture library and profile inspector.
- Patch grid/list and address validation.
- Groups, selections and fixture stage layout.
- Matrix/strip generator and fixture limitations.

## M3 — Output scheduler and diagnostics
**Status:** Not started
- Bounded frame delivery and latest-frame coalescing policy.
- Frame monitor, recording and replay.
- Per-universe diagnostics and fault isolation.

## M4 — Network output
**Status:** Not started
- Art-Net 4 output and node discovery.
- sACN/E1.31 output.
- Network interface selection, universe mapping and packet-level tests.

## M5 — Programmer and scenes
**Status:** Not started
- Profile-driven programmer controls.
- Raw faders and explicit Off/zero semantics.
- Scene banks, trigger/edit separation, fades and merge/priority.

## M6 — Effects and live show operation
**Status:** Not started
- Colour, chaser, move, value and curve effects.
- Edit/Blind/Live modes, temporary overrides and snapshots.
- BPM and supported synchronization.

## M7 — Timeline and external mappings
**Status:** Not started
- Super Scenes timeline.
- MIDI, OSC and keyboard mappings.
- MIDI Watcher and mapping diagnostics.

## M8 — Touch and advanced tools
**Status:** Not started
- Touch editor and simplified operator surface.
- Authenticated remote operation.
- Visualizer, hardware manager and supported standalone features.

## Release principle
A milestone is complete only when exit criteria are met and automated/manual test evidence is recorded. UI placeholders do not count as implemented features.
