# Open DMX — Frontend Functional Completion Plan

**Status:** Active implementation plan  
**Branch:** `feat/frontend-functional-completion`  
**Baseline:** `da1274d8a848ce04b267606b6efd82d3b65cd00f`  
**Started:** 2026-12-19

## Goal

Turn the existing Overview-only React frontend into a usable single-computer lighting console. Every visible control must perform a real operation through the native Tauri boundary or be clearly marked unavailable. No placeholder interactions, simulated fixture output, or frontend-owned DMX timing.

The frontend must preserve the accepted hybrid console layout and restrained graphite/steel-blue visual direction. Prefer dense work areas, tables, tabs, faders and contextual inspectors over generic dashboard cards.

## Delivery and audit rule

Implement one vertical slice at a time. A slice is not complete merely because its controls render.

For each slice:
1. Inspect the Rust command contract and domain types before writing UI code.
2. Implement the user workflow, including loading, empty, validation, busy, success and failure states.
3. Keep state ownership explicit; persist project data where appropriate and do not silently discard edits.
4. Add or update frontend tests for parsing, validation and state transformations where practical.
5. Run formatting/type checking/build and relevant Rust tests.
6. Audit keyboard access, focus, destructive actions, responsive behavior and error recovery.
7. Run GitHub Actions on the branch. Mark a feature Tested only after the relevant checks pass.
8. Update the Feature Tracker, UX design, Open Questions and Change Log with actual results and remaining limitations.

Do not move a slice to Tested when only the frontend build passes; native integration must also be exercised.

## Frontend work sequence

### FE-01 — Project lifecycle and Setup foundation
- New project, open project, save and save-as workflow.
- Project dirty-state tracking and unsaved-change protection.
- Project metadata display and validation feedback.
- Fixture profile library list, profile detail and mode selection.
- GDTF file import, import warnings and profile validation.
- Fixture patch creation/edit/removal with universe, address and footprint validation.
- Patch conflict visibility and multi-universe patch list.
- Network interface inventory selector and Art-Net discovery workflow.
- Serial port inventory and explicitly confirmed ENTTEC DMX USB Pro configuration.
- Persist project profiles and patches through the existing native project commands.

Acceptance: a user can create a project, import or define a profile, patch fixtures, validate the project, save it, close/reopen it and recover the same data without losing edits. Unsupported GDTF content remains visible as warnings.

### FE-02 — Control workspace / programmer
- Patched fixture selection and grouping.
- Profile-driven controls generated from the selected fixture mode.
- Correct 8-bit and 16-bit value controls.
- Attribute/logical-channel selection where multiple logical channels share a physical channel.
- Offline preview through `render_fixture_controls`.
- Explicit live submission through `render_and_submit_fixture_controls`.
- Clear separation between preview and live output, with output-state and fault feedback.

Acceptance: fixture controls produce the expected 512-slot frames for every affected universe; live submission requires an active output backend and never relies on JavaScript timers.

### FE-03 — Manual DMX and fixture control surface
- Universe selection and slot-level inspection.
- Channel faders/encoders and numeric entry.
- Fixture selection, selection ranges and keyboard operation.
- Clear indication of patched, unpatched, default and overridden values.
- Multi-universe navigation without a four-universe assumption.

Acceptance: values are validated, mapped correctly and observable in the native output diagnostics.

### FE-04 — Groups and programmer state
- Fixture groups and selection sets.
- Programmer values separated from fixture defaults and playback state.
- Clear/restore operations with confirmation where destructive.
- Deterministic behavior when selecting overlapping fixtures or attributes.

Acceptance: group operations affect only intended fixtures and generate deterministic frame previews.

### FE-05 — Scenes and playback
- Scene create/update/rename/delete.
- Capture selected fixture/programmer state.
- Scene list/banks and playback controls.
- Playback state, stop/clear and persistence.
- Define and implement HTP/LTP, priority, fade and interruption semantics before presenting advanced playback controls.

Acceptance: scene state is persisted and deterministic; do not invent merge semantics until the engine contract supports them.

### FE-06 — Effects and live mixer
- Effect editor and parameter controls.
- Fixture/attribute targeting.
- Engine-owned timing and phase; no React timer drives DMX output.
- Live mixer with explicit source/priority semantics.
- Safe stop and recovery behavior.

Acceptance: effects run in the native engine with bounded resource use and deterministic output. If the engine is not ready, keep the UI slice disabled rather than simulate it.

### FE-07 — Show Builder / timeline
- Timeline and cue organization.
- Cue ordering, duration and transitions.
- Super Scene planning only after the underlying scene/playback model is validated.
- Save/reopen and editing recovery.

Acceptance: timeline operations map to persisted show data and tested engine behavior.

### FE-08 — Touch and operator workflow
- Touch-oriented layout and control surface.
- Reusable pages/buttons and mapping.
- Responsive layout and accessibility.
- Remote operation only after a secure transport/authentication design is approved; no unauthenticated network control.

Acceptance: local Touch workflow works independently of desktop workspace navigation; remote access remains unavailable until its security design is implemented.

### FE-09 — Cross-workspace polish and regression audit
- Consistent keyboard shortcuts and focus handling.
- Resizable panels and window-size behavior.
- Empty/loading/error states across all workspaces.
- Project dirty state and global output/fault status.
- Accessibility, performance and regression audit.
- Full feature tracker reconciliation.

## Current baseline findings

At branch creation, only Overview is interactive. It exposes virtual, Art-Net and sACN output selection, network acknowledgement, start/stop, test-frame submission and scheduler diagnostics.

The native backend already exposes commands for project validation/load/save, GDTF import, fixture-frame preview/submission, network-interface inventory, Art-Net discovery and serial-port enumeration/ENTTEC Pro output. These are backend capabilities, not completed frontend workflows.

The following frontend surfaces are not yet implemented: project lifecycle, Setup, fixture profile management, GDTF file selection/import, patch editor, network interface selection/discovery UI, USB device selection UI, Control/programmer, groups, scenes, effects, live mixer, Show Builder/timeline and Touch.

## Explicit non-goals / safety boundaries

- DMX input and RDM remain deferred by the accepted first-release direction.
- No claim of ENTTEC Open DMX USB support; the current USB driver is for the buffered ENTTEC DMX USB Pro 70304 protocol.
- No claim of physical output from scheduler counters alone.
- No simulated fixture library, scene playback or effect engine.
- No automatic network transmission without explicit operator acknowledgement.
- No remote Touch control until transport and authentication are designed and reviewed.

## Progress log

- 2026-12-19: Created the dedicated implementation branch from the latest audited redesign head. Audited the current App.tsx, UX specification, feature tracker, Tauri command surface, domain fixture types and project document schema. Confirmed the Overview-only frontend gap and mapped the native commands available for the first Setup slice.


## Implementation progress — 2026-12-19

### FE-01 / FE-02 first implementation pass
- Replaced the Overview-only shell with active Overview, Setup and Control workspaces.
- Added native project open/save/validation commands using an operator-entered local path. Project edits track dirty state; new/open operations ask before discarding changes.
- Added GDTF archive file selection and import through `import_gdtf_archive`; imported profiles are appended without overwriting existing profile IDs. Importer warnings are surfaced rather than hidden.
- Added profile/mode selection, fixture patch creation, footprint/address checks, native project validation before accepting a patch, patch listing and confirmed patch removal.
- Added local network-interface and serial-port inventory, explicit Art-Net discovery, and explicit ENTTEC DMX USB Pro output setup. The UI explicitly distinguishes USB Pro from unsupported Open DMX USB.
- Added profile-driven 8-bit/16-bit programmer controls, offline frame preview, and an explicit live-submit action gated on an active output backend.
- Added an Art-Net/sACN/virtual/ENTTEC USB Pro output selector. Network/physical output remains behind explicit operator acknowledgement.
- Rust remains the sole owner of DMX scheduling; the frontend timer only refreshes display telemetry.

### Honest validation state
- Source contracts were inspected in `apps/desktop/src-tauri/src/lib.rs`, `crates/project`, `crates/domain`, `crates/engine` and `crates/fixture-import` before wiring the commands.
- A local clone/build attempt in the assistant environment was blocked because the environment could not resolve github.com. No frontend build, Rust tests, native Tauri launch or hardware test is claimed as passed.
- GitHub Actions has not yet reported a run for the current branch commits. The branch CI workflow is configured for push events on `feat/**`; CI status must be rechecked after GitHub starts the run.
- FE-01 and FE-02 are **Implemented — validation pending**, not Tested. FE-03 through FE-09 remain planned/not implemented. Scenes/effects/timeline are intentionally not faked because the current native backend has no corresponding persisted playback/effect engine.

### First-pass audit notes / known follow-ups
- Project open/save currently uses an explicit path field because the native command contract exposes path-based operations and the repository does not yet include a native file-dialog plugin. A proper native file picker should be added as a separately reviewed dependency.
- Project JSON structs use the existing Rust serde shape; native round-trip testing is still required on Windows/macOS/Linux.
- The current programmer exposes the first logical channel per physical channel. Multi-logical-channel selector UI and more complete attribute editing are still required.
- Fixture groups, programmer clear/capture semantics, scene model, playback priorities/fades, effect engine, timeline persistence and Touch page model are not yet present in the backend and remain explicit blockers for their respective stages.


### FE-03 first implementation pass — 2026-12-19
- Added a paged 512-slot manual DMX surface (16 banks of 32 channels) with slider and numeric entry.
- Values remain local until the operator explicitly submits the complete 512-slot frame.
- Added a full-frame overwrite warning and explicit acknowledgement; submission is disabled unless an output backend is active.
- This is a direct single-universe manual surface, not a merge layer with fixture programmer or future playback sources. It can overwrite that universe's complete frame by design.
- FE-03 remains Implemented — validation pending; FE-04–FE-09 remain planned.


### FE-02 / FE-04 second implementation pass — 2026-12-19
- Added a persisted `fixture_groups` collection to the project document. The field uses serde defaulting so existing schema-v1 project JSON without groups remains loadable.
- Added Rust project validation for unique/non-empty group IDs, non-empty names, unique membership and references to existing fixture patch IDs. Added a round-trip/missing-member unit test.
- Added Setup group creation from selected patched fixtures, membership editing, and deletion that preserves fixture patches.
- Added Control workspace filtering by fixture group.
- Added programmer selection for multiple logical attributes that share one physical DMX channel; values are now tracked per patch, physical channel and logical-channel index.
- Validation remains pending: Rust tests, frontend build and native runtime have not been executed in this environment.


### FE-04 / FE-05 first implementation pass — 2026-12-19
- Fixture groups are persisted in the project document with backwards-compatible serde defaults. Native validation rejects duplicate/empty groups, duplicate membership and references to missing patches.
- Setup supports creating groups from patched fixtures, editing group membership and deleting groups without deleting fixtures. Control can filter the programmer fixture list by group.
- Added persistent scene snapshots to the project document, also with backwards-compatible defaults. Native validation checks scene IDs/names, duplicate channel entries, fixture/channel/logical-channel references and value resolution.
- Control supports capturing current programmer state, recalling snapshots into the programmer (no transmission), deleting snapshots, and then using the existing explicit preview/live-submit actions.
- This is scene storage and programmer recall only. Timed playback, fade, priority and HTP/LTP merge semantics are **not implemented** because no native playback engine exists yet.
- Added Rust round-trip and invalid-reference tests for groups and scenes. These tests are written but not executed in this environment.


### FE-07 / FE-08 first implementation pass — 2026-12-19
- Added persistent show cues referencing saved scene snapshots, with order, duration and fade values. Rust validation checks cue IDs, scene references and timing bounds; a round-trip/invalid-timing test was added.
- Added a Show Builder UI for adding cues, renaming, reordering, adjusting duration/fade and removing cues. This is a saved sequence editor only; timed cue playback is not available until the native playback engine is implemented.
- Added local Touch pages with scene buttons, page/button editing and a large touch-friendly trigger grid. Pages and button-to-scene references are persisted and validated in Rust.
- Touch triggers default to programmer recall only. Immediate live triggering requires a separate explicit arm confirmation and an active healthy output backend. Remote Touch networking is not implemented.
- Audit correction: the native FixtureControl contract uses camelCase serde names. The frontend now sends `patchId`, `channelIndex` and `logicalChannelIndex` for render/submit calls; saved project snapshots continue using the project's snake_case JSON fields.
- Validation remains pending. CI is queued for commit `663f8cd940763e4362e692cd78c1bbb2fd8ef4ec`; no build/test result is claimed until it completes.
