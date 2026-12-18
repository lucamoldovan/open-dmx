# Open DMX — Project Roadmap

**Status:** Product direction approved; final pre-coding architecture prepared; repository audit and prototype validation next  
**Last updated:** 2026-12-18

## Roadmap rules

- No phase is complete from mockups alone.
- Each milestone needs deliverables, acceptance criteria and test evidence.
- Hardware support is verified against exact models and operating systems.
- Update the feature tracker, decision log and change log as work progresses.

## M0 — Product definition and discovery
**Status: In progress**

- Review the Daslight 5 functional reference.
- Audit repository state and development environment.
- Identify physical USB-DMX interfaces available for testing.
- Confirm network test setup and target operating systems.
- Prioritize first-release workflows and explicit non-goals.
- Confirm functional fidelity, single-computer first release, output-first scope, internal fixture model with GDTF import, and scalable output beyond four universes.

**Exit:** prioritized scope, repository audit, initial test hardware and recorded architecture. Product-level first-release direction is now recorded; exact universe benchmark target and physical test devices remain open.

## M1 — Technical architecture and prototype
**Status: Ready to begin after discovery**

- Establish React + TypeScript inside Tauri 2 and the Rust native core.
- Define the typed UI/backend command boundary.
- Define project storage and migration strategy.
- Design fixture profile, patch and output-driver models, including internal canonical profiles and GDTF import boundary.
- Design scalable multi-universe scheduling and monitoring beyond four universes.
- Specify deterministic engine contribution/priority semantics.
- Build a cross-platform proof of concept.

**Exit:** app builds on Windows, macOS and Linux; project load/save, fixture patching and virtual DMX output work.

## M2 — First usable Setup workspace
**Status: Not started**

- Fixture library and profile handling.
- Universe and patch management.
- Patch grid/list and collision detection.
- Groups, selections and fixture stage layout.

**Exit:** a multi-universe fixture patch can be created, validated, saved and reopened.

## M3 — Output engine and protocol foundation
**Status: Not started**

Recommended implementation order:
1. Virtual output, frame monitor and deterministic test harness.
2. Art-Net 4 output and node discovery.
3. sACN/E1.31 output, including unicast/multicast and source priority.
4. Buffered serial USB driver family (ENTTEC DMX USB Pro protocol and verified compatible DMXKing models).
5. ENTTEC Open DMX USB host-timed driver.
6. Additional known USB/libusb device drivers by demand and hardware availability.

**Exit:** virtual, Art-Net and sACN outputs pass protocol tests; selected USB interfaces pass hardware-in-the-loop tests on named OS versions.

## M4 — Programmer, scenes and live playback
**Status: Not started**

- Profile-driven attributes and raw channels.
- Programmer state and scene banks.
- Static/Steps scenes.
- Priority/merge and fades.
- Edit, Blind and Live modes.
- Snapshot/release workflow.

**Exit:** create and run a small show with multiple fixture types and predictable scene transitions.

## M5 — Effects and advanced scene types
**Status: Not started**

- Colour, Chaser, Move, Value and Curve effects.
- Mappings and Colour Mappings.
- Effect racks and scene inspector.
- Fixture-index-aware effect behavior.

**Exit:** tested effects operate through the same engine and persist in saved projects.

## M6 — Synchronization and timeline
**Status: Not started**

- BPM, Tap Tempo, audio pulse and supported clocks.
- Super Scenes multitrack timeline.
- Audio tracks and automation.

**Exit:** timeline show saves/reloads and plays with measured synchronization behavior.

## M7 — External mappings and Touch
**Status: Not started**

- Keyboard, MIDI and OSC mappings.
- Touch editor and responsive operator client.
- Secure local pairing and permissions.

**Exit:** external/remote controls invoke shared engine actions and reconnect safely.

## M8 — Advanced tools and release hardening
**Status: Not started**

- Visualizer and compatible standalone functions.
- Performance, reliability, accessibility and security review.
- Packaging, installer, documentation and release process.

**Exit:** release candidate passes the agreed test matrix and supported hardware matrix.

## Confirmed first-release decisions

- Functional/workflow fidelity over pixel-identical visual recreation.
- Single-computer / single-operator first; multi-computer show control deferred.
- DMX output first; DMX input and RDM deferred.
- Internal canonical fixture-profile model with GDTF import.
- More than four universes supported by design from the beginning; exact benchmarked count remains open.

## Approved technology and output scope

The owner approved React + TypeScript + Tauri 2 + Rust and confirmed Windows, macOS and Linux as target platforms.

The owner also confirmed broad common USB-DMX interface support plus Art-Net. Research supports including sACN/E1.31 in the network-output scope as a complementary standard.

This is a product target, not a claim that every adapter is already supported. USB devices vary by serial protocol, custom USB transport and timing model. Exact device/OS combinations must be tested.

## Next work sequence

1. Audit the current repository tree, manifests, branches and CI state; verify local development environment.
2. Identify physical DMX interfaces available for hardware testing and confirm target OS test coverage.
3. Validate the architecture with a minimal Tauri/React/Rust vertical slice.
4. Implement the domain model, project persistence boundary and virtual multi-universe output/monitor.
5. Implement and test Art-Net and sACN senders.
6. Implement the buffered serial USB family, then host-timed and device-specific USB drivers.
