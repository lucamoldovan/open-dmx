# Interface redesign progress — 2026-12-21

- Created branch `feat/interface-redesign`.
- Inspected all 77 pages of the Daslight 5 manual, including screenshots and quick-start workflows.
- Audited the repository's existing frontend-completion branch and preserved its project persistence, GDTF import, patch validation, fixture programmer, group management, scene snapshots, Show Builder editor and local Touch safety behavior.
- Rebased the redesign branch's working tree onto that functional foundation using a merge commit; no functional-completion code was intentionally discarded.
- Moved Setup, Control, Show Builder and Touch into direct top-level toolbar tabs; output status remains visible and opens the output/device workspace.
- Applied a compact operator-console visual pass to Setup and Control and a bank-like grid treatment to saved scene snapshots.
- Documented page-by-page coverage, fidelity boundaries, design decisions and implementation sequence in `docs/project/INTERFACE-REDESIGN.md`.
- Updated `docs/project/DECISION-LOG.md` and `docs/project/FEATURE-TRACKER.md`.
- Remaining: full Setup fixture map/2D stage, actual scene bank/effect model and playback, Properties/Contents/Advanced inspector, real Super Scenes timeline, Live Mixer and full Touch editor.
- Validation: awaiting CI for this branch. Windows desktop runtime and physical DMX tests have not been performed.


## 2026-12-21 — audit and first functional UI follow-ups

- Audited the React frontend, Rust project contract, native output command surface and all manual chapters against the current repository.
- Added `IMPLEMENTATION-AUDIT-2026-12-21.md` with verified current-state matrix, defects, dependencies and acceptance gates.
- Fixed the Art-Net discovery unit test to construct the shared `LocalIpv4Address` type from `open-dmx-network-interfaces`, rather than a nonexistent type in the sACN adapter crate.
- Removed unused imports reported by the Rust compiler.
- Added fixture patch List/Grid presentation modes.
- Added programmer feature filters for All, Dimmer, Color, Position, Gobo, Beam, Focus and Other. These are semantic filters over generic profile-driven sliders, not dedicated feature widgets yet.
- Updated the interface review, decision log and feature tracker to distinguish implemented workflows from future work.
- Opened draft PR #2 against `feat/frontend-functional-completion` to collect review/CI feedback while implementation continues.
- Validation is not yet green/confirmed for the latest branch head. The last observed CI run showed the frontend build passing and Rust tests failing on the now-corrected type path; the latest commit has not yet produced a visible check run through the repository connector.


## 2026-12-21 — persistent fixture layout

- Advanced the project schema to v2 with validated normalized fixture coordinates and 2D rotation.
- Preserved schema-v1 and schema-v0 project migration paths.
- Implemented draggable stage fixtures and 45-degree rotation in Setup.
- Fixture removal now cleans up saved layout entries, group membership and scene channel values.
- Added Rust unit tests for placement serialization/validation and schema-v1 migration. CI has not yet returned a run for these commits, so test status is pending.



- Added sequential multi-fixture patching with a validated count (1–128). Fixtures are allocated by footprint, advance to the next universe when the remaining slots cannot fit another fixture, and the complete proposed project is validated before it is committed to UI state.
- Added Shift-click stage multi-selection plus Align Left, Align Center and Distribute X. Alignment writes normalized placement coordinates back into the project layout; operations only affect selected fixtures in the currently viewed universe.


## 2026-12-21 — deterministic cue interpolation primitive

- Added a pure Rust interpolation function for fixture control states, supporting 8-bit/16-bit fade values and partial-scene hold semantics.
- Added tests for start, midpoint, completion, zero-duration transitions and partial look behavior.
- The primitive is not yet wired to Show Builder playback; no browser timing or live output behavior was added.

- Added configurable stage snap-to-grid on drag placement (normalized 2.5% increments); the operator can turn snapping off for free placement.


## Programmer contribution semantics — 2026-12-21

- Added an explicit ON/OFF contribution state to every profile-driven physical channel.
- Moving a channel slider or editing its numeric value automatically enables that channel; operators can also enable/disable it without changing its value.
- Only enabled channel contributions are sent to the native fixture-frame compiler. Disabled channels fall back to their GDTF profile defaults in the renderer.
- Scene capture now stores only enabled contributions. Scene recall restores the saved ON/OFF contribution set, and local Touch recall does the same.
- Live Touch continues to submit only the saved scene contributions; no browser-side timing or cue playback was introduced.
- Programmer contribution state is intentionally transient until captured in a scene; it is not separately persisted as project-wide mutable state.
- Validation is pending the current cross-platform CI run; no local Windows runtime or physical DMX test has been performed.
