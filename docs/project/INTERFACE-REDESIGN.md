# Interface redesign — Daslight 5 manual analysis

**Branch:** `feat/interface-redesign`  
**Reference:** Daslight 5 User Manual, 77 pages.  
**Baseline:** latest `feat/frontend-functional-completion` commit `910b900c7b8e7f90d017c62798304d68299d5b80`, preserving project persistence, GDTF import, fixture patch validation, programmer preview/submission, groups, scene snapshots, Show Builder and local Touch behavior.

## Page-by-page review map

| Pages | Subject | Extracted requirements / UI evidence |
|---|---|---|
| 1–2 | Cover / contents | Establish chapter order and primary workspaces. |
| 3–4 | Installation / device detection | Install main app, fixture profiles, visualizer and hardware utility; detect device and manage connection in settings. |
| 5–6 | Fixture setup quick start | Profiles, modes, patch by drag/drop or address/count/index; fixture groups and selections; fixture index order; 2D placement. |
| 7–8 | Fixture programming quick start | Features vs raw faders; Beam On; channel ON/OFF contribution semantics; linear fan from start/centre. |
| 9–10 | Scene creation / Super Scenes | Banks, scene add/edit/trigger distinction, effect types, multitrack timeline with scene and audio tracks. |
| 11–13 | Live control quick start | Scene transport, Off/BeatGO/BPM/Pulse, mapping workflow and group/All Live Mixer. |
| 14–15 | Touch quick start / remote | Grid editor, edit mode, control palette, automatic/manual mapping and LAN remote. |
| 16–17 | DMX introduction | 512 slots per universe, channel footprints, address planning, USB/Ethernet output. |
| 18–19 | Daslight 5 overview | Setup/Control/Touch model and new feature overview. |
| 20 | Fixture profiles | Profile metadata, channels, presets, SSL profile source. |
| 21–22 | Patching | Search/import/refresh profile library; Grid/List patch views; universe, address, count, index; Matrix/Strip generators; mixed fixture groups. |
| 23–24 | Fixture properties | Channel flags, fade/dimmer designations, min/max, pan/tilt inversion/swap, movement limits and beam preview. |
| 25–28 | Fixture arrangement | 2D shapes, zoom/fit, rectangle/lasso/line selection, invert/every-Nth, index ordering, spread shapes, matrix order, align/distribute and named selections. |
| 29–32 | Programming controls | Feature tabs, raw faders, Beam On/Off/Centre, Edit/Blind Edit, XY and color controls, channel enable semantics and linear fan. |
| 33–34 | Banks / Static, Steps, Colour FX | Bank and scene operations, separate trigger/edit affordance, static looks, timed steps, multi-color palettes and color effect parameters. |
| 35–36 | Chaser, Move, Value, Curve and Mapping effects | Fixture-index chasers, editable movement paths, value/waveform modulation, spatial mapping and color mapping. |
| 37–39 | Effect assignment/racks | Assign fixtures and Features/ranges to effects; rack stacking and relative-mode compatibility. |
| 40–42 | Scene properties / advanced | Properties, Contents, Advanced; speed/phase/size/position, reverse/pause/bounce, duration/fades, BPM sync, priority, loops/jump/release. |
| 43–46 | Super Scenes | Multitrack scene/audio timeline, block editing, no overlap within same track, snap/zoom/loop, audio waveform and dimmer/phasing/volume automation. |
| 47–48 | Live scene playback | Trigger scene vs edit selection, bank collapse, previous/next, multiple active banks. |
| 49–50 | Live edits / snapshots | Temporary overrides vs permanent edits; reset selected/all; save adjusted values or snapshot all/adjusted values. |
| 51–56 | MIDI | Device setup, mapping overlays, note/CC mappings, target modes, Push/Toggle/Flash, absolute/incremental/relative ranges, invert, loop and feedback. |
| 57–58 | DMX input / dry contact / OSC | Capability-gated external input mapping, port mapping, OSC UDP input/output and destination. |
| 59 | Keyboard mapping | Select software function then bind keyboard shortcut; mapping list/editing. |
| 60–61 | BPM / audio sync | Tap tempo, audio peak sync, MIDI Clock, Ableton Link, beat divisions and pulse threshold. |
| 62–63 | Live Mixer | Per-group and All mixers, dimmer, hue, saturation, reset color, strobe/frequency, full/blackout/flash and mapping. |
| 64–66 | Touch editor | Page management, grid zoom/fit, detached window, edit mode, Label/Image/Button/Fader/Dial/Incremental Wheel/Colour Wheel/XY Grid, resizing and mapping. |
| 67 | Remote Touch | Discover instances on LAN, connect, responsive phone/tablet operation. |
| 68–69 | 3D Visualizer | Separate visualizer, import patch, add/move/rotate/scale models, snapping and render settings. |
| 70 | Hardware Manager / DMX levels | Device maintenance/firmware and real-time channel monitor. |
| 71–73 | Standalone | Capability-gated memory, zones, LTP, write/read/test, port triggers, loops and calendar/sunrise scheduling. |
| 74–75 | MIDI watcher / miscellaneous UI | MIDI message monitor, project commands, input indicators, lock and CPU indicator. |
| 76–77 | DMX / Art-Net devices | Device status, port direction/universe routing, Art-Net target/broadcast and virtual devices. |

## Decisions

1. **Keep the real functional foundation.** The redesign branch is based on the newest frontend-completion branch, not the older Overview-only shell. Project persistence, GDTF import, patch validation, profile-driven programming, groups, scene snapshots, Show Builder and local Touch behavior must not be discarded for a static mockup.
2. **Use a top-level operator toolbar.** Setup, Control, Show Builder and Touch are direct tabs. Output/device status remains globally visible; Overview/output configuration is reached from the output indicator.
3. **Setup hierarchy.** Compress project and profile management into a left-side workflow rail; patching and group operations occupy the main area. Next visual increment must add the manual's universe/channel grid, Grid/List mode, 2D stage, fixture position and properties/limits inspector.
4. **Control hierarchy.** Scene snapshots become a compact bank-like rack above the programmer. Programmer remains profile-driven and preserves 8/16-bit and multiple logical-channel behavior. The next increment must add real scene banks, distinct trigger/edit controls, feature tabs, raw-fader enable states and contextual Properties/Contents/Advanced inspector.
5. **Show Builder is not yet Super Scenes.** Existing cue list stores cue order, duration and fade metadata only. It is not a multitrack timeline and must not be represented as one until the native timeline/automation engine exists.
6. **Touch remains a local editor prototype.** Current saved scene buttons are not the complete eight-control Touch editor and there is no remote server. Future remote control must be authenticated.
7. **Rust owns DMX timing.** React may request commands and display diagnostics; never add browser timers to schedule DMX output.
8. **Truthful capability states.** UI affordances for effects, DMX input, dry contact, standalone, RDM, visualizer and hardware maintenance must be disabled or capability-gated until their engine/driver exists.

## Current implementation state

- Preserved the real project/fixture/output workflow from `feat/frontend-functional-completion`.
- Moved primary workspace navigation into the global toolbar and added a persistent output-state shortcut to the existing Overview.
- Tightened panel spacing and made Setup/Control denser; changed saved scene snapshots to a compact rack-like grid.
- No scene playback/effect engine or multitrack Super Scene engine is claimed.
- The current patch remains an intermediate visual pass. The 2D fixture stage, universe patch grid, scene bank/effect editors and full Touch palette are follow-up implementation work.

## Next implementation order

1. Setup visual: profile browser, universe channel map, fixture grid/list, 2D stage, selection tools, groups and fixture property/limit inspector.
2. Control visual/domain: banks and scene buttons, trigger/edit separation, profile-driven Features, raw fader ON/OFF semantics, Edit/Blind Edit/Live modes and inspector.
3. Native scene model/playback: per-bank playback, deterministic channel merge, priority and release semantics.
4. Real scene editors: Static, Steps, Colour FX, Chaser FX, Move FX, Value FX, Curve FX, Mappings and Colour Mappings.
5. Super Scenes: real multitrack timeline, audio assets, automation, snap/zoom/loop and playback.
6. MIDI/OSC/keyboard and other mapping adapters; BPM/pulse sources; Live Mixer.
7. Touch eight-control editor, mapping model and authenticated remote operation.
8. Capability-gated hardware manager, DMX levels, visualizer and standalone tools.

## Fidelity limits

The manual does not specify exact pixel metrics, proprietary FX formulas, .dvc serialization, private device protocols or universal hardware capabilities. Match relative panel hierarchy and interaction semantics; calibrate dimensions against screenshots at a fixed desktop resolution. Do not copy Daslight branding or proprietary assets.


## Audit correction — 2026-12-21

The implementation audit in `IMPLEMENTATION-AUDIT-2026-12-21.md` is the current source of truth for feature status. The previous "Current implementation state" and "Next implementation order" sections describe an earlier point in the work and are superseded where they conflict.

Since the first pass:
- Added the 512-slot universe occupancy map and patch-order 2D fixture preview.
- Added a Grid/List toggle for the fixture patch collection. Both views use the same validated project patches.
- Confirmed the stage preview still does not persist coordinates.
- Audited the project schema and native command surface: scene snapshots and cue metadata exist, but no scene playback, effects, multitrack Super Scenes or Touch widget/mapping engine exists.
- Corrected the Art-Net discovery unit test to use the shared network-interface type after CI exposed the wrong crate path.

The audit document contains the dependency-ordered remaining work and acceptance gates.

## Follow-up UI increment — 2026-12-21

- Setup patch list now has List and Grid presentations, both backed by the same validated project patch collection.
- Fixture programmer now has All, Dimmer, Color, Position, Gobo, Beam, Focus and Other filters. Classification is inferred from profile channel/logical-attribute names; controls remain generic 8/16-bit sliders and numeric fields until dedicated feature widgets are implemented.
