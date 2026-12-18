# First Release Scope — Proposal for Owner Review

**Last updated:** 2026-12-18  
**Status:** Proposal only — not an approved product decision.

This proposal translates the confirmed direction (functional fidelity, single-computer first, output-first, more than four universes, internal fixture model + GDTF import) into a first operator-usable release. It does not silently change the approved roadmap.

## Proposed must-have scope
### 1. Project and setup
- Create, open, save and recover a versioned project.
- Internal fixture library with profile inspection.
- Import common GDTF single-break fixtures, with a clear warning report for partial/unsupported content.
- Patch fixtures into multiple universes with address and overlap validation.
- Fixture groups and selections.
- Basic stage layout for selecting fixtures.

### 2. Live output
- Virtual output and diagnostics.
- Art-Net 4 output with node discovery/subscription-aware unicast.
- sACN/E1.31 output with multicast/unicast, interface selection and configurable priority.
- More than four universes, with a published guaranteed target only after benchmark evidence.
- USB output for a short, exact model/firmware list verified on supported operating systems.
- Explicit output arming, endpoint status, per-universe errors and safe stop behavior.

### 3. Basic Control workspace
- Profile-driven dimmer, colour and position controls.
- Raw DMX faders for advanced/manual control.
- Scene banks with playback, fade-in/fade-out and clear/release behavior.
- Deterministic attribute contribution and documented HTP/LTP/priority semantics.
- Snapshot of current live state and safe edit/live separation.

### 4. Reliability and delivery
- Windows, macOS and Linux desktop builds.
- Offline project editing and local output.
- Crash-safe project saving and schema migrations.
- Repeatable 8/16/32-universe performance tests plus a higher stress point.
- Network interoperability tests and hardware-in-the-loop tests for every supported USB model.
- User-facing diagnostics and a concise operator quick-start guide.

## Proposed deferrals
These are candidates to defer until the core operator workflow is dependable:
- DMX input and RDM (already confirmed deferred).
- Multi-computer show synchronization.
- Browser-based Touch/remote control.
- Full 3D visualizer.
- Super Scenes timeline.
- Advanced effects editor and complex effect racks.
- MIDI/OSC/keyboard mapping editor, beyond basic keyboard shortcuts.
- Standalone/offline hardware playback and vendor-specific hardware manager.
- Full GDTF coverage for every advanced geometry, relation, macro and physical-resource feature.

## Release acceptance gates
A feature is included only when:
1. Its user workflow is implemented, not just represented by a UI control.
2. Domain and integration tests cover normal and failure paths.
3. Its behavior is documented.
4. Supported platforms and hardware are explicitly listed.
5. The feature has been exercised in a realistic show or fixture test environment.

## Decisions still needed
- Confirm which of the proposed must-haves are genuinely required for the first public release.
- Identify the exact USB interfaces available for hands-on testing.
- Confirm whether the initial Control workspace needs effects/chases or only direct attributes and scenes.
- Confirm the minimum operator workflow for a first Sunday/show-ready build.

Until the owner approves this scope, it remains a planning proposal and does not change the feature tracker or product charter.
