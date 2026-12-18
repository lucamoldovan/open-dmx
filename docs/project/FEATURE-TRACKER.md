# Open DMX — Feature Tracker

**Last updated:** 2026-12-18

Statuses: Not started, In progress, Blocked, Implemented, Tested, Deferred.

| Area | Feature | Status | Notes |
|---|---|---|---|
| Foundation | React + TypeScript frontend scaffold | In progress | Initial shell added; build verification pending |
| Foundation | Tauri 2 desktop shell and Rust bridge | In progress | Diagnostic command scaffolded; runtime verification pending |
| Foundation | Rust workspace and domain crate | In progress | Frame/address primitives and tests added; tests not yet run |
| Foundation | Cross-platform CI | In progress | Workflow added; first run pending |
| Foundation | Developer setup and lockfiles | Not started | Reproducible local setup still required |
| Foundation | Repository license | Blocked | Owner decision required before distribution |
| Domain | 512-slot DMX frame primitive | Implemented | Fixed-size frame with one-based address access |
| Domain | Patch address range validation | Implemented | Bounds and zero-footprint validation; tests added but not yet run |
| Domain | Dynamic universe registry | Not started | No hard-coded four-universe limit |
| Domain | Canonical fixture profile model | Not started | GDTF importer maps into this model |
| Domain | Fixture patching and overlap validation | Not started | Same-universe overlap rules |
| Persistence | Versioned project schema | Not started | Format choice remains open |
| Output | Virtual output backend | Not started | First complete output vertical slice |
| Output | Output scheduler | Not started | Bounded queues, latest-frame policy, monotonic clock |
| Output | Art-Net 4 | Not started | Separate network adapter |
| Output | sACN / E1.31 | Not started | Separate network adapter |
| Output | USB buffered serial | Not started | Exact models/OS to validate |
| Output | USB host-timed OpenDMX | Not started | Dedicated timing worker |
| Output | Device-specific USB/libusb | Not started | Model-specific drivers |
| Output | DMX input | Deferred | Not in first-release scope |
| Output | RDM | Deferred | Not in first-release scope |
| Control | Programmer and raw faders | Not started | Profile-driven |
| Control | Scene banks and playback | Not started | One shared engine |
| Control | Effects and effect racks | Not started | Deterministic engine evaluation |
| Control | Edit/Blind/Live and snapshots | Not started | Safe live operation |
| Timeline | Super Scenes | Not started | Multitrack timeline |
| Integration | MIDI / OSC / keyboard mappings | Not started | Capability-gated |
| Touch | Touch editor and remote operation | Not started | Authenticated future client |
| Advanced | Visualizer / standalone / hardware manager | Not started | Later scope |
