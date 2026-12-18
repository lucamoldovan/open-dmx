# Open DMX — Feature Tracker

**Last updated:** 2026-12-18

Statuses: Not started, In progress, Blocked, Implemented, Tested, Deferred.

| Area | Feature | Status | Notes |
|---|---|---|---|
| Foundation | React + TypeScript frontend scaffold | In progress | Initial shell added; CI frontend build passed on initial commit |
| Foundation | Tauri 2 desktop shell and Rust bridge | In progress | Diagnostic command scaffolded; native workspace check pending |
| Foundation | Rust workspace and domain crate | Tested | 512-slot frame and patch-address primitives; tests passed on Windows and macOS CI |
| Foundation | Cross-platform CI | In progress | Initial workflow running; Linux/Windows/macOS workspace checks pending |
| Foundation | Developer setup and lockfiles | In progress | Startup commands documented; npm lockfile still required |
| Foundation | Repository license | Blocked | Owner decision required before distribution |
| Domain | 512-slot DMX frame primitive | Tested | Fixed-size frame with one-based address access |
| Domain | Patch address range validation | Tested | Bounds and zero-footprint validation |
| Output | Driver API and capability model | Implemented | Shared output trait and explicit capability/health structures |
| Output | Virtual output backend | In progress | In-memory latest-frame sink; tests added, CI pending |
| Output | Dynamic multi-universe storage | Implemented | No fixed four-universe cap; 16-universe test added |
| Output | Output scheduler | Not started | Bounded queues, latest-frame policy and monotonic clock still required |
| Domain | Canonical fixture profile model | Not started | GDTF importer maps into this model |
| Domain | Fixture patching and overlap validation | Not started | Same-universe overlap rules |
| Persistence | Versioned project schema | Not started | Format choice remains open |
| Output | Art-Net 4 | Not started | Separate network adapter |
| Output | sACN / E1.31 | Not started | Separate network adapter |
| Output | USB buffered serial | Not started | Exact models/OS to validate |
| Output | USB host-timed OpenDMX | Not started | Dedicated timing worker |
| Output | Device-specific USB/libusb | Not started | Model-specific drivers |
| Output | DMX input | Deferred | Not in first-release scope |
| Output | RDM | Deferred | Not in first-release scope |
| Control | Programmer, scenes and effects | Not started | Profile-driven shared engine |
| Control | Edit/Blind/Live and snapshots | Not started | Safe live operation |
| Timeline | Super Scenes | Not started | Multitrack timeline |
| Integration | MIDI / OSC / keyboard mappings | Not started | Capability-gated |
| Touch | Touch editor and remote operation | Not started | Authenticated future client |
| Advanced | Visualizer / standalone / hardware manager | Not started | Later scope |
