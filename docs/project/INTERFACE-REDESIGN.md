# Interface redesign — Daslight 5 manual analysis

**Branch:** `interface-redesign`  
**Reference:** Daslight 5 User Manual, 77 pages (`276938_m(1).pdf`)  
**Scope of this increment:** desktop workspace composition and interactive UI prototype.  
**Status:** UI prototype in progress; demo data is not connected to the Rust project/fixture/scene engine.

## Design target

Reconstruct the information architecture and interaction patterns visible in the manual, not a generic dashboard. Keep Open DMX branding and original implementation. Use a dense dark operator-console layout, compact typography, narrow separators, tabbed workspaces, color-coded scene identities and contextual inspector panels. Avoid copying Daslight logos or proprietary imagery.

## Page-by-page manual review

| PDF pages | Topic | UI / behavior extracted |
|---|---|---|
| 1–2 | Cover and contents | Manual structure and chapter boundaries. |
| 3–4 | Installation and device detection | Setup dependencies, device discovery prompt, settings entry point. |
| 5–6 | Quick-start fixture setup | Profile/mode selection, patch grid, universe/address/count/index, groups, selections and fixture positioning. |
| 7–8 | Quick-start programming | Feature vs raw-fader controls, channel enable semantics, linear fan and fan-from-centre. |
| 9–10 | Scene creation and Super Scenes | Bank tabs, add-bank/add-scene, separate trigger/edit affordances, effect type inspector, multitrack timeline. |
| 11–13 | Live control, mappings, mixer | Scene transport, BeatGO/BPM/Pulse, mapping workflow and per-group Live Mixer. |
| 14–15 | Touch quick start and remote | Grid editor, control palette, edit mode, mapping workflow, LAN remote concept. |
| 16–17 | DMX introduction | 512-slot universes, channel footprints, fixture addresses, USB/Ethernet/network output. |
| 18–19 | Daslight 5 changes | Setup/Control/Touch model, fixture limits, real-time FX, Super Scenes and live mixer. |
| 20 | Fixture profiles | Profile metadata: fixture, channel and preset information; SSL2 profile source. |
| 21–22 | Patching | Library search/refresh/import, grid/list, universe selector, address/count/index, patch action, matrix/strip generation and mixed fixture groups. |
| 23–24 | Fixture properties | Expandable channel rows, fade/dimmer flags, min/max, pan/tilt invert/swap, dimmer/movement limits and beam preview. |
| 25–28 | Fixture arrangement | 2D fixture representation, zoom/fit, rectangle/lasso/drag-over selection, select-all/invert/every-Nth, index order, shape spreading, matrix order, alignment/distribution and named selections. |
| 29–32 | Fixture programming | Beam On/Off/Centre, profile-aware Features, raw 0–255 faders, ON/OFF channel contribution, Edit/Blind Edit, XY and color controls, linear fan. |
| 33–34 | Banks and scene types (part 1) | Bank/scene creation, rename/duplicate/delete/reorder, scene trigger vs edit selection, Static, Steps and Colour FX. |
| 35–36 | Scene types (part 2) | Chaser FX, Move FX path editing, Value FX, Curve FX, Mappings and Colour Mappings; absolute/relative modes. |
| 37–39 | Effect assignment and racks | Fixture/beam assignment, Feature assignment and ranges, effect racks, independent target sets and relative-mode compatibility. |
| 40–42 | Scene inspector and advanced behavior | Properties/Contents/Advanced tabs, live dials, playback position/direction, sync, duration/fades, priority, loops/jump, release/protect and flash modes. |
| 43–46 | Super Scenes | Multitrack timeline, scene/audio blocks, no overlap within same track, insert/drag/drop, loop/truncate/fades, zoom, snap, lock/hide, play/end markers, dimmer/phasing/volume automation and waveform. |
| 47–48 | Live control | Concurrent scene merging, priority and last-triggered tie-break, trigger buttons, bank collapse and previous/next. |
| 49–50 | Live editing | Temporary overrides, reset actions and snapshots; separate from permanent scene contents. |
| 51–56 | MIDI mapping | Mapping mode, input/output device, notes/CC, button modes, fader/dial modes, ranges, invert, increment and feedback. |
| 57–58 | DMX input and dry contact | Capability-dependent mapping of incoming DMX and physical contact ports. |
| 59 | OSC and keyboard mapping | OSC over UDP/IP and keyboard trigger mapping. |
| 60–61 | BPM/audio synchronization | Tap tempo, audio pulse threshold, MIDI Clock/Ableton Link, BeatGO divisions, scene live dials. |
| 62–63 | Live Mixer | Per-group and All mixers: dimmer, hue, saturation, reset color, strobe/frequency, full, exclusive full, blackout, flash, exclusive flash and global transport. |
| 64–66 | Touch editor | Page management, zoom/fit, detached window, edit mode, eight control types, resize/overlap rules, context operations and function mapping. |
| 67 | Remote Touch | LAN instance discovery, responsive phone/tablet layout and remote button/fader/dial/page control. |
| 68–69 | 3D visualizer | Separate Easy View 2 window, import patch, build view, object transforms, snapping, render settings and DMX input view. |
| 70 | Hardware Manager and DMX levels | Device maintenance/firmware and real-time 512-slot DMX monitor. |
| 71–73 | Standalone | Capability-gated device memory, zones, zone priority/LTP, write/read/test, port triggers, loops/jumps and calendar/sunrise triggers. |
| 74–75 | MIDI watcher and global UI | MIDI input/output monitor, project file commands, input indicators, workspace lock and CPU load. |
| 76–77 | DMX and Art-Net devices | Device list, active state, port direction/universe routing, Art-Net target/broadcast and virtual devices. |

## Workspace composition decisions

### Global shell
- One compact top toolbar contains project identity, GO/BPM/Pulse, utility icons, output state and the three primary workspaces.
- Setup, Control and Touch are direct tabs as in the manual; do not put these workspaces behind a generic admin sidebar.
- Keep output/device state visible globally. A real engine status must replace the current prototype label when integrated.
- The prototype currently displays clearly labeled demo project/sample state and does not transmit DMX.

### Setup
- Left library rail: Profiles / Matrix / Strip, search, import/refresh affordances and patch options.
- Main patch canvas: universe selector and 512-channel grid with occupied fixture spans; Grid/List switch.
- Lower split: 2D fixture stage view and contextual fixture properties/limits.
- Fixture stage: indexed fixtures, selected state, zoom/fit/navigation toolbar and groups/selections.
- Patch controls are prototype interactions. Actual SSL/GDTF import, validated footprint allocation, grouping and persistence must be wired to domain commands before release.

### Control
- Upper scene rack: bank tabs, bank transport, add-bank/add-scene, dense scene buttons with separate play and edit/select targets.
- Lower programmer: Edit/Live mode, Beam On/Off/Centre tools, group/fixture selector, 2D fixture stage, profile-driven feature tabs and raw faders.
- Right contextual inspector: Properties, Contents, Advanced.
- Optional Live Mixer panel uses per-group strips and a global All strip.
- Scene bank stacking is represented in the prototype; playback/priority/merge must be implemented in Rust before real output is enabled.

### Touch
- Page tabs and add page, zoom/fit and edit toggle.
- Grid canvas and eight-control palette: Label, Image, Button, Fader, Dial, Incremental Wheel, Colour Wheel and XY Grid.
- Prevent overlap and persist control geometry/mappings when connected to project model.
- Remote operation requires authenticated local-network control; do not expose an unauthenticated control endpoint.

## Implementation boundary

The current UI branch is a visual/interaction prototype:
- Setup fixture patching and controls mutate React demo state only.
- Control scene play/edit and fader changes are not sent to Rust.
- Scene types are labels and inspector affordances, not yet effect engines.
- Super Scene timeline, mapping configuration, real MIDI/OSC, device discovery, project persistence and remote Touch are future integration tasks.
- Existing Rust output implementation must remain the sole owner of DMX scheduling. Do not introduce JavaScript DMX timers.

## Planned implementation order

1. **UI shell and reference layout** — Setup/Control/Touch proportions, panel hierarchy, dense control styling.
2. **Project and fixture domain integration** — real fixture profile import, patch validation, groups/selections, stage positions and limits.
3. **Programmer and scene model** — feature resolution, raw channel semantics, Static/Steps, edit/blind/live modes.
4. **Scene rack and playback engine** — banks, scene merge, priority, release, loops and deterministic output frames.
5. **Effect engines** — Colour, Chaser, Move, Value, Curve, Mappings, Colour Mappings and racks.
6. **Super Scenes** — real timeline, audio assets and automation.
7. **Mappings and synchronization** — MIDI, DMX input (if enabled in scope), dry contact, OSC, keyboard, BPM and Pulse.
8. **Touch and remote** — persistent editor, mapping model and authenticated responsive remote client.
9. **Professional tools** — DMX monitor, MIDI watcher, visualizer integration, hardware manager and capability-gated standalone.

## Fidelity notes / open questions
- Manual screenshots are reference screenshots, not pixel-measured source design assets. Match relative panel hierarchy and interaction semantics first.
- Exact proprietary FX algorithms and .dvc file format are not documented. Do not claim compatibility without verified tests.
- Device-specific standalone, dry-contact, DMX input and hardware-manager capabilities must be queried from real drivers.
- Exact visual dimensions, fonts and colors should be calibrated against screenshots/running reference software at a fixed desktop resolution.
