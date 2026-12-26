# Open DMX — Decision Log

This log records agreed decisions and why they were made. It is not a transcript of private internal reasoning.

## Decision record format
For each decision record: ID and date; status; context/problem; decision; alternatives considered; rationale/trade-offs; consequences/follow-up work.

## D-000 — Use this folder as the persistent project record
- **Date:** 2026-12-18
- **Status:** Accepted
- **Decision:** Maintain the project documentation under `docs/project/` and update it as requirements, decisions, feature status and implementation change.
- **Rationale:** A structured repository record is reviewable, versioned and available alongside code.
- **Consequences:** Meaningful changes must update relevant documents and the change log. Never store secrets here.

## D-001 — Use the Daslight 5 manual as the functional reference
- **Date:** 2026-12-18
- **Status:** Accepted
- **Decision:** Use the reviewed Daslight 5 User Manual and repository functional specification as the primary feature reference.
- **Rationale:** It provides a concrete feature baseline and terminology. Undocumented behavior remains open; do not claim proprietary algorithms or file compatibility.

## D-002 — Keep unvalidated technical details open until discovery
- **Date:** 2026-12-18
- **Status:** Accepted
- **Decision:** Implementation-specific details, drivers, protocols, process boundaries and hardware compatibility remain subject to discovery and proof-of-concept validation.

## D-003 — Cross-platform support is a product requirement
- **Date:** 2026-12-18
- **Status:** Accepted
- **Decision:** Windows, macOS and Linux are target platforms.
- **Consequences:** Core logic should be OS-independent where possible; packaging, device access and hardware compatibility require per-OS validation. This does not imply every adapter works on every OS.

## D-004 — Use React + TypeScript, Tauri 2 and Rust
- **Date:** 2026-12-18
- **Status:** Accepted — approved by project owner
- **Decision:** React + TypeScript for UI, Tauri 2 for desktop shell, Rust for native engine and integrations. A secure browser Touch client is planned; deployment details remain open.
- **Consequences:** DMX scheduling/output belongs in Rust, never JavaScript timers.

## D-005 — Broad DMX interface and network output support
- **Date:** 2026-12-18
- **Status:** Accepted — product requirement
- **Decision:** Target ENTTEC DMX USB Pro/Pro Mk2, ENTTEC Open DMX USB, model-verified DMXKing/FTDI-compatible devices, selected USB/libusb drivers, Art-Net 4 and sACN/E1.31.
- **Rationale:** USB devices differ in transport, firmware, buffering and timing; one generic driver is unsafe.
- **Trade-offs:** Broad compatibility requires exact model/OS tests and may exclude anonymous clones.
- **Consequences:** Virtual output first, then network, buffered USB, host-timed USB and selected device-specific drivers. Input/RDM capabilities are separate.

## D-006 — First-release product and workflow direction
- **Date:** 2026-12-18
- **Status:** Accepted — approved by project owner
- **Decision:** Functional/workflow fidelity over pixel-identical visuals; one operator on one computer; defer multi-computer control; output first; defer DMX input and RDM.
- **Consequences:** First-release acceptance criteria focus on single-computer operation and output.

## D-007 — Internal fixture model with GDTF import
- **Date:** 2026-12-18
- **Status:** Accepted — approved by project owner
- **Decision:** Own an internal canonical fixture-profile model; import GDTF into it rather than coupling runtime to raw GDTF structures.
- **Consequences:** Audit parser licenses, versions and coverage; test multiple modes, 16-bit attributes and multi-beam fixtures.

## D-008 — Scalable multi-universe output from the first architecture
- **Date:** 2026-12-18
- **Status:** Accepted — approved by project owner
- **Decision:** Domain, project model, scheduler, UI and protocol mapping must support more than four universes without a hard-coded four-universe ceiling.
- **Consequences:** Use dynamic collections, per-universe diagnostics and benchmarks before publishing a numeric maximum.

## D-009 — Initial desktop foundation tooling
- **Date:** 2026-12-18
- **Status:** Accepted as an implementation baseline; subject to CI validation
- **Decision:** Use Vite, npm, a root Cargo workspace and a hardware-independent `open-dmx-domain` crate. Keep Tauri commands diagnostic-only until application/domain contracts exist.
- **Alternatives:** More elaborate monorepo tooling, separate repositories, or embedding domain behavior in Tauri handlers.
- **Rationale:** Smallest maintainable start that keeps core testable outside desktop shell.
- **Trade-offs:** Lockfile and cross-platform Tauri validation remain required.
- **Consequences:** First vertical slice is desktop shell and domain invariants; no output support is implied.

## D-010 — Output scheduler frame delivery policy
- **Date:** 2026-12-18
- **Status:** Engineering baseline implemented in prototype; subject to automated and hardware/network validation
- **Context:** Live control needs bounded memory, deterministic timing and no growing backlog of stale lighting states.
- **Decision:** Use a dedicated Rust worker, monotonic fixed-cadence refresh, one pending latest frame per application universe, a configurable universe resource cap and per-universe diagnostics.
- **Alternatives:** Unbounded FIFO frame queues; UI-driven timing; immediate send on every producer update.
- **Rationale:** Live lighting state is latest-value oriented. Coalescing prevents stale frames accumulating while fixed cadence separates output timing from UI activity.
- **Trade-offs:** Intermediate frames can be intentionally coalesced; the configured tick and universe cap need measurement on real hardware and networks.
- **Consequences:** Scheduler benchmark and failure-injection plan is mandatory. The default 25 ms cadence and 64-universe resource cap are prototype defaults, not product guarantees.

## D-011 — Network protocol universe mapping and Art-Net unicast
- **Date:** 2026-12-18
- **Status:** Engineering baseline implemented in prototype; subject to interoperability validation
- **Context:** Application universe IDs must not be coupled to protocol-specific numbering.
- **Decision:** Require explicit application-to-protocol universe maps. Art-Net ArtDmx uses a configured unicast target and 15-bit Port-Address; sACN uses universe numbers 1–63999.
- **Alternatives:** Assume application IDs map directly; use Art-Net broadcast for initial convenience.
- **Rationale:** Explicit mapping avoids hidden off-by-one/routing errors. The current Art-Net 4 specification defines ArtDmx unicast to subscribed nodes.
- **Trade-offs:** Discovery/subscription handling and multi-target output remain follow-up work.
- **Consequences:** Add packet-level and network interoperability tests; do not claim a target is a discovered or subscribed node.

## D-012 — Project JSON is a development codec, not the final file format
- **Date:** 2026-12-18
- **Status:** Engineering baseline; final container decision remains open
- **Context:** Project persistence needs schema versioning, validation, migration and safe writes before choosing an asset container.
- **Decision:** Implement a versioned JSON codec and atomic-save prototype behind a project crate. Do not commit to a public extension/container or external compatibility yet.
- **Alternatives:** Immediately standardize a zipped package; serialize domain structs directly from UI code.
- **Rationale:** Separates persistence behavior from the eventual packaging decision.
- **Trade-offs:** JSON does not yet package thumbnails, media or other assets.
- **Consequences:** Validate cross-platform replacement/recovery, then decide whether a ZIP-based package or another container is appropriate.

## D-013 — GDTF parser is an isolated dependency candidate
- **Date:** 2026-12-18
- **Status:** First-pass converter implemented; release adoption not approved
- **Context:** GDTF parsing must remain separate from the canonical runtime profile model.
- **Decision:** Prototype the `gdtf` 0.3 parser behind `crates/fixture-import`. The current slice converts single-break 8/16-bit channel layouts, logical channels, defaults and DMX function ranges into canonical profiles; unsupported structures are reported as warnings.
- **Alternatives:** Implement XML/ZIP parsing from scratch; couple runtime profiles directly to GDTF structures.
- **Rationale:** A dedicated parser boundary reduces format coupling and lets the project evaluate parser coverage independently.
- **Trade-offs:** The crate describes its parser as fairly lax; license, security, supported versions and real-world corpus coverage still need audit.
- **Consequences:** Full mapping is not complete and no profile import claim should be made until unsupported features are reported and mapped data is validated.

## D-014 — Separate physical DMX channels from logical fixture attributes
- **Date:** 2026-12-18
- **Status:** Implemented in the canonical model prototype; subject to GDTF corpus validation
- **Context:** A physical DMX channel may contain multiple mutually exclusive logical channels/attributes.
- **Decision:** Model physical byte offsets and 8/16-bit resolution separately from one or more logical channels, each with its own semantic attribute, default and function ranges.
- **Alternatives:** Treat every logical attribute as a separate physical DMX slot; store a single attribute on each physical channel.
- **Rationale:** Preserves the physical-versus-logical distinction needed for faithful GDTF conversion and fixture personality behavior.
- **Trade-offs:** Programmer resolution and active logical-channel selection semantics still need to be designed.
- **Consequences:** GDTF mapping must retain all logical channels and report any physical-channel resolutions or relationships not represented by the current 8/16-bit model.


## D-015 — Hybrid frontend workspace shell
- **Date:** 2026-12-18
- **Status:** Accepted — approved by project owner
- **Decision:** Use a hybrid console layout: compact global top bar, persistent left workspace rail and flexible central work area.
- **Rationale:** Keeps project/output context available while giving task workspaces enough room for dense professional controls.
- **Consequences:** Workspace switching must not stop playback/output. Only implemented workflows may be interactive; planned workspaces remain clearly unavailable. Use the accepted visual language in `docs/project/FRONTEND-UX-DESIGN.md`.


## D-016 — Restrained lighting-console visual redesign
- **Date:** 2026-12-18
- **Status:** Accepted — approved by project owner
- **Decision:** Retain the hybrid shell but redesign the visual language around compact, neutral console surfaces: graphite/charcoal, subtle borders, restrained steel-blue focus states, no purple accent, minimal cards, compact rows/tables and contextual monitoring.
- **Rationale:** The first shell read too much like a generic SaaS dashboard and did not reflect the density and workflow layout of lighting-control software.
- **Consequences:** Use the official Daslight 5 layout as a workflow reference only. Build genuine fixture, programmer, scene, mixer and timeline workflows before claiming parity. Keep controls truthful and disabled until implemented. See `FRONTEND-VISUAL-REDESIGN.md`.


## D-017 — Manual-driven operator console composition
- **Date:** 2026-12-21
- **Status:** Accepted for iterative redesign; visual calibration remains in progress
- **Context:** The Overview-first navigation and card-heavy workspace do not reflect the Setup / Control / Touch operator model shown in the 77-page manual.
- **Decision:** Use direct top-level workspace tabs, keep output status globally visible, and tighten Setup/Control into dense console layouts. Preserve the functional-completion branch as the implementation baseline; do not replace it with a disconnected visual mockup.
- **Rationale:** The redesign must improve fidelity without regressing project persistence, fixture import/patching, programmer preview, groups, snapshots, cue editing or Touch safety.
- **Trade-offs:** Some manual workflows (2D fixture stage, true scene banks/effects, full Touch editor and multitrack Super Scenes) still require new domain/native functionality.
- **Consequences:** Follow the page coverage and staged plan in `INTERFACE-REDESIGN.md`. Rust remains the sole owner of DMX scheduling; Show Builder must not be called Super Scenes until the timeline engine exists.


## D-018 — Domain-first implementation of manual workflows
- **Date:** 2026-12-21
- **Status:** Accepted for implementation
- **Context:** The manual describes scene banks, effect engines, multitrack Super Scenes, full Touch widgets and other workflows that are not represented by the current project schema or native engine.
- **Decision:** Implement remaining workflows as real versioned domain models with validation and native deterministic behavior before exposing live UI controls. Use explicit capability states for integrations and hardware features that do not yet exist.
- **Rationale:** Prevents visually convincing but nonfunctional controls, unsafe browser-timed DMX playback and project data that cannot round-trip.
- **Consequences:** Work proceeds in dependency order: CI stabilization; Setup placements/properties; programmer and scene banks; deterministic native playback/merge; effect types; Super Scenes; Touch widgets/remote; integrations and advanced tools. Acceptance gates are documented in `IMPLEMENTATION-AUDIT-2026-12-21.md`.


## D-019 — Versioned persistent 2D fixture layout
- **Date:** 2026-12-21
- **Status:** Implemented; automated checks pending
- **Context:** The manual's Setup workflow includes a spatial fixture arrangement. The previous branch only showed fixtures in patch order and did not save their positions.
- **Decision:** Add schema-v2 `fixture_layout` entries keyed by patch ID, with normalized integer X/Y coordinates and a 0–359 degree 2D rotation. Migrate schema v1 documents to v2 without changing existing fixture, group, scene, cue or Touch data.
- **Rationale:** Integer normalized coordinates are deterministic, platform-independent and avoid floating-point serialization differences. Keeping layout separate from patch addressing prevents spatial edits from changing DMX patch data.
- **Consequences:** Stage drag/drop and 45-degree rotation now update project data; positions persist on save. Full snapping, multi-selection and 3D orientation remain separate future work.


## D-020 — Keep cue interpolation pure and native
- **Date:** 2026-12-21
- **Status:** Implemented as an engine primitive
- **Context:** Show Builder stores cue duration/fade metadata but has no deterministic playback engine.
- **Decision:** Add pure Rust interpolation over fixture controls, driven only by explicit elapsed/fade durations. Do not schedule DMX from browser timers.
- **Rationale:** Pure interpolation is deterministic, unit-testable and keeps output timing ownership in the native layer. Partial scenes should not accidentally zero channels they do not mention.
- **Consequences:** 8/16-bit interpolation, zero-duration behavior, and partial-look hold behavior have tests. Sequencing, scheduler integration, HTP/LTP/priority merge, release and transport controls remain future work.



## D-021 — Restrict diagnostic full-frame output to Virtual backend
- **Date:** 2026-12-21
- **Status:** Implemented; CI verification pending
- **Context:** The original diagnostic test action transmitted a complete 512-slot frame, with 509 zero values, to whichever backend was active. This could overwrite live physical/network fixture state.
- **Decision:** Permit the diagnostic pattern only when both the selected and active output backends are Virtual. Enforce the restriction in the event handler as well as disabling the UI control.
- **Rationale:** UI visibility alone is not a safety boundary. Physical output should be tested through explicit fixture patching and live programmer submission.
- **Consequences:** The action is now labelled Virtual Test Frame; physical/network test workflows remain deliberate and separate.

## D-022 — Align scene validation with physical DMX channel identity
- **Date:** 2026-12-21
- **Status:** Implemented; regression test added
- **Context:** The project validator keyed scene values by logical attribute, while the native renderer rejects two controls for one physical channel.
- **Decision:** Scene validation permits at most one value per `(patch_id, channel_index)`, while continuing to validate the selected logical-channel index.
- **Rationale:** A project must not validate successfully and then fail when rendered by the native engine.
- **Consequences:** Added a regression test for two logical attributes targeting one physical channel.

## D-023 — Revision-checked fixture patch transactions
- **Date:** 2026-12-21
- **Status:** Implemented; frontend CI verification pending
- **Context:** Native validation is asynchronous and could finish after the active project had changed.
- **Decision:** Snapshot the project and revision, guard duplicate patch submissions, validate the full proposed document, and commit only if the revision is unchanged.
- **Rationale:** Prevents stale async results from overwriting newer project edits.
- **Consequences:** New/load/import/save paths advance the revision; project switching clears project-scoped editor selections and transient control state.



## D-024 — Centralize project state and revision ownership
- **Date:** 2026-12-21
- **Status:** Implemented as first-pass project controller
- **Context:** Project mutations were spread across the root React component, and asynchronous validation/import/load/save operations could race with edits.
- **Decision:** Introduce a project document hook that owns the active snapshot, dirty flag and monotonic revision. Project workflows capture and compare revisions before committing asynchronous results.
- **Rationale:** Prevents stale async work from replacing newer edits and establishes one mutation boundary for future undo/redo and transactions.
- **Consequences:** Project persistence and fixture patch planning are extracted into feature modules. App workspace composition remains to be decomposed.

## D-025 — Extract feature-level utilities and native project service
- **Date:** 2026-12-21
- **Status:** Implemented as an initial modularization pass
- **Context:** App.tsx contained shared type contracts, protocol mapping parsing, fixture channel classification, error formatting and project I/O alongside workspace composition.
- **Decision:** Move shared types, pure Setup patch planning, programmer channel classification, output universe parsing, shared error formatting and project persistence calls into focused modules.
- **Rationale:** Gives each workflow a clearer boundary and makes pure logic independently testable without mounting the whole UI.
- **Consequences:** Most feature JSX/state remains in App.tsx and is a known next refactoring task.
