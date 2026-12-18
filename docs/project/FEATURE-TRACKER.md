# Open DMX — Feature Tracker

**Status vocabulary:** Not started · In progress · Blocked · Implemented · Tested · Deferred  
**Last updated:** 2026-12-18

This tracker turns the reference manual into trackable product work. The initial status of every implementation item is **Not started** until repository code and tests prove otherwise.

## A. Application foundation
- [ ] Desktop application shell and workspace navigation
- [ ] Project create/open/save/save-as/recent
- [ ] Versioned project format, validation and migrations
- [ ] Autosave, backups and recovery
- [ ] Settings/preferences
- [ ] Logging, diagnostics and error reporting
- [ ] Keyboard shortcuts and command system
- [ ] Resizable panels, context menus and tooltips

## B. Fixture library and Setup
- [ ] Fixture profile schema and validation
- [ ] Manufacturer/model/personality search
- [ ] Fixture profile import/export
- [ ] Channel definitions, ranges and 16-bit channel pairs
- [ ] Semantic attributes and presets
- [ ] Multi-beam/pixel fixture definitions
- [ ] Universe model (512 slots)
- [ ] Patch grid
- [ ] Patch list
- [ ] Address validation and overlap detection
- [ ] Multiple universes
- [ ] Add, move, duplicate, delete and repatch fixtures
- [ ] Fixture groups and named selections
- [ ] Fixture stage view, selection and spatial positioning
- [ ] Fixture index ordering
- [ ] Matrix generator
- [ ] LED strip generator
- [ ] Pan/tilt inversion and swap
- [ ] Channel min/max and fade limitations
- [ ] Movement boundaries/fixture limitations

## C. DMX output and hardware
- [ ] Output driver abstraction
- [ ] Simulator/virtual output
- [ ] DMX frame scheduler
- [ ] Universe/channel monitor
- [ ] USB adapter discovery and driver support
- [ ] Art-Net output
- [ ] sACN output
- [ ] DMX input (hardware/protocol dependent)
- [ ] Device connection and fault handling
- [ ] Output arm/disable and safe shutdown behavior
- [ ] Hardware capability detection
- [ ] Hardware manager
- [ ] Hardware compatibility test matrix

## D. Programmer and Control workspace
- [ ] Profile-driven Features panel
- [ ] Dimmer controls
- [ ] Color controls and favorites
- [ ] Pan/tilt XY controls
- [ ] Gobo, Beam, Focus and Other controls
- [ ] Raw DMX faders
- [ ] Channel OFF versus explicit zero
- [ ] Programmer/contribution layers
- [ ] Beam On, Beam Off and Centre actions
- [ ] Linear Fan
- [ ] Scene banks
- [ ] Scene create, rename, duplicate, delete and reorder
- [ ] Trigger versus edit/select interaction
- [ ] Scene priority and deterministic merge
- [ ] Fade and transition engine
- [ ] Edit mode
- [ ] Blind Edit mode
- [ ] Live override mode
- [ ] Reset/release operations
- [ ] Snapshot operations
- [ ] Live Mixer per group and All Fixtures

## E. Scene types and effects
- [ ] Static scenes
- [ ] Steps scenes and per-step fade/hold
- [ ] Colour FX
- [ ] Chaser FX
- [ ] Move FX and editable paths
- [ ] Value FX
- [ ] Curve FX
- [ ] Mappings/spatial effects
- [ ] Colour Mappings
- [ ] Effect racks
- [ ] Effect-to-fixture and feature assignment
- [ ] Effect parameters and inspector
- [ ] Fixture index-aware effect ordering
- [ ] Scene properties and advanced playback options

## F. Timing and synchronization
- [ ] BPM control and manual entry
- [ ] Tap Tempo
- [ ] Beat divisions and BeatGO
- [ ] Audio input and pulse threshold
- [ ] MIDI Clock synchronization
- [ ] Ableton Link synchronization
- [ ] Playback driving modes
- [ ] Deterministic timing tests

## G. Super Scenes / timeline
- [ ] Multitrack timeline
- [ ] Scene tracks and blocks
- [ ] Audio tracks and blocks
- [ ] Timeline zoom, scroll and snapping
- [ ] Block move, resize, loop and truncate
- [ ] Fade in/out
- [ ] Track lock/hide
- [ ] No-overlap validation where required
- [ ] Audio import and waveform
- [ ] Audio playback, volume and fades
- [ ] Dimmer/phasing/volume automation
- [ ] Timeline markers, transport and loop end
- [ ] Save/reload timeline state

## H. External control and mappings
- [ ] Keyboard mapping
- [ ] MIDI input/output selection
- [ ] MIDI mapping inspector
- [ ] MIDI feedback where supported
- [ ] MIDI Watcher
- [ ] OSC over UDP
- [ ] Art-Net input mapping
- [ ] Dry-contact mapping for compatible hardware
- [ ] Mapping overlays and reusable assignments
- [ ] External input connection/fault indicators

## I. Touch and remote operation
- [ ] Touch page model
- [ ] Touch grid editor
- [ ] Label control
- [ ] Image control
- [ ] Push/Toggle button control
- [ ] Fader control
- [ ] Dial control
- [ ] Incremental Wheel control
- [ ] Colour Wheel control
- [ ] XY Grid control
- [ ] Touch assignment/mapping
- [ ] Responsive phone/tablet operator UI
- [ ] Authenticated local-network pairing/discovery
- [ ] Reconnect and state resynchronization
- [ ] Operator permissions

## J. Advanced/professional features
- [ ] 3D visualizer
- [ ] 3D model/fixture import
- [ ] DMX level monitor
- [ ] Standalone programming (compatible hardware only)
- [ ] Standalone zones and playback
- [ ] Standalone contact/calendar triggers (where supported)
- [ ] Firmware management (vendor-supported only)
- [ ] CPU/output/input activity indicators
- [ ] Workspace lock/password
- [ ] Project import tools
- [ ] Missing media/file checker

## K. Quality, security and release
- [ ] Unit tests for project model and DMX engine
- [ ] Integration tests for output drivers
- [ ] Hardware-in-the-loop tests
- [ ] UI workflow tests
- [ ] Performance/load tests
- [ ] Project migration tests
- [ ] Crash/recovery tests
- [ ] Dependency/security review
- [ ] Installer/package and update strategy
- [ ] User documentation and quick start
- [ ] Release checklist

## Completion policy

A feature moves to **Implemented** only when its code path exists. It moves to **Tested** only when relevant automated/manual tests pass and evidence is recorded. Hardware-dependent items must identify the exact tested device, firmware, operating system and connection method. Partial functionality must be described as partial rather than checked off.
