# Open DMX — Feature Tracker

**Status vocabulary:** Not started · In progress · Blocked · Implemented · Tested · Deferred  
**Last updated:** 2026-12-18

All implementation items begin as **Not started** until repository code and tests prove otherwise.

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
- [ ] Internal canonical fixture-profile model
- [ ] GDTF profile import and feature-coverage validation
- [ ] Fixture profile import/export
- [ ] Channel definitions, ranges and 16-bit channel pairs
- [ ] Semantic attributes and presets
- [ ] Multi-beam/pixel fixture definitions
- [ ] Universe model (512 slots)
- [ ] Patch grid and patch list
- [ ] Address validation and overlap detection
- [ ] Multiple universes beyond four, with scalable scheduling and monitoring
- [ ] Configurable universe-count limits and measured performance targets
- [ ] Add, move, duplicate, delete and repatch fixtures
- [ ] Fixture groups and named selections
- [ ] Fixture stage view, selection and spatial positioning
- [ ] Fixture index ordering
- [ ] Matrix and LED strip generators
- [ ] Pan/tilt inversion and swap
- [ ] Channel min/max and fade limitations
- [ ] Movement boundaries/fixture limitations

## C. DMX output and hardware
- [ ] Output driver abstraction and capability model
- [ ] Simulator/virtual output and deterministic record/replay
- [ ] DMX frame scheduler and output monitor
- [ ] USB device discovery and stable device identity
- [ ] ENTTEC DMX USB Pro driver
- [ ] ENTTEC DMX USB Pro Mk2 multi-port support
- [ ] ENTTEC Open DMX USB host-timed driver
- [ ] DMXKing model-specific compatibility drivers
- [ ] Generic FTDI serial driver for verified compatible protocols
- [ ] Device-specific libusb driver framework
- [ ] Art-Net 4 output
- [ ] Art-Net node discovery and diagnostics
- [ ] sACN / ANSI E1.31 output
- [ ] sACN multicast, unicast and source priority
- [ ] sACN universe discovery and synchronization
- [ ] DMX input (deferred; separate hardware/protocol capability)
- [ ] RDM (deferred; separate hardware/protocol capability)
- [ ] Device connection, disconnect and fault handling
- [ ] Output arm/disable and safe shutdown behavior
- [ ] Hardware capability detection
- [ ] Hardware compatibility matrix by exact model, firmware and OS

## D. Programmer and Control workspace
- [ ] Profile-driven Features panel
- [ ] Dimmer, color, pan/tilt, gobo, beam and focus controls
- [ ] Raw DMX faders
- [ ] Channel OFF versus explicit zero
- [ ] Programmer/contribution layers
- [ ] Beam On, Beam Off, Centre and Linear Fan
- [ ] Scene banks and scene lifecycle
- [ ] Trigger versus edit/select interaction
- [ ] Scene priority, deterministic merge and fades
- [ ] Edit, Blind Edit and Live override modes
- [ ] Reset/release and snapshot operations
- [ ] Live Mixer per group and All Fixtures

## E. Scene types and effects
- [ ] Static scenes
- [ ] Steps scenes and per-step fade/hold
- [ ] Colour, Chaser, Move, Value and Curve effects
- [ ] Mappings/spatial effects and Colour Mappings
- [ ] Effect racks, assignment and inspector
- [ ] Fixture index-aware effect ordering
- [ ] Scene properties and advanced playback options

## F. Timing and synchronization
- [ ] BPM, Tap Tempo, beat divisions and BeatGO
- [ ] Audio input and pulse threshold
- [ ] MIDI Clock synchronization
- [ ] Ableton Link synchronization
- [ ] Playback driving modes
- [ ] Deterministic timing tests

## G. Super Scenes / timeline
- [ ] Multitrack timeline, scene/audio blocks
- [ ] Timeline zoom, scroll, snapping and editing
- [ ] Fade in/out, track lock/hide and loop
- [ ] Audio import, waveform and playback
- [ ] Dimmer/phasing/volume automation
- [ ] Timeline markers, transport and save/reload

## H. External control and mappings
- [ ] Keyboard mapping
- [ ] MIDI input/output, mapping inspector and feedback
- [ ] MIDI Watcher
- [ ] OSC over UDP
- [ ] Art-Net input mapping
- [ ] Dry-contact mapping for compatible hardware
- [ ] Mapping overlays and reusable assignments
- [ ] External input connection/fault indicators

## I. Touch and remote operation
- [ ] Touch page model and editor
- [ ] Label, image, push/toggle, fader and dial controls
- [ ] Incremental Wheel, Colour Wheel and XY Grid controls
- [ ] Responsive phone/tablet operator UI
- [ ] Authenticated local-network pairing/discovery
- [ ] Reconnect, state resynchronization and operator permissions

## J. Advanced/professional features
- [ ] 3D visualizer and 3D model/fixture import
- [ ] DMX level monitor
- [ ] Standalone programming (compatible hardware only)
- [ ] Standalone zones and playback
- [ ] Standalone contact/calendar triggers (where supported)
- [ ] Vendor-supported firmware management
- [ ] CPU/output/input activity indicators
- [ ] Workspace lock/password
- [ ] Project import tools and missing media checker

## K. Quality, security and release
- [ ] Unit tests for project model and DMX engine
- [ ] Protocol conformance tests for Art-Net and sACN
- [ ] USB driver tests with recorded protocol fixtures
- [ ] Hardware-in-the-loop tests
- [ ] Cross-platform UI workflow tests
- [ ] Performance/load, migration and crash/recovery tests
- [ ] Dependency/security review
- [ ] Installer/package and update strategy
- [ ] User documentation and release checklist

## Completion policy

A feature moves to **Implemented** only when its code path exists. It moves to **Tested** only when relevant automated/manual tests pass and evidence is recorded. Hardware-dependent items must identify the exact tested device, firmware, operating system and connection method. Partial functionality must be described as partial rather than checked off.
