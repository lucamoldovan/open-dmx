# Open DMX — Project Change Log

This log records meaningful product, documentation, architecture and implementation changes.

## 2026-12-18 — Project documentation foundation

- Created the `docs/project/` documentation area.
- Added product charter with initial vision, principles and explicitly unconfirmed assumptions.
- Added feature tracker covering application foundation, Setup, fixtures, output, Control, scenes, effects, synchronization, Super Scenes, mappings, Touch, advanced tools and quality/release.
- Added discussion-driven roadmap with discovery, architecture, Setup, output, programming, effects, timeline, Touch and release milestones.
- Added architecture notes separating confirmed product constraints from proposed logical layers and open technology choices.
- Added decision log and open-question register.
- Confirmed the Daslight 5 manual functional specification as the feature reference.
- No application implementation or hardware compatibility is claimed by this documentation change.


## 2026-12-18 — Cross-platform requirement and stack proposal

- Recorded Windows, macOS and Linux as confirmed target platforms.
- Added a proposed React + TypeScript, Tauri 2 and Rust architecture for discussion; it is not yet an accepted technology decision.
- Documented the separation between the web-based presentation layer and native DMX timing/hardware engine.
- Added cross-platform hardware validation and webview consistency as explicit engineering requirements.
