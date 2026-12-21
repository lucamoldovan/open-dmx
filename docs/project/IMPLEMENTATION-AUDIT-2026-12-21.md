# Engineering audit and remediation report — 2026-12-21

**Repository:** `lucamoldovan/open-dmx`  
**Branch:** `feat/interface-redesign`  
**Baseline reviewed:** `fe29e3dda8c7a764ebcd9bcc40517ea0d52dd0c7`  
**Remediation commits:** see branch history after the baseline  
**Reference:** Daslight 5 manual, 77 pages, coverage map in `INTERFACE-REDESIGN.md`.

## Executive assessment

The redesign branch is a functional early lighting-control application, not a Daslight-equivalent desk and not yet ready for physical-output acceptance. Its strongest foundations are the Rust-owned output architecture, fixture-profile compiler, versioned project document, GDTF import boundary, explicit output arming and the profile-driven programmer.

The review identified and remediated three correctness/safety defects:
1. The diagnostic test-frame button could transmit a full-universe frame containing zeros to a physical or network backend.
2. Project validation allowed two logical attributes to target the same physical channel in one scene, although the native renderer rejects conflicting physical-channel controls.
3. Fixture patch validation was asynchronous and could commit against a project that had changed while validation was in flight.

Project switching also left several editor selections and temporary control states alive. A centralized reset path now clears project-scoped editor state on new/load, and project revisions invalidate pending patch transactions. Save and profile-import writes also advance the revision.

## Remediations implemented

### Output test safety
- Renamed the diagnostic action to **Virtual Test Frame**.
- The action is disabled unless both the selected backend and active backend are Virtual.
- The handler independently enforces the same restriction; UI disabling is not treated as a security boundary.
- The action no longer derives a universe from Art-Net, sACN or USB settings.
- Physical/network testing must use a patched fixture and the intentional live programmer workflow.
- This remains a full 512-slot diagnostic frame, but it can only be submitted to the Virtual backend.

### Project and engine invariant alignment
- Scene validation now permits at most one value per `(patch_id, channel_index)`, matching the native engine's physical-channel identity.
- Logical-channel index is still validated against the fixture profile.
- Added a regression test with two logical attributes on one physical channel; validation must reject the scene.

### Transactional fixture patching
- Patch creation is now asynchronous and guarded against duplicate submissions.
- The handler snapshots the base project and its revision before native validation.
- It validates the complete proposed project before committing.
- If the project changes during validation, the operation is rejected without applying stale data.
- Fixture mode footprint is checked before constructing the batch.
- The operation releases its lock and busy state in a `finally` block.

### Project-switch state hygiene
- Added one centralized project-editor reset routine.
- New and loaded projects clear programmer values/contributions, preview data, fixture and group selections, scene/cue/Touch selections, manual DMX staging and live-arm state.
- Loading a project then restores only selections that are valid for the loaded document.
- Project revision increments on project mutation paths relevant to pending patch validation, including save and profile import.

### Interface readability
- Increased the smallest high-frequency workspace labels and feature-filter labels to a 10px floor.
- Raised the minimum height of form controls to 28px.
- Strengthened keyboard focus visibility and disabled-button cursor behavior.
- This is a targeted readability pass, not a complete visual calibration against the manual. Stage micro-labels and dense technical metadata still need review at the actual laptop display scale.

## Architecture assessment

### Strengths
- Rust owns output scheduling and protocol/device drivers; browser timers are not used to schedule DMX.
- Fixture profile compilation is separate from protocol output.
- Project schema is versioned and migrations preserve existing data.
- Scene interpolation is a pure native primitive with explicit elapsed time.
- Physical/network output has explicit arming and is not started by workspace navigation.
- Unsupported capabilities are documented rather than represented as completed UI.

### Remaining structural debt
- `src/App.tsx` remains a large application component containing navigation and most feature workspace JSX/state. The first extraction pass moved shared types, universe mapping, channel classification, error formatting, sequential patch planning and project persistence into feature/shared modules.
- The revisioned `useProjectDocument` controller now owns the project snapshot, dirty flag and monotonically increasing revision. New/load/save/import and patch flows use its mutation API; load/import/patch operations reject stale async commits, and a save of an older snapshot leaves newer edits marked dirty.
- The project persistence Tauri boundary is typed and isolated in `project-service.ts`; many non-project Tauri commands are still invoked directly from the UI.
- Domain-specific operations still construct project snapshots in App.tsx. The controller provides revisioned commits but does not yet serialize every possible mutation through a general command queue or undo/redo history.
- The project JSON path is manually entered; native file dialogs and asset packaging are not complete.
- GDTF conversion remains partial; unsupported profile constructs must continue to be surfaced as warnings.
- Current output implementations require per-device and per-platform verification.

### Recommended next architecture increment
Move project mutation into a single project controller/store with:
- immutable project snapshots;
- monotonically increasing revision;
- validated transaction/commit API;
- centralized editor selection reset;
- typed persistence and native-command service boundaries.

Then split Setup, Programmer, Scenes, Show Builder, Touch and Output into feature modules. Do this before implementing the larger effect and timeline surfaces.

## Verified implementation inventory

| Area | Current status |
|---|---|
| Desktop shell | React 19, TypeScript, Vite, Tauri 2 and Rust |
| Project lifecycle | Versioned JSON, native validation, atomic save/load; manual path entry remains |
| Fixture library | Partial GDTF importer with warning reporting |
| Fixture patching | Profile/mode/address, overlap validation, sequential count patching and 512-slot map |
| Stage | Persistent schema-v2 2D placement, drag placement, snap, rotation and basic multi-selection/alignment |
| Fixture properties | Basic profile inspection; editable movement limits and full property overrides absent |
| Groups | Persisted groups and membership editor |
| Programmer | Profile-driven 8/16-bit channels, logical selection, semantic filters and channel contribution ON/OFF |
| Preview | Native offline fixture-frame rendering |
| Live output | Explicit live submission to Virtual, Art-Net, sACN and ENTTEC DMX USB Pro implementations; hardware interoperability unverified |
| Manual DMX | 512-slot manual editor; full-frame submit can intentionally replace all values in that universe |
| Scenes | Snapshot capture/recall/delete; no banks or playback |
| Show Builder | Cue metadata editor only; no native transport |
| Effects | Not implemented |
| Super Scenes | No multitrack timeline or audio automation |
| Touch | Local scene-button prototype; no general widget editor or remote transport |
| MIDI / OSC / keyboard | Not implemented |
| BPM / sync | Not implemented |
| Live Mixer | Not implemented |
| Visualizer / DMX monitor / standalone tools | Not implemented |
| Open DMX USB host-timed driver | Not implemented |

## Severity-ranked findings

### Resolved in this remediation
- **P1 — Unsafe diagnostic frame routing:** restricted the diagnostic frame to Virtual backend, both in UI and handler.
- **P1 — Scene validation mismatch:** project validation now rejects multiple logical values for one physical channel.
- **P2 — Stale asynchronous patch commit:** patching now validates a snapshot and checks project revision before commit.
- **P2 — Project-switch state leakage:** centralized reset clears project-scoped editor state on new/load.
- **P3 — Small high-frequency labels and controls:** targeted minimum sizing and focus visibility applied.

### Still open
- **P1 — No complete native playback/merge engine:** no cue sequencing, HTP/LTP, priority, release, pause/seek/loop or deterministic scheduler integration.
- **P1 — No physical hardware verification:** no verified Windows runtime, DMX interface, Art-Net node or sACN receiver acceptance.
- **P2 — Monolithic frontend component:** App.tsx still owns too many feature responsibilities.
- **P2 — Project mutation architecture:** revision protection is local to patching, not a general validated transaction store.
- **P2 — No complete scene-bank model:** current scenes are snapshots.
- **P2 — Manual DMX is destructive by design:** sending a full 512-slot manual frame replaces the entire universe state; this needs an explicit confirmation and/or merge model before broad use.
- **P2 — Incomplete fixture setup:** Matrix/Strip generators, pan/zoom, lasso/marquee and full fixture property/movement-limit editing remain absent.
- **P2 — Incomplete operator programmer:** dedicated colour/XY/beam widgets, fan, Beam On/Centre, blind edit and group-level programming remain absent.
- **P2 — Incomplete Touch:** typed widgets, mapping targets, resizing and authenticated LAN remote transport remain absent.
- **P3 — Visual calibration:** spacing, typography, contrast and dense panel behavior still require laptop-size review.
- **P3 — Project UX:** native file dialogs, asset packaging and recovery UX remain incomplete.

## Test and verification status

The remediation adds a Rust regression test for duplicate logical attributes on one physical channel. The patch workflow and output restriction are frontend changes.

The required verification sequence is:
1. `cargo test --workspace --locked` on Windows, macOS and Linux.
2. `npm ci && npm run build`.
3. Launch the Tauri desktop application on Windows.
4. Exercise project create/load/save, patch validation, stale-operation handling, scene capture/recall and Virtual output.
5. Separately test Art-Net, sACN and supported USB interfaces with a controlled fixture and explicit operator arming.

A CI run must complete successfully before these changes are described as tested. No physical output or laptop runtime test is implied by a successful build.

## Release-readiness verdict

**Not ready for physical-output acceptance.** The safety and validation defects above have code remediations, but the complete CI rerun and Windows runtime verification are required. The largest product gaps remain the native scene/playback/merge engine, scene banks, effect engine, Super Scenes timeline, full Touch editor and integration layer.

The next development priority is to establish a validated project controller and modular feature boundaries, then implement the native scene-bank and playback domain before adding more playback UI.


## Follow-up architecture increment — 2026-12-21

- Added `useProjectDocument` as the single owner of project state, dirty status and project revision.
- New/load/save/import and fixture patching use the controller. Asynchronous load/import/patch operations compare the captured revision before committing; save preserves dirty state if newer edits occur while the saved snapshot is being written.
- Added a typed project persistence service for native validation/load/save calls.
- Extracted shared TypeScript contracts, protocol-universe parsing, semantic channel classification, error formatting and sequential patch planning from the root application component.
- Added a second confirmation dialog for the destructive manual 512-slot submit action. The existing explicit acknowledgement checkbox remains required, and stopping output clears the acknowledgement.

This is a first modularization pass, not completion of the frontend refactor. App.tsx still owns most workspace composition and feature-specific state; future work should extract the Setup, Programmer, Scenes, Show Builder, Touch and Output view components and move their state/actions into feature hooks.
