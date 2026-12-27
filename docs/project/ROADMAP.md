# Open DMX — Roadmap

**Last updated:** 2026-12-26

This is the active delivery roadmap. Daslight 5 functional inventory is a long-term reference, not a promise that every feature ships in the first release.

## Output-engine phase closeout — 2026-12-26

**Disposition: Phase 3 software baseline frozen for now; hardware acceptance remains open.** This closes the current implementation pass so dependent programmer/scene work can proceed, but it is not a claim of production certification or physical interoperability.

- [x] Virtual output, dedicated scheduler, bounded/coalescing queue, multi-universe batch submission and per-universe fault isolation are implemented.
- [x] Art-Net unicast ArtDmx and sACN/E1.31 adapters, explicit universe mappings, network-interface inventory and ArtPoll discovery foundations are implemented.
- [x] ENTTEC DMX USB Pro buffered serial adapter and serial-port enumeration are implemented.
- [x] Output start/stop/status and explicit arming are exposed through the desktop bridge.
- [x] Scheduler failure-isolation test changed from a fixed sleep to bounded polling of observable outcomes (commit a7014fce).
- [ ] Re-run full latest-head CI and record passing Windows/macOS/Linux results; the previous macOS failure is the reason for the test change.
- [ ] Validate actual ENTTEC hardware and the user's FT232R/OpenDMX-style adapter; the current ENTTEC driver does not establish compatibility with generic FTDI/OpenDMX devices.
- [ ] Validate physical Art-Net/sACN receivers, network discovery, sustained multi-universe timing, and disconnect/reconnect/safe-stop behavior.
- [ ] Add a full operator-facing DMX level monitor and frame recording/replay in a later output/monitoring pass.

**Safety boundary:** Do not advertise physical USB/network output as hardware-verified. Keep real-output arming explicit. Virtual output remains the safe development/test path. Stop currently releases the ENTTEC serial handle; a blackout-on-stop guarantee is not implemented.

## M0 — Desktop and domain foundation
**Status:** In progress
- [x] Repository and documentation audit.
- [x] React + TypeScript/Vite application shell.
- [x] Tauri 2 shell and diagnostic Rust command.
- [x] 512-slot DMX frame and patch-address primitives.
- [x] Driver contract and virtual output backend.
- [x] Cross-platform CI workflow.
- [x] Validate expanded full workspace on Windows, macOS and Linux (CI run 50260506383).
- [ ] Validate native Tauri launch and frontend-to-Rust bridge.
- [x] Add native commands to validate, load and atomically save project documents (CI pending).
- [x] Add native GDTF archive import command returning canonical profiles and import warnings (CI pending).
- [x] Add an offline fixture-frame preview command so Setup can inspect rendered frames without starting output (CI pending).
- [x] Connect the Overview workspace to safe virtual-output start, frame submit, status and stop commands.
- [x] Generate and commit `package-lock.json` and `Cargo.lock`; CI consumes them with `npm ci` and `cargo --locked`.
- [ ] Decide repository license before public distribution.

## M1 — Fixture model and project persistence
**Status:** In progress
- [x] Canonical fixture profile/mode/channel model with 8/16-bit channel slots.
- [x] Profile validation for footprints, offsets, slot collisions, defaults and function ranges.
- [x] Versioned project document and patch overlap validation.
- [x] Reject universe 0 in persisted patches and reject overflowing schema-version integers (new tests await CI).
- [x] JSON development codec and schema 0-to-1 migration.
- [x] Same-directory temporary-file atomic-save prototype.
- [x] First-pass GDTF conversion for single-break 8/16-bit channels, multiple logical channels and DMX function ranges, with explicit warnings.
- [ ] Extend GDTF mapping for multiple breaks, channel sets/sub-channel sets, geometry tree, wheels, physical descriptions, relations and macros.
- [x] Validate atomic replacement of an existing project file on Linux, Windows and macOS.
- [ ] Validate recovery after forced process termination and interrupted writes.
- [ ] Decide final project container and asset packaging.

## M2 — Deterministic output pipeline
**Status:** In progress
- [x] Dedicated Rust output worker.
- [x] Monotonic fixed-cadence refresh.
- [x] Bounded universe capacity and latest-frame coalescing.
- [x] Per-universe send/error counters.
- [x] Atomic multi-universe frame-batch submission with capacity preflight and all-or-nothing queue insertion (new tests awaiting CI).
- [x] Profile-driven fixture value compiler for 8-bit and MSB-first 16-bit DMX channel output (new tests awaiting CI).
- [x] Verify scheduler coalescing and per-universe fault isolation in cross-platform CI.
- [ ] Add frame recording/replay and operator-facing output monitor.
- [x] Add virtual benchmark harness for 8/16/32/64 test points.
- [ ] Run and record benchmark measurements on representative Windows, macOS and Linux hardware.

## M3 — Network output
**Status:** In progress
- [x] Art-Net 4 ArtDmx encoder and configured unicast sender.
- [x] Explicit application-to-Art-Net Port-Address mapping validation.
- [x] sACN/E1.31 source adapter with explicit universe mapping.
- [x] Tauri commands and Overview controls for explicit Art-Net/sACN output arming and universe mapping.
- [x] Add bounded ArtPoll polling service and Tauri command using an explicitly selected interface IPv4 and OS-resolved directed broadcast (new tests awaiting CI).
- [x] Add native local IPv4 interface inventory for future interface selection (CI pending).
- [ ] Wire OS-reported IPv4 broadcast metadata into the frontend interface selector and validate live ArtPoll discovery on real nodes.
- [ ] Add subscription-aware routing and operator-facing node diagnostics.
- [x] Verify ArtPoll/ArtPollReply packet codec tests in cross-platform CI (run 50263698948).
- [ ] Verify live discovery service, fixture-rendering engine, atomic batch queue, network inventory, stable sACN CID, native project/GDTF commands and ENTTEC USB Pro driver in cross-platform CI run 50270751201.
- [x] Optional explicit local IPv4 interface binding for sACN multicast output (CI pending).
- [x] Persist a stable sACN source CID in the desktop app config directory and reuse it across starts (CI pending).
- [ ] Per-universe sACN unicast destinations and synchronization groups.
- [ ] Packet capture and interoperability tests with physical nodes/receivers.
- [ ] Verify multi-universe refresh and timing under load.

## M4 — USB output
**Status:** In progress
- [x] Add a first buffered serial driver prototype for the single-universe ENTTEC DMX USB Pro widget protocol (packet tests and cross-platform CI pending).
- [x] Expose serial-port enumeration and an explicitly confirmed native USB Pro start command (CI pending).
- [ ] Validate exact ENTTEC DMX USB Pro hardware/firmware on Windows, macOS and Linux with a DMX analyzer or known-good receiver.
- [ ] Define and test disconnect/reconnect, sleep/resume and safe-stop behavior; current stop releases the serial handle and does not inject a blackout.
- [ ] Add host-timed OpenDMX USB as a separate timing-sensitive driver.
- [ ] Add model-specific USB/libusb adapters only after their exact protocols and hardware are identified.
- [ ] Evaluate Pro Mk2 dual-port support separately; the current driver is one port / one universe only.

## M5 — Setup workspace
**Status:** Not started
- Fixture library and profile inspector.
- Patch grid/list and address validation.
- Groups, selections and fixture stage layout.
- Matrix/strip generator and fixture limitations.

## M6 — Programmer and scenes
**Status:** Implemented on `feat/phase-4-programmer-scenes`; CI and manual desktop acceptance pending
- [x] Profile-driven 8/16-bit programmer controls and explicit channel contribution ON/OFF semantics retained.
- [x] Compatible-channel group look application maps by channel name and logical attribute, clamps to target resolution, preserves active zero, and leaves OFF/unmatched channels untouched.
- [x] Persistent scene banks, scene assignment/unassignment, bank filtering and deletion without deleting the scenes.
- [x] Scene recall remains programmer-only. Live sequence playback is a separate operator action with healthy-output gating, explicit arm confirmation and a second PLAY confirmation.
- [x] Deterministic cue fades submit interpolated frames at a bounded ~25 Hz cadence, hold for the remaining cue duration, and support cancellation between frames/hold slices.
- [x] Engine merge primitive defines priority-first HTP (highest value at equal priority) and LTP (newest ordered source at equal priority); sparse/missing controls are OFF, not zero.
- [x] Rust tests cover scene-bank persistence/reference validation, HTP/LTP priority behavior, duplicate physical-channel rejection and existing fade endpoints/partial-look behavior.
- [ ] Manual desktop acceptance: verify group look mapping across mixed fixture modes, scene-bank UX, fade smoothness on Virtual output, and live playback only on a deliberately armed test rig.
- [ ] Concurrent layered playback is not enabled; the HTP/LTP merge primitive is groundwork and is not yet wired as a multi-source live mixer.

## M7 — Effects and live show operation
**Status:** In progress on `feat/phase-5-effects-live-operation`
- [x] Add a pure, deterministic waveform/effect evaluator with normalized output, fixture-index phase spread and validation.
- [x] Add persisted Value/Curve effect definitions, fixture targets, waveform parameters and a Control-workspace editor.
- [x] Validate effect IDs, finite parameter ranges, fixture references and attribute compatibility during project validation.
- [x] Compile enabled saved definitions into sparse, profile-aware fixture/channel controls (pure evaluation only; no output submission).
- [ ] Add Colour FX and Chaser FX models with fixture-order semantics.
- [ ] Add Move FX only after the canonical Pan/Tilt capability model can express axis ranges and inversion safely.
- [ ] Add explicit Edit, Blind and Live modes with isolated blind edits, temporary overrides and snapshots.
- [x] Add an explicitly confirmed live effect transport loop through the native output scheduler; enabled effects override matching programmer channels using a higher-priority LTP layer.
- [ ] Integrate independently running programmer, scene, show and effect sources as concurrent priority-aware layers with selectable HTP/LTP behavior.
- [ ] Add BPM clock, tap tempo and beat-division synchronization; audio/MIDI sync remain separately gated.
- [x] Verify deterministic evaluation, sparse channel contribution, explicit start/stop, output-running/fault gating and cancellation on output stop/unmount.
- [ ] Verify sustained physical output timing, hardware fault/reconnect behavior and cross-platform behavior.

**Phase 5 implementation boundary:** deterministic effect math, persistence/editor, validation, profile-aware compilation and the native effect submission command are implemented. The native command merges the effect layer over programmer controls (priority 110 over 100, LTP) and submits complete frames through the scheduler. The UI owns monotonic elapsed time and targets a 25 Hz update cadence. Stop leaves the last submitted look in place; STOP OUTPUT is separate. Independent concurrent scene/show/effect layers, selectable HTP/LTP, BPM sync, specialised Colour/Chaser/Move models and physical hardware acceptance remain open. A CI audit found the command had been registered but its Rust function was missing; that compile failure has now been fixed in the phase-5 branch and must be revalidated on the new head.

## M8 — Timeline, mappings and Touch
**Status:** Not started
- Super Scenes timeline.
- MIDI, OSC and keyboard mappings.
- Touch editor and authenticated remote operation.

## Release principle
A milestone is complete only when exit criteria are met and automated/manual test evidence is recorded. UI placeholders do not count as implemented features. Network packet encoding alone does not count as hardware interoperability.
\n\n## M9 — Output monitoring and show capture\n**Status:** In progress on `feat/phase-7-output-monitor-recording`\n- [x] Expose scheduler-held active universe frames through a read-only native monitor command.\n- [x] Display all 512 channel levels per active universe with periodic refresh.\n- [x] Add bounded in-memory session capture (maximum 1000 snapshots) with timestamps.\n- [x] Replay captured sessions only to an active Virtual backend, with confirmation and cancellation.\n- [ ] Persist recordings with a versioned file format and recovery after interruption.\n- [ ] Add automated capture/replay tests, performance limits and larger-session benchmarking.\n- [ ] Physical USB/network acceptance remains a separate hardware test gate.\n