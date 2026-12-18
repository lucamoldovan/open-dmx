# Open DMX — Architecture Notes

**Status:** Technology direction approved; detailed implementation architecture pending discovery and prototype  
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
- Windows, macOS and Linux are target platforms.

## Approved technology direction

- **UI:** React + TypeScript for the rich, component-based professional console interface.
- **Desktop shell:** Tauri 2 to package the UI as a native desktop application on Windows, macOS and Linux.
- **Native core:** Rust for the lighting engine, deterministic timing, project services and hardware/protocol drivers.
- **Touch/remote:** optional responsive browser client using an authenticated connection to the same application engine. Deployment model remains open.

## Logical architecture

These are conceptual boundaries. Exact process/thread boundaries and internal APIs remain to be designed.

1. **Presentation:** Setup, Control, Touch editor, timeline, inspectors and diagnostics.
2. **Application services:** project lifecycle, commands, undo/redo, import/export and settings.
3. **Domain model:** fixtures, profiles, universes, groups, scenes, effects, mappings and timeline.
4. **Lighting engine:** programmer layers, scene playback, effects, timing, priority and channel resolution.
5. **Output subsystem:** universe frame buffers, scheduler, simulator, USB and network drivers.
6. **Integration subsystem:** MIDI, OSC, audio, external clocks, remote clients and hardware capability discovery.
7. **Persistence:** project serialization, schema migrations, autosave and recovery.

## Proposed runtime flow

React UI → Tauri command/event boundary → Rust application services and lighting engine → output scheduler and drivers → physical DMX hardware or network lighting nodes.

External inputs, Touch, timeline and the desktop programmer submit commands/contributions to the shared engine. The engine resolves contributions, applies fixture constraints and creates universe frames. Output drivers transmit the frames.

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

## Engineering constraints

- Never schedule DMX output using JavaScript timers or UI animation frames.
- Keep output timing and frame generation in the native Rust backend.
- Define a typed, versioned command/event boundary between UI and backend.
- Keep USB adapter support in dedicated driver modules; do not assume one generic USB implementation works for all adapters.
- Keep Art-Net and sACN as explicit network output drivers if selected for implementation.
- The desktop application must work locally without requiring an internet connection.
- A remote Touch client must authenticate and must not expose unrestricted control on the LAN.
- Test Tauri webview rendering, packaging, permissions and device access on each target OS.

## Still-open technical choices

| Choice | Status |
|---|---|
| Exact process/thread and output worker model | Open |
| Project serialization format and migrations | Open |
| Fixture profile format/import strategy | Open |
| USB adapter drivers and exact supported models | Open |
| Art-Net and sACN release scope | Open |
| Audio engine and synchronization approach | Open |
| MIDI/OSC integration approach | Open |
| Touch remote transport, hosting and authentication | Open |
| Installer and update mechanism | Open |

The approved stack is a starting point, not a claim that the proof of concept or hardware integrations have already been validated.
