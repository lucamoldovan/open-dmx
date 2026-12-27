# Open DMX — Feature Tracker

**Last updated:** 2026-12-26

Statuses: Not started, In progress, Blocked, Implemented, Tested, Deferred.

## Current branch snapshot — 2026-12-26

Phase 3 output-engine implementation is frozen as a usable software baseline so Phase 4 can proceed. This is a scope closeout, not hardware certification. Virtual output and scheduler foundations are implemented; Art-Net, sACN and ENTTEC USB Pro paths exist. Physical/network interoperability, the FT232R adapter, OpenDMX host-timed USB, blackout-on-stop, and a full DMX monitor remain unverified or out of scope. The scheduler's timing-sensitive failure-isolation test was hardened in commit a7014fce; latest-head cross-platform CI run 52009687211 was still running at the last audit.

## Phase 4 branch snapshot — Programmer and scenes

Branch: `feat/phase-4-programmer-scenes`. Implemented the group-look action with channel-name/logical-attribute matching, target-resolution clamping and strict OFF-versus-active-zero behavior. Added persistent scene banks with assignment/filtering and backward-compatible empty defaults for older project documents. Scene recall only loads the programmer; Show Builder has a separate live-playback arm and PLAY confirmation, output-health gating, sequential cue fades, cue holds and responsive cancellation. The Rust engine exposes tested priority-first HTP/LTP merging (HTP: max value at equal priority; LTP: newest order at equal priority); missing contributions remain OFF. Concurrent multi-source playback is deliberately not enabled, so the merge primitive is not yet a live mixer. Phase 4 CI and manual desktop/Virtual-output acceptance are pending.

## Phase 5 branch snapshot — Effects and live operation

Branch: `feat/phase-5-effects-live-operation`, based on the Phase 4 branch. The first implementation increment adds a pure Rust effect evaluator supporting sine, triangle, square and forward/reverse sawtooth waveforms, normalized center/size scaling, elapsed-time rate, phase offset and fixture-index phase spread. The evaluator validates non-finite parameters, invalid ranges and fixture indexes and has unit coverage for waveform reference points, determinism, clamping, fixture-order distribution and negative phase wrapping.

This is engine groundwork only: no persistent effect-scene schema, UI editor, DMX output integration, BPM clock or concurrent multi-source playback has been added yet. Phase 4's HTP/LTP merge primitive remains the intended layer-composition foundation, but must be wired and tested before layered live playback is enabled.

## Current branch snapshot — 2026-12-21

This snapshot is authoritative for `feat/interface-redesign`. Older dated entries below are historical progress notes and may describe an earlier state.

- **Setup:** GDTF import (partial), sequential multi-patch, overlap validation, 512-slot universe map, persistent schema-v2 stage placement, snap, rotation, basic multi-select/alignment and groups. Matrix/Strip generators, pan/zoom, lasso and complete fixture properties remain open.
- **Programmer:** profile-driven 8/16-bit controls, logical-attribute selection, semantic filters, channel contribution ON/OFF, offline preview and explicit live submission. Dedicated colour/XY/beam widgets, fan, Beam On/Centre, blind edit and group-level programming remain open.
- **Scenes:** snapshots only. No scene banks, playback, priority merge or release.
- **Show Builder:** cue metadata list only. Native transport and Super Scenes timeline are not implemented.
- **Touch:** local scene-button prototype only. Typed widgets and remote transport are not implemented.
- **Output:** Virtual, Art-Net, sACN and ENTTEC DMX USB Pro code paths exist. Hardware/network interoperability is unverified; Open DMX USB host-timed output is not implemented.
- **Safety/remediation:** diagnostic test frame restricted to Virtual; manual full-frame submit requires acknowledgement plus confirmation; scene validation aligned to physical-channel uniqueness; project controller revision-checks patch/load/import/save; new/load resets project-scoped editor state.
- **Architecture:** shared TypeScript contracts and Setup/Programmer/Output/Project helpers are extracted; project persistence has a typed native service; a revisioned project controller owns project state. App.tsx still needs workspace component extraction.
- **Validation:** frontend build and cross-platform Rust CI must be checked on the latest remediation head before marking this increment Tested. Windows runtime and physical hardware acceptance remain outstanding.

| Area | Feature | Status | Notes |
|---|---|---|---|
| Foundation | React + TypeScript frontend | In progress | Frontend CI build passed in earlier run |
| Foundation | Tauri 2 shell / Rust bridge | In progress | Virtual-output bridge compiled/tested on all CI platforms; network commands in current CI; local desktop launch/runtime pending |
| Foundation | Cross-platform CI | Tested | Expanded frontend build, Rust tests and checks passed on Ubuntu, Windows and macOS in run 50260506383; ArtPoll codec tests passed in run 50263698948; run 50266024834 passed frontend plus Linux/Windows; macOS queued. Latest network inventory, stable sACN CID, project/GDTF commands and ENTTEC USB Pro driver await run 50270751201 |
| Foundation | Reproducible lockfiles | Implemented | `package-lock.json` and `Cargo.lock` generated/committed; CI uses npm ci and cargo --locked |
| Foundation | Repository license | Blocked | Owner decision required |
| Foundation | Shared network-interface inventory | In progress | Uses netdev for cross-platform interface state, index, point-to-point flag, MAC and IPv4/netmask/broadcast metadata; latest cross-platform CI pending |
| Domain | 512-slot DMX frame | Tested | Existing boundary tests |
| Domain | Patch address validation | Tested | One-based addresses, 1..512 |
| Domain | Canonical fixture profile model | Tested | 8/16-bit physical channels, multiple logical channels, modes and functions; all-platform CI passed |
| Domain | Fixture profile validation | Tested | Footprint, offsets, overlaps, default/function ranges covered by tests |
| Domain | Fixture patch overlap validation | Tested | Project-level same-universe overlap tests pass across CI platforms |
| Import | GDTF-to-canonical first-pass conversion | In progress | Single-break 8/16-bit channels, logical channels, defaults and function ranges mapped; unsupported features generate warnings; corpus validation pending |
| Import | Native GDTF import command | In progress | Tauri command accepts archive bytes and returns converted profiles plus warnings; frontend file selection and latest cross-platform CI pending |
| Persistence | Versioned project document | Tested | Schema 1, schema 0 migration, validation and round-trip tests passed across CI platforms |
| Persistence | Native project load/save/validation commands | In progress | Tauri commands expose validated load and atomic save; UI file-dialog integration and latest cross-platform CI pending |
| Persistence | Project input hardening | In progress | Rejects universe 0 and schema-version integer overflow; new tests await CI |
| Persistence | Atomic project save | Tested | Same-directory tempfile save and replacement test passed on Linux, Windows and macOS CI |
| Output | Driver API and capabilities | Implemented | Shared lifecycle and capability contract |
| Output | Virtual backend | Tested | In-memory backend and Tauri Overview bridge compile/tests pass; local desktop runtime still pending |
| Output | Output scheduler | Tested | Dedicated thread, monotonic ticks, coalescing, universe cap, per-universe counters and failure-isolation tests pass on all CI platforms |
| Output | Atomic multi-universe batch submission | In progress | Whole-batch capacity preflight and all-or-nothing pending-frame updates added; tests await CI |
| Engine | Fixture-to-DMX frame compiler | In progress | Profile validation, patch overlap checks, explicit logical-channel controls, 8/16-bit MSB-first encoding and universe isolation; tests await CI |
| Engine | Offline fixture-frame preview command | In progress | Returns complete rendered 512-slot frames without requiring an active output backend; CI pending |
| Output | Scheduler failure isolation and diagnostics | Tested | Fault-injection tests pass; per-universe counters exposed through native status and Overview UI (latest UI CI pending) |
| Output | Art-Net ArtDmx packet encoding | Tested | 512-slot packet encoder and protocol field tests pass; IPv4/unicast validation passed in run 50260506383; network interoperability remains pending |
| Output | ArtPoll / ArtPollReply packet codec | Tested | Encoder/parser unit tests passed cross-platform in CI run 50263698948 |
| Output | Art-Net explicit-interface discovery service | In progress | Bounded UDP/6454 ArtPoll polling, response collection, malformed-packet filtering and MAC/BindIndex de-duplication; caller selects interface IPv4; Tauri resolves OS-reported broadcast metadata and accepts only matching directed or explicit limited broadcast; new tests await CI |
| Output | Art-Net unicast UDP sender | In progress | Single configured IPv4 unicast target, 15-bit Port-Address and one-based application-universe validation; transport errors fault the driver; discovery/subscriptions are separate and not automatically coupled |
| Output | sACN/E1.31 sender and Tauri start command | In progress | sacn 0.12 adapter, source/priority/map, one-based application-universe validation, optional explicit IPv4 interface binding, persistent CID, network-output arming and transport fault/recovery state; CI/interoperability pending |
| Output | USB buffered serial | In progress | ENTTEC DMX USB Pro single-port widget protocol encoder and serial driver added; serial write failure faults/releases the handle; no physical hardware verification yet |
| Output | USB serial port enumeration | In progress | Native command lists available serial ports; serialport 4.7.3 built without default libudev feature; CI pending |
| Output | USB host-timed OpenDMX | Not started | Dedicated timing/driver validation required |
| Output | Device-specific USB/libusb | Not started | Model-specific drivers only |
| Output | DMX input | Deferred | Not in first-release scope |
| Output | RDM | Deferred | Not in first-release scope |
| Performance | Multi-universe benchmark harness | In progress | Virtual scheduler benchmark for 8/16/32/64 added; measurements and physical/network benchmarks pending |
| Control | Programmer, scenes and effects | Not started | No controls implemented yet |
| Timeline | Super Scenes | Not started | Future milestone |
| Integration | MIDI / OSC / keyboard mappings | Not started | Future milestone |
| Touch | Touch editor / remote operation | Not started | Future milestone |


## Frontend UX increment — 2026-12-18
- Hybrid shell direction accepted (D-015): global top bar, persistent left workspace rail and flexible central work area.
- Initial Overview/output UI now uses the accepted shell and visual language.
- Frontend CI run [50276099856](https://github.com/lucamoldovan/open-dmx/actions/runs/50276099856): lockfile generation and `npm ci` / `npm run build` passed. Rust workspace tests/checks in that run were still in progress at the time of this tracker update.
- Setup, Control, Show Builder and Touch remain unimplemented and disabled. No fixture programming or project file-dialog workflow is claimed.
- Local native Tauri launch and hardware/network interoperability remain unverified.


## Frontend visual redesign — 2026-12-18
- Owner requested a closer, simpler lighting-console feel: fewer cards, no purple accent and less generic/AI-dashboard styling.
- Created `feat/daslight-inspired-ui-redesign` from `feat/frontend-hybrid-shell`.
- Reworked Overview into a compact output-console layout with neutral graphite surfaces, restrained steel-blue selection, a contextual monitor and table-based universe diagnostics.
- The redesign improves visual/workflow direction but is not full Daslight 5 layout parity: fixture groups, scene banks, programmer, live mixer, faders, FX and timeline remain unimplemented.
- Frontend CI run for redesign commit `bd08c72655da964349e9f995a291ad7f61b1e00b` was pending at the last check; do not mark the redesign tested until the workflow completes.


## Frontend visual polish — 2026-12-18
- Added a focused styling pass for operational states, focus visibility, table readability, warning/fault cues and narrow-window layout.
- No new workspace or output capability is claimed; only the existing Overview vertical slice is interactive.
- Validation for the latest styling commit is pending CI.


## Cross-platform output audit — 2026-12-18
- Fixed the failing network-interface crate by moving from unsupported `if-addrs` metadata calls to `netdev`; the cross-platform build must still pass before this is marked Tested.
- Added stricter Art-Net target and application-universe validation, transport fault states and explicit global-broadcast discovery handling.
- Added sACN application-universe validation and driver recovery reporting; hardened ENTTEC serial fault behavior and scheduler state recovery.
- Fixed native-core readiness reporting and mapped-universe test-frame selection in the Overview UI.
- CI for the complete audited head is pending. Local Tauri launch and physical/network output remain unverified.


## Frontend functional completion — 2026-12-19
- Created dedicated branch `feat/frontend-functional-completion` from audited redesign head `da1274d8a848ce04b267606b6efd82d3b65cd00f`.
- Added [Frontend Functional Completion Plan](FRONTEND-FUNCTIONAL-COMPLETION-PLAN.md), which breaks the work into independently auditable vertical slices from project/Setup through Control, programmer, scenes, effects, Show Builder and Touch.
- Reconfirmed that only Overview is currently interactive. Existing Tauri project/GDTF/network/USB/fixture-rendering commands are backend foundations, not completed frontend workflows.
- No feature is newly marked Implemented or Tested in this planning commit. The first implementation slice is FE-01 (project lifecycle and Setup foundation); it must pass frontend build and native integration CI before its tracker status is advanced.


## Functional frontend implementation — 2026-12-19
- FE-01 Project/Setup first pass: Implemented, validation pending. Native path-based project open/save and validation, dirty-state protection, GDTF archive import with warnings, fixture profile/mode listing, patch creation/removal with native validation, network-interface inventory, Art-Net discovery and serial-port inventory are now wired into the frontend.
- FE-02 Control/programmer first pass: Implemented, validation pending. Profile-driven 8/16-bit controls, offline frame rendering and explicit live frame submission are wired to the native engine commands. Multi-logical-channel selection and advanced programmer semantics remain follow-ups.
- Overview now exposes Virtual, Art-Net, sACN and ENTTEC DMX USB Pro selection with explicit network/physical-output acknowledgement. Open DMX USB is not supported by this driver and is not advertised as supported.
- No frontend build or native runtime validation is claimed yet: assistant-side clone/build was blocked by unavailable DNS/network access; GitHub Actions run status must be checked. FE-03–FE-09 remain unimplemented.

- FE-03 Manual DMX surface first pass: Implemented, validation pending. Added 16 paged banks of 32 channels with 8-bit slider/numeric editing, local staging and explicit full-512-slot submission to an active output backend. UI warns that this full frame can overwrite fixture-programmer values in the selected universe. No merge/mixer semantics are claimed.

- FE-02 follow-up: added selection of multiple logical GDTF attributes on a shared physical channel; each logical value is tracked independently in the programmer model. Validation pending.
- FE-04 first pass: fixture groups are persisted in project JSON, validated in Rust, editable in Setup and selectable as programmer filters. Validation pending.

- FE-04 first pass: persistent fixture groups, native validation, membership editor and programmer filtering implemented; validation pending.
- FE-05 first pass: persistent scene snapshots with validated fixture/channel references; capture, programmer recall without transmission, and deletion implemented. Timed playback, fade/priority and HTP/LTP mixing remain unimplemented pending native engine design; validation pending.

- FE-05 follow-up: project now stores validated show cues referencing saved scenes, with sequence order, duration and fade fields. Editor supports add/edit/reorder/remove. No timed playback engine or fade execution is claimed.
- FE-07 first pass: Show Builder is active with persistent cue ordering, scene references, duration/fade editing and validation. Playback remains unavailable pending native cue engine.
- FE-08 first pass: local Touch pages/buttons persist in the project and trigger saved scenes. Touch tiles load into programmer by default; live transmission requires explicit arming and healthy active output. No remote control transport is included.
- Native contract audit: fixed fixture-control command payload casing to match Rust's camelCase serde contract.


## Manual-driven interface redesign — 2026-12-21
- Branch `feat/interface-redesign` now preserves the latest frontend functional foundation (`910b900c7b8e7f90d017c62798304d68299d5b80`) and layers the manual-driven shell redesign on top.
- Full 77-page manual page coverage and design decisions: `docs/project/INTERFACE-REDESIGN.md`.
- Completed in this pass: primary workspace tabs in the global toolbar, persistent output-status shortcut, compact scene snapshot rack, tighter Setup/Control layout styling.
- Existing functional project, GDTF import, patch validation, profile-driven programmer, groups, snapshots, Show Builder editor and local Touch trigger safety are retained.
- Still not implemented: manual-style 2D stage/channel map, actual scene banks and playback, full feature programmer, FX editors/racks, live mixer, multitrack Super Scenes, full Touch control palette/remote, mapping adapters and capability-gated hardware tools.
- Validation pending for this redesign commit; native runtime and hardware tests remain separate requirements.

- Additional Setup visual increment: 512-channel universe occupancy map and 2D fixture layout preview added; selection is linked to the existing patch list. Stage coordinates remain derived from patch order and are not persisted.


## Canonical audit status — 2026-12-21

The detailed gap inventory and implementation order are maintained in `IMPLEMENTATION-AUDIT-2026-12-21.md`. This section supersedes contradictory older summary lines above.

- Setup: project/profile import, single-fixture patching, patch validation, 512-slot occupancy map, patch-order stage preview, Grid/List patch views and basic groups are present. Persistent stage placement, fixture properties/limits, bulk patch generators and advanced selection tools remain open.
- Control: profile-driven 8/16-bit programmer, logical-attribute selection, offline preview, explicit live submission, manual DMX and snapshot capture/recall are present. Feature tabs, raw-channel enable semantics, fan/Beam tools, real banks, playback, HTP/LTP and release semantics remain open.
- Show Builder: cue metadata editor only. No playback engine and no Super Scene timeline.
- Effects: not implemented.
- Super Scenes: not implemented.
- Touch: local scene-button prototype only. No general widget palette, mapping model or remote server.
- MIDI/OSC/keyboard, BPM/audio sync, Live Mixer, visualizer, DMX levels monitor, standalone and hardware manager: not implemented.
- Output adapters: code exists for Virtual, Art-Net unicast, sACN and buffered ENTTEC DMX USB Pro. Physical/network interoperability remains unverified; Open DMX USB is not implemented.
- CI: previous redesign-base run exposed an incorrect Rust test type path; corrected in the audit branch. Cross-platform rerun is required before marking the fix tested.
- Setup UI increment in this audit: added a working Grid/List switch for fixture patch presentation.

- Control follow-up: added semantic programmer filters for All, Dimmer, Color, Position, Gobo, Beam, Focus and Other. These classify existing profile channels by channel/logical-attribute names; dedicated feature widgets and channel contribution semantics are still open.
- Setup follow-up: added Grid/List patch views over the same validated fixture patch collection.


- Setup update (schema v2): fixture positions and 2D rotation are now persisted, validated and migrated from schema v1. The stage supports drag/drop placement and 45-degree rotation; snap/grid, pan/zoom, marquee/lasso, align/distribute and advanced fixture properties remain open.



- Added sequential multi-fixture patching with a validated count (1–128). Fixtures are allocated by footprint, advance to the next universe when the remaining slots cannot fit another fixture, and the complete proposed project is validated before it is committed to UI state.
- Added Shift-click stage multi-selection plus Align Left, Align Center and Distribute X. Alignment writes normalized placement coordinates back into the project layout; operations only affect selected fixtures in the currently viewed universe.

- Native engine increment: added a pure deterministic fixture-control interpolation primitive for 8/16-bit cue fades with tests. It is not connected to Show Builder transport; cue sequencing, timing scheduler, HTP/LTP merge and release remain unimplemented.

- Added configurable stage snap-to-grid on drag placement (normalized 2.5% increments); the operator can turn snapping off for free placement.


## Programmer contribution semantics — 2026-12-21

- FE-02 channel contribution ON/OFF: Implemented in the profile-driven programmer. A channel becomes active when its value is edited or when its explicit ON/OFF control is enabled.
- Disabled physical channels are omitted from submitted programmer controls, so the native renderer uses the fixture profile's declared defaults for those channels.
- Scene capture stores only active contributions; scene recall and local Touch recall restore the active contribution set. Live Touch submits only saved scene values.
- This is not a full HTP/LTP programmer, priority/merge system, fixture-wide group programmer, fan control or Beam On implementation.
- Current CI validation is pending; Windows desktop runtime and physical DMX tests remain outstanding.


### Live effect transport increment

- Added a native Tauri command that evaluates enabled effect definitions against fixture profiles, merges them above programmer controls (priority 110 versus 100, LTP), compiles full universe frames, and atomically submits the batch through the existing output scheduler.
- Added explicit START LIVE EFFECTS confirmation and STOP EFFECTS controls. The UI sends one sequential update approximately every 40 ms (25 Hz target), using monotonic elapsed time. The native output scheduler remains responsible for the actual refresh cadence.
- Output stop and component unmount cancel the loop. The loop checks output health before each submission; evaluation, merge, or submit errors stop playback and surface an error.
- STOP EFFECTS intentionally leaves the last submitted look on output. STOP OUTPUT remains the separate action to stop the backend. No blackout is implied.
- Effects currently override matching programmer channels through a higher-priority LTP layer. Multiple effect definitions writing the same physical channel are rejected. This does not yet provide independent concurrent programmer/scene/show/effect source layers or selectable HTP/LTP per attribute.
- The current kind field is persisted as Value/Curve metadata; both currently use the same normalized waveform evaluator. BPM sync, Colour/Chaser/Move-specific models and physical hardware acceptance remain outstanding.


## Phase 5–7 implementation snapshot — 2026-12-26

- **Phase 5 audit finding and correction:** CI run 52012590088 showed the Tauri handler registered `render_and_submit_effect_controls` without a corresponding command function. The native command has now been implemented on the Phase 5 branch and is inherited by Phase 6/7. It validates elapsed time, evaluates enabled effects, merges programmer (priority 100) and effects (priority 110, LTP), renders universe frames and submits an atomic scheduler batch. The previous run remains failed evidence; a fresh run on the corrected head is required.
- **Phase 5 still open:** independent scene/show/effect layers, selectable HTP/LTP, BPM sync, specialised Colour/Chaser/Move models, dedicated Curve editor and physical hardware acceptance remain outstanding.
- **Phase 6:** added backwards-compatible `show_tracks` and `ShowClip` persistence. Clips reference saved scenes and carry millisecond start, duration and fade-in values. Native project validation checks IDs, scene references, positive duration, fade bounds and end-time overflow. Show Builder now renders separate timeline lanes, supports adding sequential cue snapshots to a lane and removing clips. Drag/resize, zoom/snap, overlapping clip playback, mappings and remote Touch remain open.
- **Phase 7:** scheduler exposes a read-only snapshot of its active universe frames. The desktop monitor displays 512 channel levels per active universe. Operator can capture up to 1000 in-memory snapshots and replay them only to a running Virtual backend after confirmation; replay can be cancelled. Recordings are not yet persisted, and this software monitor is not a physical DMX analyser.
- **Validation boundary:** frontend and Rust CI must pass on the latest Phase 7 head. No local desktop launch, Windows runtime, or physical USB/network acceptance is claimed.
