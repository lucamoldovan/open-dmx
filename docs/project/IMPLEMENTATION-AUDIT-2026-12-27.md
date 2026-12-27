# Full implementation audit — 2026-12-27

**Repository:** `lucamoldovan/open-dmx`  
**Audit branch:** `feat/phase-7-output-monitor-recording`  
**Scope:** project foundation and Phases 1–7, frontend/native integration, output safety, persistence, CI evidence, and visual design consistency.  
**Method:** static source review of the current Phase 7 branch, roadmap/tracker/design documents, and inspection of the latest available GitHub Actions logs. This is not a physical hardware or local desktop acceptance test.

## Executive decision

**Do not merge or distribute the Phase 7 branch yet.** The current combined Phase 5–7 branch has reproducible frontend and Rust test compilation failures. There is also a replay safety gap: the UI checks for Virtual output only before replay, but the native `submit_dmx_frame` command accepts frames for whichever backend is currently active. If Virtual output is stopped and a physical/network backend is started while replay is still running, later replay frames can be sent to that newly active backend.

The architecture is directionally sound: Rust owns the output scheduler and drivers; the UI submits frames and displays status; fixture compilation is separated from transport; projects are validated and saved atomically; real-output start is explicitly armed. However, the current branch is an implementation foundation, not a finished lighting desk or a release candidate.

## Blocking findings

### P0 — Virtual replay is not enforced at the native boundary

- `replayRecordedOutput` checks `output.backend === "virtual"` and `output.running` only before entering the replay loop.
- The loop submits each frame through the generic `submit_dmx_frame` command.
- The native command checks that an output exists and validates the 512-byte frame/universe, but does not check that the active driver is Virtual.
- STOP OUTPUT does not invalidate `monitorReplayTokenRef`; the replay loop also does not re-check backend identity before each submission.
- Therefore the UI's initial Virtual-only check is not a durable safety boundary. A stop/restart during replay could redirect remaining frames to a physical/network output.

**Required fix:** add a dedicated native Virtual-only replay command (or an equivalent native session/backend identity guard), enforce the backend on every submission, and cancel replay on stop, backend replacement, project reset and unmount. Add tests proving that replay is rejected for Art-Net, sACN and USB even if the UI is bypassed.

### P1 — Phase 7 frontend does not compile

Latest inspected CI run: [52014028071](https://github.com/lucamoldovan/open-dmx/actions/runs/52014028071).

The frontend job fails in `src/App.tsx` because Phase 7 recording/monitor state is referenced but not declared in the `App` component. Missing identifiers include:

- `monitorFrames` / `setMonitorFrames`
- `isRecordingOutput` / `setIsRecordingOutput`
- `recordedOutput` / `setRecordedOutput`
- `replayingOutput` / `setReplayingOutput`
- `recordingStartedAtRef`
- `monitorReplayTokenRef`

The TypeScript errors begin around lines 94–129 and recur in the monitor toolbar around line 770. Add the typed state and refs inside `App`, then rerun the production build. Do not treat the Phase 7 UI as implemented until the build passes.

### P1 — Phase 6 project tests do not compile

The same CI run fails Rust tests in `crates/project/src/lib.rs` at line 622: the new timeline test calls `sample_project()`, but the existing test fixture helper in this module is named `sample()`. Correct the helper call or add a clearly named helper, then rerun `cargo test --workspace --locked` on all three platforms.

### P1 — Latest combined Phase 5–7 CI is red

Run [52014028071](https://github.com/lucamoldovan/open-dmx/actions/runs/52014028071):
- Frontend build: failed due to the missing Phase 7 state declarations.
- Rust tests on macOS, Windows and Ubuntu: failed due to the missing `sample_project` helper.
- Lockfile generation succeeded.

The failure is not a flaky hardware test; it is deterministic source/test compilation. The branch must remain draft until corrected and all required jobs pass.

## Phase-by-phase status

### Foundation / Phases 0–2 — substantial software foundation, not release-complete

**Implemented foundations**
- React + TypeScript + Vite frontend and Tauri 2 native shell.
- Rust domain model for 512-slot DMX universes, patch addresses, fixture profiles and modes.
- Versioned JSON project documents, validation, schema migration defaults and atomic file replacement.
- First-pass GDTF import into the canonical fixture model, with warnings for unsupported constructs.
- Profile-aware 8/16-bit fixture compiler, offline preview and explicit live submission.
- Project groups, scenes, cue metadata and local Touch scene buttons.
- Revision-aware project document controller and typed persistence service.
- Setup includes profile import, patching, list/grid views, universe occupancy and a 2D fixture stage with saved placement/rotation and basic selection/alignment.

**Still open**
- Native Tauri desktop launch and actual frontend-to-native runtime acceptance on Windows/macOS/Linux.
- Native file dialogs and a final project container/asset packaging decision; current project workflow uses manually entered JSON paths.
- Complete GDTF support: multiple breaks, channel sets/sub-channel sets, geometry tree, wheels, physical descriptions, relations and macros.
- Fixture property/limit inspector, matrix/strip patch generators, richer stage selection/zoom/pan and complete fixture ordering tools.
- Recovery tests for forced termination/interrupted writes.
- Repository license decision before public distribution.

### Phase 3 — output engine: software baseline implemented, hardware acceptance open

**Implemented**
- Dedicated Rust output worker with monotonic fixed-cadence refresh, bounded universe capacity, latest-frame coalescing, atomic multi-universe batches and per-universe counters/fault isolation.
- Virtual output backend.
- Art-Net unicast ArtDmx and sACN/E1.31 output foundations, explicit universe mappings and ArtPoll discovery foundations.
- ENTTEC DMX USB Pro buffered serial driver and serial-port enumeration.
- Explicit output start/stop/status and real-output arming.

**Still open**
- Physical ENTTEC USB Pro test and physical Art-Net/sACN receiver interoperability.
- User's FT232R USB UART AL00DG31 / OpenDMX-style adapter. The ENTTEC DMX USB Pro driver is not a generic FTDI/OpenDMX driver.
- Host-timed OpenDMX USB driver, disconnect/reconnect, sleep/resume and safe-stop/blackout behavior.
- Sustained multi-universe timing/latency measurements and benchmark evidence on representative machines.
- Native Tauri runtime testing and physical DMX analyzer/receiver acceptance.

**Safety note:** stopping the current ENTTEC path releases the serial handle; it does not guarantee a blackout.

### Phase 4 — programmer and scenes: implemented baseline; latest recorded CI passed, manual acceptance open

**Implemented**
- Fixture-group look application using channel-name/logical-attribute matching and target-resolution clamping.
- Correct distinction between OFF/no contribution and active DMX zero.
- Persistent scene banks, scene assignment/unassignment, filtering and safe bank deletion.
- Scene recall loads the programmer only; it does not transmit by itself.
- Separate Show Builder playback arming and explicit PLAY confirmation, output-health gating, sequential cue fades/holds and cancellation.
- Tested priority-first HTP/LTP merge primitive with sparse contribution semantics.

**Validation**
- Run [52010818675](https://github.com/lucamoldovan/open-dmx/actions/runs/52010818675) passed frontend build and Rust tests/checks on Ubuntu, Windows and macOS for the Phase 4 corrected head.
- Manual desktop acceptance of mixed-fixture group mapping, scene-bank UX and fade smoothness is still outstanding.

**Still open**
- The HTP/LTP primitive is not wired into a concurrent live mixer. Programmer, scenes, show and effects are not independently running priority-aware sources.
- No complete Edit/Blind/Live workflow, temporary override/release model or undo/redo history.

### Phase 5 — effects: useful first implementation, not complete

**Implemented**
- Deterministic sine, triangle, square and forward/reverse sawtooth evaluator.
- Persisted Value/Curve effect definitions, fixture targets, parameter validation and a basic editor.
- Profile-aware compilation to sparse 8/16-bit controls.
- Native effect submission command that merges effects above programmer controls (priority 110 over 100, LTP) and submits through the output scheduler.
- Explicit start/stop, monotonic effect timing, output health checks and cancellation on output stop/project change/unmount/failure.

**Still open**
- Value and Curve currently share the same waveform evaluator; a real Curve editor is not implemented.
- Multiple effect definitions writing the same physical channel are rejected; there is no effect rack/stacking or independent layer mixer.
- Selectable HTP/LTP per source/attribute, independent programmer/scene/show/effect layers, BPM/tap-tempo/beat division, audio/MIDI sync and specialised Colour/Chaser/Move models.
- STOP EFFECTS leaves the last submitted look; it does not send blackout. This must remain explicit in the UI.
- Physical output and sustained timing acceptance.

**Validation**
- The corrected Phase 5 command commit was followed by run [52013687533](https://github.com/lucamoldovan/open-dmx/actions/runs/52013687533): frontend passed, Windows and Ubuntu Rust checks passed, macOS was cancelled. This is partial cross-platform evidence, not a complete all-platform green run.
- The later combined Phase 5–7 run is red for the Phase 6/7 issues above.

### Phase 6 — timeline: editor foundation only

**Implemented**
- Backwards-compatible `show_tracks` and `ShowClip` persistence.
- Native validation for unique IDs, scene references, positive duration, fade bounds and timeline overflow.
- Separate timeline lanes with insertion of saved cues and clip removal.

**Still open**
- Fix the current failing Rust test helper.
- Drag/move, resize, zoom, snap/grid, loop and useful timeline navigation.
- Overlap/track playback and a native timeline transport that actually consumes clips.
- Audio tracks/assets and automation lanes. Current tracks are scene-clip storage/display, not a working Super Scenes playback engine.
- MIDI/OSC/keyboard mappings and learn/edit workflows.
- Full Touch editor, control palette, mapping model and authenticated remote Touch.

### Phase 7 — output monitor and capture: currently blocked

**Implemented in source**
- Scheduler snapshot API for latest active frames.
- Native monitor command and 512-slot level grid.
- In-memory capture capped at 1000 snapshots.
- Replay UI intended to target Virtual output only.

**Still open / defects**
- Fix frontend state declarations and the Rust timeline test failure before this branch can build.
- Fix the native Virtual-only replay safety gap (P0 above).
- Add scheduler snapshot tests and native command tests.
- The monitor reports software scheduler-held frames, not electrical DMX output or fixture feedback.
- The monitor refreshes around every 750 ms. The recording effect depends on `monitorFrames`, so its 100 ms interval is reset whenever refreshed; it does not provide a true 100 ms capture stream. It may store repeated snapshots of unchanged levels.
- Recording uses `Date.now()` rather than a monotonic clock.
- Replay clamps inter-snapshot delays to 1000 ms, so long pauses are shortened and replay is not time-faithful.
- Recording is in memory only; no versioned file, persistence, recovery or export.
- STOP OUTPUT does not explicitly stop/invalidate an active recording/replay session. Recording may remain logically enabled and resume when output starts again.
- No performance/memory benchmark or replay/capture automated tests.

## Design-language and interaction audit

### What is aligned

The current UI follows the requested custom console direction in broad strokes:
- Dark graphite/near-black surfaces rather than a purple dashboard.
- Neutral monochrome selection/focus treatment, compact workspace navigation and a persistent output status affordance.
- Restrained panel hierarchy, operator-oriented labels, fixture/setup tables, universe map and stage view.
- Clear separation between offline preview, explicit live submission and output arming.
- The design document correctly treats the Daslight 5 manual as a functional/workflow reference, not an instruction to copy proprietary branding or assets.

The Daslight manual's quick-start and contents distinguish fixture setup, fixture control, scene creation, live control and Touch (manual pages 5–15 / PDF pages 6–16); the current application has recognizable foundations for those workspaces, but not feature parity.

### What is only partially aligned

- The CSS has accumulated multiple appended theme/override blocks and duplicate root tokens/selectors. Earlier blue/gold/green treatments coexist with later monochrome overrides. Consolidate this into one token set and one authoritative component style layer.
- Many dense labels still use 7–9 px sizing despite the readability pass. A few important labels were raised, but the overall interface needs a real laptop-resolution calibration and a consistent minimum readable type scale.
- The stylesheet still imposes a 760 px minimum body width. Narrow windows collapse some layouts, but the application is not truly responsive below that width.
- Some screens still rely on nested bordered panels and dense grids. The visual language is cleaner than the earlier dashboard, but it needs consistency across Setup, Control, Show Builder, Touch and the monitor.
- Setup is still missing a complete fixture property/limits inspector and advanced patch/stage tools.
- Control still uses generic channel sliders for many feature classes; semantic tabs do not yet equal dedicated colour, position, beam, gobo, focus, fan and XY controls.
- The current scene/effect/timeline panels are functional scaffolding rather than the richer bank/rack/timeline interactions in the reference workflow.

### Reference coverage

The repository's design analysis is explicitly based on the Daslight 5 manual. Titan 15.1 and grandMA3 are present as additional reference manuals, but this implementation audit has not yet performed a page-by-page comparison against their distinct workflows. Do not claim that all three consoles' design languages have been reconciled.

## Architecture and maintainability

- Rust-owned scheduling and drivers are the right boundary; browser timers should never become the DMX refresh engine.
- Fixture profile compilation and output protocols are reasonably separated.
- Project validation and serde defaults support backward-compatible additive fields.
- `App.tsx` remains a large component that owns navigation, workspace state, business logic, native invokes, playback loops and most JSX. The missing Phase 7 state declarations are an example of how this concentration makes changes fragile.
- Only some frontend boundaries are extracted (project service, project controller, channel classification, patch planning and universe mapping). Setup, programmer, scenes, effects, timeline, monitor and transport still need component/service extraction.
- The project controller tracks revision/dirty state, but it is not yet a full transactional command queue or undo/redo architecture.
- There is no comprehensive frontend unit/component test suite or native command integration test suite covering the full workflow.

## Recommended repair and delivery order

1. **Safety first:** make replay Virtual-only in native code and cancel it on every output/session transition; add regression tests.
2. **Restore build health:** add missing Phase 7 frontend state/refs and fix `sample_project()` to use the actual project test helper; rerun latest-head CI.
3. **Test Phase 7 semantics:** scheduler snapshot tests, monitor command tests, recording cadence/clock tests, replay timing/cancellation tests and memory-bound tests.
4. **Reconcile the roadmap/tracker:** M5 still says Not started despite Setup implementation; M8 still says Not started despite Phase 6 timeline-lane work. Mark partial implementation accurately and make M8/M9 boundaries consistent.
5. **Complete Phase 5's core promise:** wire a real multi-source layer mixer with explicit HTP/LTP selection and release semantics before adding more effect types; then add BPM sync and specialised effects.
6. **Turn Phase 6 into a real Super Scenes engine:** timeline editing gestures, snap/zoom/loop, native clip transport, overlap policy and automation/audio track design.
7. **Finish output/hardware acceptance:** verify ENTTEC USB Pro, identify/implement the exact FT232R/OpenDMX protocol separately, test network receivers, safe-stop and sustained load.
8. **Design-system consolidation:** remove obsolete CSS overrides, centralise tokens, set a readable type scale, calibrate on the target laptop and test responsive layouts.
9. **Extract App.tsx:** split workspaces, domain actions, native bridge services and transport hooks into independently testable modules.
10. **Release gates:** license decision, versioned project/recording format, installer/update strategy, native runtime acceptance, complete CI and documented hardware test matrix.

## Final status

- Phase 4 has the strongest validation evidence: all three CI platforms passed on its corrected head; manual acceptance remains.
- Phase 5 is partially validated (frontend + Windows + Ubuntu passed; macOS run cancelled) and functionally incomplete by design.
- Phase 6 and Phase 7 are not build-clean on the latest combined branch.
- The Virtual replay safety gap must be fixed before this branch is used with physical output.
- The design language is broadly aligned with the monochrome operator-console direction, but typography, CSS consistency, responsive behavior and workflow depth need another pass.
- No claim is made that the app has been launched locally, tested on a Windows desktop, or verified against physical DMX hardware.
