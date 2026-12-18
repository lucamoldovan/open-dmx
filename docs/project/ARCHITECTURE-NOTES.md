# Open DMX — Architecture Notes

**Status:** Initial principles; implementation architecture not selected  
**Last updated:** 2026-12-18

## Confirmed product-level constraints

These are architecture requirements, not framework choices:

- One authoritative project model shared by all workspaces.
- One authoritative lighting state and output-resolution pipeline.
- UI rendering must not block DMX frame scheduling.
- Hardware and protocol drivers must be isolated behind a stable interface.
- Fixture profiles define semantic attributes and physical channel mappings.
- A 512-slot universe model.
- Channel inactivity must remain distinct from explicit DMX value zero.
- Output merge/priority rules must be deterministic and testable.
- Project files must be versioned, validated and recoverable.
- Hardware-dependent features must be capability-gated.
- A simulator must support development without physical hardware.

## Proposed logical layers

These are conceptual boundaries. They do not yet prescribe a language, framework or process model.

1. **Presentation:** Setup, Control, Touch editor, timeline, inspectors and diagnostics.
2. **Application services:** project lifecycle, commands, undo/redo, import/export and settings.
3. **Domain model:** fixtures, profiles, universes, groups, scenes, effects, mappings and timeline.
4. **Lighting engine:** programmer layers, scene playback, effects, timing, priority and channel resolution.
5. **Output subsystem:** universe frame buffers, scheduler, simulator, USB and network drivers.
6. **Integration subsystem:** MIDI, OSC, audio, external clocks, remote clients and hardware capability discovery.
7. **Persistence:** project serialization, schema migrations, autosave and recovery.

## Proposed output pipeline

External inputs, Touch, timeline and the desktop programmer should submit commands/contributions to the shared engine. The engine resolves contributions, applies fixture constraints and creates universe frames. Output drivers transmit the frames.

No presentation component should write directly to a hardware device.

## Critical semantics to specify and test

- Inactive channel contribution versus explicit value zero.
- Merge rules by attribute/channel type.
- Priority and equal-priority tie-breaking.
- Scene trigger, release and transition ordering.
- Edit, Blind and Live override isolation.
- Fixture profile changes and remapping of saved semantic values.
- Fixture index ordering versus physical stage position.
- Output behavior during disconnect, application exit and driver failure.
- Clock source selection and timing drift.
- Remote client authorization and reconnection.

## Open technical choices

| Choice | Status |
|---|---|
| Native desktop vs web-wrapped desktop | Open |
| Language and UI framework | Open |
| Windows/macOS/Linux support | Open |
| Main process and output worker model | Open |
| Project serialization format | Open |
| Fixture profile format/import strategy | Open |
| USB adapter drivers and exact supported models | Open |
| Art-Net and sACN library/protocol implementation | Open |
| Audio engine and synchronization approach | Open |
| MIDI/OSC integration approach | Open |
| Touch remote transport/authentication | Open |
| Installer and update mechanism | Open |

Do not convert an open choice into a dependency or implementation constraint without recording a decision.


## Cross-platform requirement

Windows, macOS and Linux are confirmed target platforms. Avoid making core project, fixture, scene or lighting-engine behavior depend on one operating system. Isolate OS-specific device access, MIDI/audio APIs, file dialogs, packaging and permissions behind adapters/services. Test actual USB driver support separately on every supported OS.

## Proposed technology direction — pending approval

- **UI:** React + TypeScript for a rich, component-based professional console interface.
- **Desktop shell:** Tauri 2 to package the UI as a native desktop application on Windows, macOS and Linux.
- **Native core:** Rust for the lighting engine, deterministic timing, project services and hardware/protocol drivers.
- **Touch/remote:** potentially a responsive web client using an authenticated local connection to the same application engine.

### Why this split is proposed

The UI benefits from web layout/CSS, rapid iteration and a reusable component system. The native backend keeps DMX timing and device I/O out of the browser rendering loop. Tauri avoids shipping a full bundled Chromium runtime in the way Electron typically does, but relies on platform webviews, so UI behavior still needs cross-platform testing.

### Important engineering constraints

- Never schedule DMX output using JavaScript timers or UI animation frames.
- Keep output timing and frame generation in the native backend.
- Define a typed, versioned command/event boundary between UI and backend.
- Keep USB adapter support in dedicated driver modules; do not assume one generic USB implementation works for all adapters.
- Keep Art-Net and sACN as explicit network output drivers.
- The desktop application must work locally without requiring an internet connection.
- A remote Touch client must authenticate and must not expose unrestricted control on the LAN.

This stack remains a proposal until the first hardware targets, OS constraints and repository audit are complete.
