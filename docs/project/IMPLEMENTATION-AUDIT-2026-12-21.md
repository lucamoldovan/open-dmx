# Implementation audit — 2026-12-21

**Branch:** `feat/interface-redesign`  
**Reference baseline:** Daslight 5 User Manual (77 pages), summarized in `INTERFACE-REDESIGN.md`.  
**Audit scope:** frontend implementation, project persistence contract, native command surface, output adapters, and current CI evidence.  
**Important:** this is a code/repository audit. It is not a Windows runtime, DMX hardware, Art-Net node, sACN receiver, or USB device test.

## Executive summary

The repository has a real native output foundation and a working first-pass operator workflow, but it is not yet a Daslight-equivalent lighting desk. The UI currently exposes project/profile import, patching, groups, channel-level fixture programming, offline preview, explicit frame submission, manual 512-slot control, scene snapshots, cue-list editing, and local scene-button Touch triggers. The current Show Builder is metadata only; it has no playback engine. Scene snapshots are not scene banks. Touch is not a general-purpose control-surface editor and has no remote transport.

The main architectural gap is that the project schema stores only fixture profiles, patches, groups, scene snapshots, show cues, and Touch pages with scene buttons. It has no persistent stage coordinates, fixture property overrides, scene-bank/effect model, multitrack timeline, automation lanes, MIDI/OSC mapping model, or Touch widget model. Those features need domain and native-engine work, not cosmetic controls.

## Verified implementation inventory

| Area | Present in branch | Audit result |
|---|---|---|
| Desktop shell | React 19, TypeScript, Vite, Tauri 2, Rust | Implemented foundation; local packaged runtime not verified |
| Project lifecycle | Versioned JSON, native validation, atomic save/load commands | First pass; UI still uses manually entered file paths rather than native file dialogs |
| Fixture library | GDTF archive import, canonical profiles/modes, warning reporting | Partial importer; unsupported GDTF constructs remain |
| Fixture patching | Profile/mode, universe/address, overlap validation, 512-slot occupancy map | First pass; no fixture-count/index generator, Matrix/Strip generator, drag patching, or bulk patch workflow |
| Fixture arrangement | Patch-order 2D preview | Preview only; positions are not persistent or editable |
| Fixture properties | Profile details JSON inspector | No editable per-fixture flags, pan/tilt invert/swap, movement limits, beam preview or fade/dimmer designations |
| Fixture groups | Persisted groups and membership editor | Basic selection sets; no named multi-selection tools or advanced selection operations |
| Programmer | Profile-driven 8/16-bit channels, logical-attribute selector and semantic feature filters | Functional first pass; feature filters classify channels by names/attributes. No dedicated XY/color widgets, channel contribution ON/OFF, fan, Beam On/Centre, Blind Edit or raw-fader enable semantics |
| Preview/output | Native fixture-frame compiler and offline preview command; explicit live submission | Live frame submission exists; no priority-aware scene merge or multi-source HTP/LTP engine |
| Manual DMX | 16 pages of 32 staged channels, full-frame submit with acknowledgement | First pass; it can overwrite other values in that universe by design |
| Scenes | Capture, recall to programmer, delete snapshots | Snapshot storage only; no bank model, trigger/edit separation, playback, release or timing |
| Show Builder | Persistent cue order, scene references, duration/fade metadata, reorder/delete | Editor only; no transport, deterministic fades, loop, jump, or multitrack arrangement |
| Effects | None | Static, Steps, Colour FX, Chaser, Move, Value, Curve, Mappings and Colour Mappings absent |
| Super Scenes | None | No tracks, blocks, audio assets, waveform, automation, snap/zoom/loop or playback |
| Live Mixer | None | No group/all dimmer, hue, saturation, strobe or flash mixer |
| Touch | Persistent pages and scene buttons; safe local preview/live-arm behavior | Limited prototype; no Label/Image/Fader/Dial/Wheel/Colour Wheel/XY widgets, mapping model, resizing or remote server |
| MIDI / OSC / keyboard | None | No mapping engine or device input integration |
| BPM / sync | None | No tap tempo, pulse, audio sync, MIDI Clock or Ableton Link |
| Hardware tools | Network interface inventory, Art-Net discovery, serial port inventory | Partial; no DMX levels monitor, firmware manager, standalone tools or visualizer |
| Output adapters | Virtual, Art-Net unicast, sACN, ENTTEC DMX USB Pro | Code present; physical/network interoperability not verified. Open DMX USB host-timed driver is not implemented |
| Input / RDM | Deferred | Correctly not advertised as available |

## Risks and defects found

1. **CI failure on the redesign base.** Rust tests referenced `open_dmx_output_sacn::LocalIpv4Address`, but that type belongs to the shared `open_dmx_network_interfaces` crate. Corrected the test to use the shared type and moved the import into the test module. Removed two unused imports surfaced by the same run.
2. **Feature tracker drift.** Earlier tracker sections still said the programmer/control was not started, while later entries described it as implemented. This audit supersedes the older status wording; the tracker must be maintained as one canonical status table going forward.
3. **Project model is too narrow for the remaining manual workflows.** Do not add front-end-only fake controls for stage positions, scene playback, FX or timeline features. Add versioned project types, validation and native engine behavior first.
4. **No persistent fixture layout.** The current stage layout is generated from patch order and is explicitly not saved. A project schema extension and backward-compatible migration are required.
5. **No deterministic cue engine.** Browser timers must not be used for DMX scheduling. Cue timing, fade interpolation, release, priority and merge behavior belong in Rust.
6. **No complete Windows verification.** The CI Windows Rust test job failed on the same shared-type reference. The frontend build succeeded in that run. A local Windows desktop launch and hardware check remain outstanding.
7. **Output safety.** Preserve explicit arming for network/physical output and live Touch. Do not silently auto-start output or transmit on workspace navigation.

## Implementation plan (dependency order)

### A. Stabilize and make Setup genuinely editable
- Fix and re-run cross-platform CI.
- Extend the project schema with fixture placements and validated fixture-property overrides; migrate schema 1 without losing existing shows.
- Add drag/drop stage positioning with snap/grid, pan/zoom, marquee/lasso selection, select/invert/every-Nth, index ordering, align/distribute and saved named selections.
- Add fixture Grid/List patch modes, count/index patching and Matrix/Strip generators.
- Add a proper fixture inspector for supported channel flags, dimmer/fade behavior, pan/tilt inversion/swap and movement limits. Unsupported profile data must be reported, not silently discarded.

### B. Build the real programmer and scene-bank model
- Add feature-aware programmer groups (Dimmer, Color, Position, Gobo, Beam, Focus, Other) derived from fixture attributes.
- Add raw channel faders with explicit channel contribution/enable state; implement Beam On/Off/Centre and linear fan.
- Add Edit/Blind Edit/Live modes, programmer reset and temporary override model.
- Replace the snapshot-only rack with persisted banks, scene records, trigger/edit separation and scene properties/contents/advanced inspector.
- Define deterministic HTP/LTP/priority/release merge semantics in Rust and test them independently from UI.

### C. Implement scene engines in increments
- Static and Steps first, including validated timing and fade behavior.
- Then Colour FX, Chaser FX, Move FX, Value FX and Curve FX.
- Then spatial Mappings and Colour Mappings.
- Implement effect assignment/racks, speed/phase/size/position, reverse/pause/bounce, loops and BPM sync.
- All timing and output composition remain in the native engine.

### D. Super Scenes / show playback
- Add multitrack scene/audio timeline model, track constraints, block placement, trim, fade, loop, snap and zoom.
- Add audio asset management and waveform decoding.
- Add automation lanes only with explicit parameter targets and validated ranges.
- Build a deterministic native transport with seek/play/stop/loop and cue-to-frame scheduling.

### E. Touch, integrations and remaining tools
- Generalize Touch from scene buttons to typed widgets: Label, Image, Button, Fader, Dial, Incremental Wheel, Colour Wheel and XY Grid.
- Add persistent grid geometry, resize, mapping targets, edit/run modes and authenticated LAN remote transport.
- Add MIDI note/CC, OSC, keyboard mappings, feedback and MIDI watcher.
- Add BPM/pulse sources, tap tempo, audio sync, MIDI Clock and Ableton Link behind capability checks.
- Add Live Mixer, DMX levels monitor, visualizer, standalone/hardware manager only when the corresponding native capabilities exist.

## Work completed during this audit

- Fixed the incorrect shared network-interface type in the Art-Net discovery unit test.
- Removed the now-unused imports found by CI.
- Added a Grid/List toggle to the fixture patch workspace. Grid and List operate on the same persisted patch collection; neither changes patch addresses or fixture data.
- Added semantic programmer feature filters (All, Dimmer, Color, Position, Gobo, Beam, Focus, Other), classified from channel and logical-attribute names. These are filters over the existing generic channel controls, not yet dedicated color/XY/beam widgets.
- Kept the 512-slot universe map and stage preview linked to the selected patch.
- No fake playback/effect/timeline controls were introduced.

## Acceptance gates

A feature is not marked Tested until:
- its project serialization and validation tests pass;
- its native engine tests pass where timing/output is involved;
- frontend type-check/build passes;
- CI passes on Windows, macOS and Linux;
- manual UI workflow is exercised;
- hardware/network behavior is separately verified when applicable.



## Follow-up audit and implementation — 2026-12-21

### Persistent fixture stage layout (schema v2)

The project schema has been advanced from version 1 to version 2. A new `fixture_layout` collection stores fixture placements using normalized integer coordinates (0–10000) and rotation degrees (0–359). Validation rejects duplicate placements, references to unpatched fixtures, out-of-range coordinates and invalid rotation values.

- Schema v1 projects are migrated in memory to schema v2 with an empty layout; existing patches, groups, scenes, cues and Touch pages are retained.
- Schema v0 migration remains supported.
- New projects are created with schema version 2.
- Setup now renders the stage as a 2D canvas; fixtures can be dragged to reposition and the selected fixture can be rotated in 45-degree increments.
- Positions are persisted on the next project save. Unplaced fixtures retain a deterministic patch-order starting arrangement.
- Removing a fixture also removes its placement, group membership and channel values from saved scenes, preventing invalid references.

### Remaining limitations of this increment

This is a functional 2D placement editor, not the complete Daslight stage editor. Grid snapping, pan/zoom, marquee/lasso selection, align/distribute, fixture property overrides, movement limits, fixture-count/index patching and Matrix/Strip generators remain open. Rotation currently affects the 2D fixture tile only; it does not change fixture pan/tilt output or create a 3D orientation model.

### Validation status

Rust unit tests were added for placement round-trip, invalid coordinates, missing fixture references and schema-v1 migration without the new field. The GitHub Actions workflow is configured for pushes to `feat/**`, but no workflow run was returned for the latest commits through the repository connector. These tests are therefore added but not yet confirmed passing. Windows runtime and physical DMX testing remain outstanding.


### Additional Setup increment — multi-patch and stage arrangement

- Added sequential multi-fixture patching with a validated count (1–128). Fixtures are allocated by footprint, advance to the next universe when the remaining slots cannot fit another fixture, and the complete proposed project is validated before it is committed to UI state.
- Added Shift-click stage multi-selection plus Align Left, Align Center and Distribute X. Alignment writes normalized placement coordinates back into the project layout; operations only affect selected fixtures in the currently viewed universe.

The count patcher is sequential, not a Matrix/Strip generator: it does not yet create row/column geometry, fixture indexing rules or per-fixture offsets. Stage selection is a first multi-selection pass; lasso, select/invert/every-Nth, Y distribution and snap-to-grid remain open.


## Native playback foundation — deterministic interpolation primitive

The Rust fixture engine now exposes a pure interpolation function for transitioning between two programmer states at a caller-supplied elapsed time. It handles 8-bit and 16-bit values, clamps elapsed time to the fade duration, applies zero-duration transitions immediately, and holds channels omitted from either partial look rather than implicitly zeroing them. Unit tests cover start/mid/end, 16-bit values, partial looks and zero-duration behavior.

This is **not yet a show playback engine**: there is no native transport, clock/tick loop, cue sequencing, scene-bank state, HTP/LTP merge, priority, release, pause/seek/loop or UI transport. The primitive is deliberately pure so a future deterministic native transport can own timing without browser timers.


### Stage editor follow-up
- Added configurable stage snap-to-grid on drag placement (normalized 2.5% increments); the operator can turn snapping off for free placement.
Pan/zoom, marquee/lasso selection, select/invert/every-Nth, Y distribution and full fixture property editing remain open.


The interpolation primitive also rejects duplicate controls for the same physical channel in either source look, and a dedicated test covers transitions where the logical attribute index changes while the physical channel remains the same.
