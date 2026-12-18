# Open DMX — Roadmap

**Last updated:** 2026-12-18

This is the active roadmap. The Daslight feature inventory is a long-term reference, not a promise that every feature ships in the first release.

## M0 — Repository and desktop foundation
**Status:** In progress

- [x] Audit the GitHub repository tree and documentation.
- [x] Record initial gaps and implementation sequence.
- [x] Add React + TypeScript/Vite application scaffold.
- [x] Add Tauri 2 shell and diagnostic Rust command scaffold.
- [x] Add Rust workspace and initial 512-slot frame / patch-address primitives.
- [x] Add cross-platform CI workflow scaffold.
- [ ] Validate frontend build, Rust tests and Tauri native builds on Windows, macOS and Linux.
- [ ] Validate frontend-to-Rust command bridge in a running desktop app.
- [ ] Add virtual multi-universe output and diagnostics.
- [ ] Add developer setup instructions and committed dependency lockfiles.
- [ ] Decide repository license before public distribution.

**Exit criteria:** desktop shell launches on all target platforms; frontend invokes native Rust; domain tests pass; no output is advertised until a tested output backend exists.

## M1 — Domain model and project persistence
**Status:** Not started
- Canonical fixture profiles, personalities and channel functions.
- Fixture patching and overlap validation.
- Dynamic universe collection and identity/mapping.
- Project schema, validation, versioning and migrations.
- Atomic save, autosave and recovery.

## M2 — Setup workspace
**Status:** Not started
- Fixture library and profile inspector.
- Patch grid/list and address validation.
- Groups, selections and fixture stage layout.
- Matrix/strip generator and fixture limitations.

## M3 — Virtual output and diagnostics
**Status:** Not started
- Multi-universe virtual output backend.
- Output scheduler and bounded frame delivery.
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
A milestone is complete only when its exit criteria are met and automated/manual test evidence is recorded. UI placeholders do not count as implemented features.
