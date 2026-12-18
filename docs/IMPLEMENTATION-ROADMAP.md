# Open DMX — Initial Implementation Roadmap (Historical Planning Reference)

This document was written before the product owner approved React + TypeScript, Tauri 2 and Rust. It remains useful as a feature/workflow planning reference, but it is not the active milestone tracker. The current implementation status and sequencing are maintained in [docs/project/ROADMAP.md](project/ROADMAP.md), and the approved technical baseline is in [Final Pre-Coding Architecture](project/FINAL-PRE-CODING-ARCHITECTURE.md).

## 1. Product goals

Build a professional DMX lighting control application with:
- A fixture-profile-driven patch and stage setup workflow.
- A live programming and playback console.
- A reusable scene/effect engine.
- Reliable deterministic DMX output.
- External controller integration.
- A customizable Touch surface and remote operator client.
- Advanced timeline, visualizer and standalone features as later modules.

The target is functional and workflow fidelity, not copying proprietary code, visual assets or branding.

## 2. UI/UX specification

### 2.1 Global application shell

Use a compact desktop-first console layout:
- Top bar: project name, dirty/saved state, file actions, workspace tabs, output/device status, BPM and lock.
- Main area: resizable docks and workspaces.
- Status area: active universe, device connection, output state, warnings and diagnostics.

The primary workspaces are Setup, Control and Touch. Keep them visually distinct but connected to one shared project.

### 2.2 Setup screen

Recommended arrangement:
- Left dock: searchable fixture library and profile details.
- Center: patch grid or spatial stage view.
- Right inspector: selected fixture, personality, universe, address, channels and limitations.
- Bottom/status: universe selector, occupied/free channel ranges and patch validation.

The fixture library should support manufacturer/model search, personality selection and profile import.

Patch grid and list views should both be available. Dragging a fixture onto the grid should create a patch after address validation. Provide a dialog for explicit universe, start address and quantity.

The stage view should support:
- Fixture shapes and multi-beam/pixel representations.
- Rectangle/lasso/multi-selection.
- Pan, zoom, fit and drag positioning.
- Alignment, distribution, line/circle/rectangle spread and matrix layout.
- Explicit fixture index ordering independent of spatial position.

### 2.3 Control screen

Recommended console layout:
- Left: fixture groups, selections and fixture stage/grid.
- Center: profile-driven programmer/Features and scene banks.
- Right: scene/effect inspector with Properties, Contents and Advanced tabs.
- Persistent transport: GO, stop, BPM, beat divisions and output state.

Feature controls should be profile-driven: Dimmer, Color, Position, Gobo, Beam, Focus, Other and Raw Faders. Hide unavailable attributes.

Use compact professional controls, direct numeric entry, faders, preset buttons, color picker and XY position pad.

### 2.4 Scene banks

- Named, reorderable, collapsible banks.
- Separate scene selection/edit and trigger actions.
- Scene buttons with context menus.
- Drag/drop reordering and moving between banks.
- One active scene per bank as the default model; allow different banks to contribute simultaneously.
- Scene state must be explicit and visible.

### 2.5 Scene inspector

Properties: dimmer/level, speed, phase, size, duration, fade-in/out, direction, bounce and synchronization.

Contents: fixture/channel contributions and effect assignments.

Advanced: priority, loop count, always-loop, release-at-end and jump target.

Every visible setting must have persisted state and a tested runtime effect. Do not ship inert controls.

### 2.6 Touch builder

Use an editable grid with page navigation, control palette, edit/operate mode, zoom, control inspector and drag/drop.

Support eight control types:
1. Label.
2. Image.
3. Button (Push/Toggle).
4. Fader.
5. Dial.
6. Incremental Wheel.
7. Colour Wheel.
8. XY Grid.

Prevent overlap, support resize where applicable, and allow assignment to internal functions. Reuse the same Touch definitions on desktop, tablet and phone.

## 3. Core architecture requirements

### 3.1 Shared project model

All workspaces, playback systems and external mappings operate on one project model. Persist:
- Fixture profiles/references and patched fixtures.
- Universes and addresses.
- Groups, selections, fixture spatial positions and index ordering.
- Scene banks and scenes.
- Effect definitions and assignments.
- Timeline/Super Scene data.
- External mappings.
- Touch pages and controls.
- Project settings and hardware configuration.

Use a versioned project format and migrations. Validate imports before replacing live project state. Keep backups/recovery points.

### 3.2 Shared lighting engine

All control sources converge on one deterministic engine:

```text
Scenes / Timeline / Programmer / Touch / External Mappings
                          |
                          v
              Attribute Contribution Layers
                          |
                          v
              Priority and Merge Resolution
                          |
                          v
             Fixture Constraints / Transforms
                          |
                          v
             512-slot Universe Frame Buffers
                          |
                          v
                 DMX / Network Drivers
```

The UI must not write directly to hardware. Keep output timing independent of UI rendering.

### 3.3 Channel semantics

Represent these states separately:
- No contribution / inactive.
- Explicit DMX value zero.
- Active nonzero value.

Resolve competing contributions deterministically. Higher priority wins; at equal priority, most recently triggered wins where that policy applies. Do not blindly use HTP for every attribute: intensity, pan/tilt and control channels may require different merge rules.

Keep semantic attributes separate from physical channel offsets. Fixture profile edits should remap persisted values by semantic identity when possible.

### 3.4 Live and blind modes

- Edit: commits changes to scene data.
- Blind: stores edits without sending those edits to current output.
- Live: temporary override layer separate from stored scene values.
- Snapshot: store all active values or only changed live values.
- Release/reset: safely remove temporary overrides.

### 3.5 Timing and output

- Output engine independent of frontend rendering.
- Monotonic backend timing for effects/playback.
- No blocking filesystem operations in output loop.
- Stable frame scheduling and stale-frame detection.
- Explicit driver/device fault state.
- Safe configured behavior on disconnect and shutdown.
- Simulator mode available without hardware.

## 4. Development phases

### Phase 0 — Repository and hardware discovery

Before committing to architecture:
- Inventory repository files, current implementation, dependencies and tests.
- Identify target operating systems.
- Identify exact USB DMX adapter models and whether Art-Net/sACN are required.
- Decide whether the application is desktop-only, web-based or hybrid.
- Record existing capabilities and gaps against the functional specification.
- Choose one output driver and one test fixture/DMX simulator for the first vertical slice.

**Deliverable:** architecture decision record, gap analysis and development environment instructions.

### Phase 1 — Application shell and project model

- Desktop/window shell and workspace navigation.
- Project create/open/save/save-as.
- Versioned project schema and validation.
- Fixture profile schema and profile library.
- Universe model and 512-slot buffers.
- Import/export and recovery backups.
- Basic settings and status/error system.

**Exit criteria:** create, save, reopen and validate an empty project and fixture library without data loss.

### Phase 2 — Setup and patching

- Fixture library search and profile detail.
- Patch grid and list views.
- Address validation and overlap detection.
- Multiple universes.
- Fixture edit, move, duplicate and delete.
- Groups and named selections.
- Spatial stage view and fixture index ordering.
- Matrix/strip generator.
- Fixture movement/channel limitations.

**Exit criteria:** patch a mixed rig across universes, organize it into groups and position fixtures without address collisions.

### Phase 3 — Output engine and diagnostics

- Simulator output.
- Driver abstraction.
- DMX frame scheduler.
- Universe/channel monitor.
- Device discovery and connection status.
- Output arming and fault handling.
- First real hardware driver for the selected adapter.
- Art-Net and sACN as separate protocol drivers if required.

**Exit criteria:** stable simulator output and verified output to the chosen physical interface/fixtures. Do not claim generic USB compatibility.

### Phase 4 — Programmer and scenes

- Profile-driven Features.
- Raw channel faders with enabled/off state.
- Programmer layers.
- Static scenes and scene banks.
- Trigger/edit distinction.
- Scene priority and channel merge.
- Fade timing.
- Beam On/Off and Centre actions.
- Linear Fan.

**Exit criteria:** program and play multiple looks with correct channel merge and explicit-zero semantics.

### Phase 5 — Effects engine

- Steps with per-step fade/hold.
- Colour FX.
- Chaser FX.
- Move FX with editable paths/points.
- Value FX.
- Curve FX.
- Mappings and Colour Mappings.
- Effect racks and assignment validation.
- Scene properties and advanced playback.

**Exit criteria:** deterministic profile-aware effects that use fixture index ordering and the shared output resolver.

### Phase 6 — Live operation and synchronization

- Edit/Blind/Live modes.
- Temporary live override layer.
- Reset selected/all overrides.
- Snapshot operations.
- Live Mixer per group and All Fixtures.
- Tap tempo and BPM.
- Audio pulse input/threshold.
- MIDI Clock and Ableton Link only when implemented/tested.
- Beat divisions and scene driving modes.

**Exit criteria:** operator can modify a running show safely without corrupting stored scenes.

### Phase 7 — Super Scenes

- Multitrack timeline.
- Scene tracks and blocks.
- Block move/resize/snap/loop/truncate/fades.
- Track lock/hide and no-overlap validation.
- Audio import/playback and waveform.
- Audio fade/loop/truncate.
- Automation points for dimmer/phasing/volume.
- Timeline transport, marker and loop end.
- Integration with shared output engine.

**Exit criteria:** a multitrack show can be created, saved, reloaded and played in sync without blocking normal output.

### Phase 8 — External mappings

- Keyboard mapping.
- MIDI input/output and mapping inspector.
- MIDI feedback where supported.
- MIDI Watcher.
- OSC UDP input/output.
- Art-Net input mapping only if supported by chosen networking implementation.
- Dry-contact mapping only for compatible hardware.
- Mapping overlays and reusable assignments.

**Exit criteria:** external controls trigger the same internal actions as UI controls and expose reliable connection/error states.

### Phase 9 — Touch and remote

- Touch pages and grid.
- Eight control types.
- Mapping and assignment editor.
- Responsive phone/tablet operator UI.
- Authenticated LAN discovery/pairing.
- WebSocket control, reconnect and permission boundaries.

**Exit criteria:** a volunteer can operate a simplified show surface without access to patch/programming controls.

### Phase 10 — Advanced tools

- 3D visualizer with fixture import and stage layout.
- Hardware Manager for supported interfaces.
- Standalone programming for compatible interfaces.
- Calendar scheduling where hardware supports it.
- Firmware management where vendor-supported.

**Exit criteria:** each advanced feature is tested on its target environment and hardware.

## 5. Acceptance test catalogue

| Area | Test | Expected result |
|---|---|---|
| Patch | Patch fixture at address 1 | Correct contiguous channel range reserved |
| Patch | Patch next fixture at first free address | No overlap |
| Patch | Overlap same universe | Reject with clear conflict |
| Patch | Same address in different universes | Valid independent allocation |
| Profiles | Change fixture personality | Attribute values remap by semantic identity |
| Selection | Change selection index | Effect ordering changes predictably |
| Channels | Inactive channel vs value 0 | Inactive does not override; explicit zero does |
| Merge | Different scenes control different attributes | Contributions merge |
| Priority | Conflicting equal-priority scenes | Most recently triggered wins if using reference policy |
| Priority | Higher-priority scene conflicts | Higher priority wins |
| Blind | Edit while another scene is live | Output remains unchanged |
| Live | Adjust temporary override | Output changes; stored scene remains unchanged |
| Snapshot | Save live values | Only selected snapshot mode is committed |
| Effects | Run effect with fixed clock/seed | Repeatable output for deterministic test |
| Timeline | Move/resize block | Position/duration persists after reload |
| Timeline | Lock track | Editing is prevented |
| Touch | Trigger mapped button | Same internal action as corresponding desktop control |
| Remote | Disconnect/reconnect | State resynchronizes and permissions remain enforced |
| Hardware | Device lost | Clear fault, safe configured behavior, no false connected state |
| Recovery | Restart during operation | Recovery behavior is explicit and data remains consistent |

## 6. Engineering workflow

For every phase:
1. Inspect current implementation and tests.
2. Write a gap analysis against the functional specification.
3. Identify data migrations and API changes.
4. Implement one vertical slice end-to-end.
5. Add unit and integration tests.
6. Run type checks, builds and backend test suites.
7. Update this roadmap with completed/deferred items and known limitations.

Do not create a parallel engine or duplicate project model to achieve visual resemblance. Keep one authoritative lighting state and one output resolver.

## 7. Non-goals and cautions

- Do not copy Daslight branding, artwork or proprietary assets.
- Do not claim .dvc compatibility without a verified parser.
- Do not claim a hardware protocol is supported until tested on the exact model.
- Do not expose unauthenticated control APIs to a LAN.
- Do not build the 3D visualizer before core output and show programming are reliable.
- Do not mark a feature complete merely because its UI control exists.
- Do not assume every standalone, DMX input or dry-contact capability is available on every interface.

## 8. Related specification

- [Daslight 5 Functional Specification](DASLIGHT-5-FUNCTIONAL-SPECIFICATION.md)
