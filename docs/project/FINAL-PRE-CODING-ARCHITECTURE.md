# Open DMX — Final Pre-Coding Architecture

**Status:** Proposed implementation baseline — product decisions accepted; technical details require prototype validation  
**Date:** 2026-12-18  
**Scope:** First desktop release, single computer / single operator, DMX output first

This document turns the accepted product direction into an implementable architecture. It is not evidence that code exists or that any protocol/hardware has passed testing. Where a choice is still unproven, it is explicitly marked as a proposal or open item.

## 1. Product constraints this architecture must satisfy

- Functional/workflow fidelity to the Daslight 5 reference is more important than pixel-identical recreation.
- React + TypeScript UI, Tauri 2 desktop shell and Rust native core.
- Windows, macOS and Linux are target platforms.
- First release is single-computer / single-operator. Multi-computer show control is deferred.
- Core lighting operation works offline.
- DMX output is first-release scope. DMX input and RDM are deferred and must not be implied by output capability.
- Support more than four universes from the initial architecture. The exact guaranteed count and frame rate are an open benchmark target.
- Internal canonical fixture-profile model with GDTF import.
- Virtual output is a first-class backend for development, diagnostics and automated tests.
- No UI code owns DMX timing or writes directly to hardware.

## 2. System context and process boundary

```text
React + TypeScript workspaces
  | typed commands / state events
  v
Tauri 2 application boundary
  |
  v
Rust application services
  |-- project lifecycle and migrations
  |-- fixture/profile and patch services
  |-- command history / undo-redo
  |-- settings and diagnostics
  v
Rust domain + lighting engine
  |-- programmer and scene contributions
  |-- effects and playback clocks
  |-- deterministic priority / merge resolution
  |-- per-universe resolved 512-slot frames
  v
Output scheduler
  |-- virtual output / recorder
  |-- Art-Net 4
  |-- sACN / E1.31
  |-- USB driver adapters (later, model-specific)
  v
Network nodes / USB-DMX interfaces / DMX fixtures
```

The first release is a single local application. Keep module boundaries clean so a future Touch client can call the same application services through a separately designed authenticated transport. Do not build a public network server or multi-computer synchronization into the first milestone.

## 3. Suggested repository and Rust workspace layout

The exact repository tree must be audited before creating files. Proposed target layout:

```text
/
  apps/
    desktop/                 # Tauri shell and React application
      src/                   # React workspaces and UI components
      src-tauri/             # Tauri configuration and Rust bridge
  crates/
    domain/                  # IDs, profiles, fixtures, universes, scenes
    project/                 # serialization, validation, migrations, recovery
    fixture-import/          # GDTF parsing and canonical-model mapping
    engine/                  # programmer, scene/effect evaluation, merge
    output-api/              # driver traits, capabilities, frame contracts
    output-scheduler/        # bounded queues, per-universe scheduling
    output-virtual/           # simulator, frame capture and replay
    output-artnet/            # Art-Net sender and discovery
    output-sacn/              # sACN sender and discovery/synchronization
    output-usb/               # shared enumeration abstractions only
    diagnostics/              # structured logs, metrics and fault state
  docs/
    project/
```

Avoid creating one giant Rust crate or placing lighting behavior in Tauri command handlers. Tauri commands should validate and dispatch application commands, not become the domain model.

## 4. Core domain model

Use strongly typed IDs rather than relying on array positions or display names.

- `ProjectId`, `FixtureId`, `FixtureProfileId`, `GroupId`, `SceneId`, `UniverseId`, `OutputEndpointId`.
- `UniverseId` is an application identity, not an Art-Net Port-Address, sACN universe number or USB port number.
- A DMX universe contains exactly 512 addressable slots. Internally use a documented zero-based slot index and convert to one-based user-facing DMX addresses at boundaries.
- Fixture patching records profile/personality, universe, start address, footprint, fixture identity, group membership and stage position.
- Profile channel definitions describe logical attributes, physical slot offsets, coarse/fine pairs, functions, ranges, defaults and capability metadata.
- A profile may contain multiple modes/personalities and multiple emitters/beams. Do not assume one fixture equals one dimmer/color/pan/tilt set.
- Scene/programmer contributions must distinguish `Off / no contribution` from explicit DMX value `0`.
- Resolved output frames are exactly 512 bytes per universe; frame snapshots are immutable once handed to an output worker.

### Fixture profile strategy

The engine consumes only the internal canonical profile model. The GDTF importer is an adapter:

1. Accept a GDTF package and validate its archive structure.
2. Parse supported GDTF version and entities in an isolated importer module.
3. Map supported fixture modes, DMX channels, channel functions, logical channels, geometry/beams and metadata into the canonical model.
4. Produce an import report listing mapped, ignored, unsupported and invalid data.
5. Never silently pretend unsupported GDTF data was imported.
6. Store source filename, source version and provenance metadata where appropriate.
7. Test with a curated set of real fixture profiles, including multi-mode, 16-bit and multi-beam fixtures.

Open item: select and audit a maintained GDTF parser/library versus implementing the required subset. Check license, supported versions, parser safety and cross-platform behavior before adoption.

## 5. Lighting engine contract

The engine is the single authority for lighting state.

Inputs are timestamped/ordered domain commands and playback-clock updates. Outputs are resolved universe frames plus diagnostics/state events.

Proposed processing stages:

1. Apply validated commands to project/runtime state.
2. Update programmer, scene playback and effect state.
3. Gather per-fixture/per-attribute contributions.
4. Resolve conflicts using explicitly defined source priority and merge policies.
5. Apply fixture/profile constraints and channel mapping.
6. Produce the resolved 512-slot frame for each active universe.
7. Publish immutable frame snapshots to output scheduling.

Required invariants:

- Deterministic output for the same project, command sequence and clock input.
- UI frame rate cannot change DMX timing.
- A source with no contribution does not overwrite another source.
- Explicit zero is a real contribution.
- Scene release removes that scene's contribution; it is not equivalent to writing zero.
- Interrupted fades have defined behavior and are covered by tests.
- Per-universe output is isolated: a fault on one endpoint must not corrupt another universe's state.
- Engine evaluation and output scheduling are independently testable without Tauri.

Do not finalize HTP/LTP and scene-priority semantics by assumption. Define them from the functional reference where supported and record any Open DMX-specific choices separately.

## 6. Output API, scheduling and multi-universe scaling

### Driver abstraction

Every output backend implements a narrow interface with lifecycle, capability reporting, configuration validation, frame submission and diagnostics. Conceptually:

- `driver_id()`
- `capabilities()`
- `validate_config()`
- `start()`
- `submit_frame(universe, immutable_frame)`
- `health()`
- `stop()`

This is a conceptual contract, not finalized Rust code. Avoid exposing vendor-specific concepts to the lighting engine.

Capabilities must be explicit and typed:
- output support;
- input support (deferred for first release);
- RDM support (deferred for first release);
- number of physical ports/universes;
- buffering model;
- supported frame-rate range;
- supported operating systems;
- known limitations and firmware requirements.

Unknown values remain unknown. Do not infer support from connector shape or chipset.

### Scheduler

- Run output scheduling in Rust, independently of the React event loop.
- Use bounded per-endpoint/per-universe queues.
- Prefer latest-frame coalescing for live state where appropriate; do not allow stale frames to accumulate without bound.
- Keep scheduling policy and driver-specific minimum/maximum frame rates explicit.
- Track last submitted frame, output age, dropped/coalesced frames, send errors and endpoint state.
- Use monotonic time for scheduling and fade/effect clocks.
- Define safe stop behavior per backend. Do not assume a universal DMX blackout is safe for every rig.
- A single owner controls each physical output endpoint.

### More than four universes

Do not hard-code a four-universe limit in domain IDs, UI state, project schema, scheduler arrays or protocol mapping.

- Use dynamically sized collections with explicit configured resource limits.
- Separate application universe identity from protocol universe numbering and physical device port mapping.
- Schedule and monitor each universe independently.
- Provide aggregate and per-universe diagnostics.
- Network protocols may expose many universes; a USB device may expose one or two physical ports. The application must model these independently.
- Benchmark CPU, memory, packet rate, scheduling jitter and UI responsiveness at increasing universe counts.
- Publish a numeric guaranteed universe/frame-rate target only after benchmark evidence. The owner has confirmed more than four, not a specific number.

## 7. Network protocol adapters

### Art-Net 4

Implement as an independent output crate consuming resolved frames. Responsibilities include interface/bind-address selection, broadcast/unicast destination configuration, internal-universe to Art-Net Port-Address mapping, packet construction, node discovery/diagnostics and error reporting. Validate packet layout and sequence behavior against protocol documentation and packet-capture tests.

### sACN / ANSI E1.31

Implement as a separate output crate. Responsibilities include source identity, priority, universe mapping, unicast/multicast configuration, discovery and synchronization where supported. Test packet encoding, multicast behavior, interface selection and receiver interoperability.

Neither protocol adapter should change the engine's frame representation.

## 8. USB device strategy

USB support is not one generic driver. Keep separate adapters for:
- buffered FTDI serial devices using a verified widget protocol (ENTTEC DMX USB Pro family and only confirmed compatible models);
- host-timed OpenDMX-style interfaces;
- model-specific USB/libusb devices.

Device discovery must expose stable identity where available, model/transport, selected port, capabilities and clear errors. Reconnect must be explicit and observable. The compatibility matrix records exact model, firmware, OS version, connection method and test status.

USB implementation can follow network output so the simulator and network paths validate the engine first. Physical hardware availability is needed for hardware-in-the-loop acceptance.

## 9. Project persistence and migration boundary

Keep persistence behind a project service. UI components and engine runtime must not write arbitrary project files directly.

Requirements:
- versioned schema;
- validation before load;
- explicit migrations;
- atomic save strategy;
- autosave/recovery checkpoints;
- backup/restore;
- missing asset reporting;
- deterministic round-trip tests.

Proposed first format: a portable project package with a manifest and structured data plus an assets directory. JSON is a reasonable initial candidate for human-readable structured data, but the exact file extension, package/container format and serialization choice remain open until a prototype validates size, migration and media handling.

Do not store absolute machine-specific paths as the only reference to media.

## 10. Tauri/UI boundary

React owns presentation and user interaction. Rust owns project state, engine state, timing and output.

- Use typed request/response commands for user actions.
- Use typed events for state changes, diagnostics and output meters.
- Keep payloads bounded; do not stream every DMX frame to React at full protocol rate.
- UI subscribes to throttled/aggregated meters and health events.
- Use a single application state authority; avoid duplicating mutable lighting state in React.
- Keep Tauri permissions/capabilities minimal.
- UI should clearly distinguish configured, connected, armed, active, faulted and unavailable output states.

The Control interface should prioritize dense operator workflows, not generic dashboard cards. Visual similarity to Daslight is secondary to interaction fidelity and reliable feedback.

## 11. Threading and failure isolation

Proposed initial runtime:
- UI/main Tauri thread for window and command dispatch.
- Application command worker for project/domain operations.
- Engine worker for ordered command processing and frame resolution.
- Output scheduler worker(s) with per-driver I/O tasks.
- Separate import worker for potentially expensive/untrusted GDTF parsing.

Do not create a thread per fixture. Use bounded channels and clear ownership. Validate the worker topology with profiling before optimizing. A driver crash/error must be surfaced as a fault and must not silently stop unrelated outputs.

## 12. Testing strategy and definition of done

Every milestone needs evidence, not screenshots alone.

- Domain tests: IDs, patch addressing, profile mapping, validation and project migrations.
- Engine tests: deterministic frames, Off versus zero, priority/merge, fades, release and interruption.
- Protocol tests: Art-Net and sACN packet encoding, mapping and discovery behavior.
- Scheduler tests: bounded queues, coalescing, jitter measurement and endpoint isolation.
- GDTF tests: valid, malformed, unsupported-version, multi-mode, 16-bit and multi-beam profiles.
- UI tests: Setup/Control workflows, keyboard interaction, error states and accessible controls.
- Tauri integration: command/event contract and permissions.
- Cross-platform CI: Windows, macOS and Linux build/test jobs.
- Hardware-in-the-loop: exact model, firmware, OS and connection method recorded for every supported USB interface.

A feature is **Implemented** when its code path exists. It is **Tested** only when relevant tests pass and evidence/limitations are recorded.

## 13. Implementation sequence

1. Audit the actual repository tree, manifests, current branch, CI and available development environment. Preserve existing work; do not scaffold over unknown files.
2. Create the minimal Tauri 2 + React + TypeScript + Rust vertical slice and prove builds on all target operating systems.
3. Define typed IDs, canonical fixture profile model, universe model and project service interfaces.
4. Implement versioned project save/load with validation and migration tests.
5. Implement virtual output, deterministic frame recorder/replay and multi-universe monitor.
6. Implement engine contribution/priority resolution and programmer foundations.
7. Implement Art-Net 4 and sACN output adapters with protocol tests.
8. Implement Setup workflows and GDTF import with honest coverage reporting.
9. Add verified USB drivers, then scenes/live playback and further Daslight workflows in roadmap order.

The precise order of Setup UI versus network output may be adjusted after the repository audit, but the domain model and engine contracts must precede UI feature sprawl.

## 14. Decisions still required before public release

- Numeric guaranteed universe count and frame rate above four universes.
- Exact USB devices and physical test inventory.
- GDTF versions/features and parser dependency selection.
- Project package format and file extension.
- Precise scene priority, merge and fade semantics where the reference is ambiguous.
- Safe output behavior on disconnect, crash and shutdown per driver/rig.
- Exact first-release Daslight feature subset.
- Packaging/update mechanism and signing requirements.

## 15. Pre-coding gate

Coding may begin with a small, reversible vertical slice after:
- repository audit confirms the existing tree and no work will be overwritten;
- local Rust, Node, package manager and Tauri prerequisites are checked;
- CI build matrix is planned;
- the first test universe target is selected for benchmarking (must be greater than four);
- GDTF parser research is assigned before committing to a dependency.

Do not block the first shell/virtual-output prototype on every unresolved product detail. Keep unresolved choices behind interfaces and validate them with tests.


---

## Implementation status note

This document is the approved pre-coding architecture baseline, not a claim that the product is still in a pre-coding phase. Implementation has begun on `feat/desktop-foundation`. The current code-level architecture, tested behavior, known limitations and next validation gates are maintained in [Architecture Notes](ARCHITECTURE-NOTES.md), [Active Roadmap](ROADMAP.md), [Feature Tracker](FEATURE-TRACKER.md), [Performance and Failure Test Plan](PERFORMANCE-AND-FAILURE-TEST-PLAN.md) and [USB Compatibility Matrix](USB-COMPATIBILITY-MATRIX.md).
