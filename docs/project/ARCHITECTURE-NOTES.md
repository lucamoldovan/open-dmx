# Open DMX — Architecture Notes

**Status:** Technology direction approved; detailed implementation architecture pending prototype  
**Last updated:** 2026-12-18

## Confirmed product-level constraints

- One authoritative project model shared by all workspaces.
- One authoritative lighting state and output-resolution pipeline.
- UI rendering must not block DMX frame scheduling.
- Hardware and protocol drivers must be isolated behind a stable interface.
- Fixture profiles define semantic attributes and physical channel mappings.
- A 512-slot DMX universe model, with scalable multi-universe output beyond four universes from the initial architecture.
- Channel inactivity must remain distinct from explicit DMX value zero.
- Output merge/priority rules must be deterministic and testable.
- Project files must be versioned, validated and recoverable.
- Hardware-dependent features must be capability-gated.
- A simulator must support development without physical hardware.
- Windows, macOS and Linux are target platforms.
- First release is single-computer / single-operator; multi-computer show control is deferred.
- Functional/workflow fidelity is prioritized over pixel-identical Daslight visuals.
- Internal canonical fixture-profile model with GDTF import boundary.
- Initial release prioritizes output; DMX input and RDM are deferred.
- More than four universes must be supported by design; the exact tested target remains to be benchmarked.
- Common USB-DMX interface families, Art-Net 4 and sACN/E1.31 are product-level output targets.

## Approved technology direction

- **UI:** React + TypeScript.
- **Desktop shell:** Tauri 2.
- **Native core:** Rust for the lighting engine, deterministic timing, project services and drivers.
- **Touch/remote:** optional responsive browser client using an authenticated connection to the same application engine.

## Final pre-coding architecture baseline

The detailed proposed design and module boundaries are maintained in [Final Pre-Coding Architecture](FINAL-PRE-CODING-ARCHITECTURE.md). That document is the implementation baseline to validate during the first prototype; it does not claim that any component is implemented.

## Logical architecture

1. **Presentation:** Setup, Control, Touch editor, timeline, inspectors and diagnostics.
2. **Application services:** project lifecycle, commands, undo/redo, import/export and settings.
3. **Domain model:** fixtures, profiles, universes, groups, scenes, effects, mappings and timeline.
4. **Lighting engine:** programmer layers, scene playback, effects, timing, priority and channel resolution.
5. **Output subsystem:** universe frame buffers, scheduler, simulator, USB and network drivers.
6. **Integration subsystem:** MIDI, OSC, audio, external clocks, remote clients and hardware capability discovery.
7. **Persistence:** project serialization, schema migrations, autosave and recovery.

## Output-driver architecture

All output backends consume the same resolved universe-frame stream. The lighting engine must not know vendor-specific packet formats or USB details.

Proposed driver families:

1. **Virtual output:** in-memory output and deterministic recording/replay for tests and development.
2. **Network output:**
   - Art-Net 4 sender, including configurable network interface/bind address, broadcast/unicast destination, universe/Port-Address mapping and node discovery/diagnostics.
   - sACN/E1.31 sender, including unicast/multicast, source identity, priority, universe discovery and synchronization where implemented.
3. **Buffered serial USB:**
   - ENTTEC DMX USB Pro protocol family.
   - Compatible DMXKing models and other devices only when protocol compatibility is verified.
   - Device enumeration, stable identity, port selection, firmware/capability reporting where available, and robust reconnect behavior.
4. **Host-timed USB:**
   - ENTTEC Open DMX USB and compatible interfaces.
   - Requires a dedicated timing worker and careful OS-specific serial/USB scheduling. Must not be treated as an ordinary buffered Pro device.
5. **Device-specific USB/libusb:**
   - Separate drivers for known devices with documented or reverse-engineered lawful protocols and available hardware for validation.
   - Never infer compatibility merely from connector shape, chipset name or product listing.

Each driver reports capabilities separately: output/input, universe count, RDM support, buffering, refresh limits, isolation metadata if known, and supported operating systems. Unknown capability values must remain unknown rather than being guessed.

## Proposed runtime flow

React UI → Tauri command/event boundary → Rust application services and lighting engine → output scheduler and drivers → physical DMX hardware or network lighting nodes.

No presentation component should write directly to a hardware device.

## Critical output semantics

- A single owner for each output endpoint; prevent two processes or driver instances from fighting over one interface.
- Bounded queues and latest-frame coalescing where appropriate; avoid unbounded stale-frame backlogs.
- Per-universe frame scheduling and explicit rate limits based on driver capability.
- Defined behavior for device disconnect, network loss, application exit and driver failure.
- Safe output disable/release behavior and clear armed/active status.
- Network interface selection must be explicit where multiple adapters exist.
- Art-Net and sACN universe numbering must be mapped clearly to the app's internal universe IDs.
- DMX input and RDM are separate capabilities; neither should be implied by DMX output support.

## Engineering constraints

- Never schedule DMX output using JavaScript timers or UI animation frames.
- Keep output timing and frame generation in the native Rust backend.
- Define a typed, versioned command/event boundary between UI and backend.
- Keep USB adapter support in dedicated driver modules.
- The desktop application must work locally without requiring an internet connection.
- A remote Touch client must authenticate and must not expose unrestricted control on the LAN.
- Test Tauri webview rendering, packaging, permissions and device access on each target OS.

## Research notes and technical implications

- ENTTEC documents Open DMX USB as output-only; it relies on host-side timing. Its DMX USB Pro has internal buffering and supports either DMX input or output at a time. Pro Mk2 has two independent DMX ports. These are materially different driver capabilities.
- ENTTEC's Pro family uses an FTDI serial transport and a documented widget protocol. DMXKing lists compatibility for selected products, not a universal promise for every model.
- OLA demonstrates the breadth of the USB ecosystem: serial USB, libusb and host-timed FTDI/OpenDMX are distinct device classes. OLA's documented platform support does not cover Windows, so it cannot be our only cross-platform hardware layer.
- Art-Net transports DMX over UDP/IP and defines controller/node discovery plus ArtDmx data. Art-Net 4 is the intended target.
- sACN/E1.31 is a separate standards-based network transport with multicast/unicast, source priority, synchronization and universe discovery.

## Still-open technical choices

| Choice | Status |
|---|---|
| Exact process/thread and output worker model | Proposed in pre-coding architecture; validate in prototype |
| Project serialization format and migrations | Open |
| Fixture profile format/import strategy | Internal canonical model accepted; GDTF import planned; parser/library selection open |
| Exact USB devices and OS-specific driver strategy | Open |
| Art-Net discovery, broadcast and interface-selection behavior | Proposed in pre-coding architecture; validate in prototype |
| sACN multicast, priority and synchronization behavior | Proposed in pre-coding architecture; validate in prototype |
| DMX input and RDM release scope | Open |
| Audio engine and synchronization approach | Open |
| MIDI/OSC integration approach | Open |
| Touch remote transport, hosting and authentication | Open |
| Installer and update mechanism | Open |

This document records a target architecture, not proof that any particular device has already been implemented or tested.
