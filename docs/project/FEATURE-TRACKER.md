# Open DMX — Feature Tracker

**Last updated:** 2026-12-18

Statuses: Not started, In progress, Blocked, Implemented, Tested, Deferred.

| Area | Feature | Status | Notes |
|---|---|---|---|
| Foundation | React + TypeScript frontend | In progress | Frontend CI build passed in earlier run |
| Foundation | Tauri 2 shell / Rust bridge | In progress | Native launch and bridge validation pending |
| Foundation | Cross-platform CI | In progress | Latest full workspace run pending |
| Foundation | Reproducible lockfiles | Not started | npm and Cargo lockfiles not committed |
| Foundation | Repository license | Blocked | Owner decision required |
| Domain | 512-slot DMX frame | Tested | Existing boundary tests |
| Domain | Patch address validation | Tested | One-based addresses, 1..512 |
| Domain | Canonical fixture profile model | Tested | 8/16-bit physical channels, multiple logical channels, modes and functions; all-platform CI passed |
| Domain | Fixture profile validation | In progress | Footprint, offsets, overlaps, default/function ranges |
| Domain | Fixture patch overlap validation | In progress | Project-level same-universe overlap checks added |
| Import | GDTF-to-canonical first-pass conversion | In progress | Single-break 8/16-bit channels, logical channels, defaults and function ranges mapped; unsupported features generate warnings; corpus validation pending |
| Persistence | Versioned project document | Tested | Schema 1, schema 0 migration, validation and round-trip tests passed across CI platforms |
| Persistence | Atomic project save | Tested | Same-directory tempfile save and replacement test passed on Linux, Windows and macOS CI |
| Output | Driver API and capabilities | Implemented | Shared lifecycle and capability contract |
| Output | Virtual backend | Tested | In-memory backend and Tauri Overview bridge compile/tests pass; local desktop runtime still pending |
| Output | Output scheduler | Tested | Dedicated thread, monotonic ticks, coalescing, universe cap, per-universe counters and failure-isolation tests pass on all CI platforms |
| Output | Scheduler failure isolation and diagnostics | In progress | Fault-injection test added; per-universe counters now exposed in Overview telemetry; CI pending |
| Output | Art-Net ArtDmx packet encoding | Tested | 512-slot packet encoder and protocol field tests pass; IPv4/unicast validation and network interoperability are pending current CI |
| Output | Art-Net unicast UDP sender | In progress | Single configured target; discovery/subscriptions not implemented |
| Output | sACN/E1.31 sender and Tauri start command | In progress | sacn 0.12 adapter, source/priority/map configuration and UI arming; interface binding/interoperability pending |
| Output | USB buffered serial | Not started | Exact models and OS matrix required |
| Output | USB host-timed OpenDMX | Not started | Dedicated timing/driver validation required |
| Output | Device-specific USB/libusb | Not started | Model-specific drivers only |
| Output | DMX input | Deferred | Not in first-release scope |
| Output | RDM | Deferred | Not in first-release scope |
| Performance | Multi-universe benchmark harness | In progress | Virtual scheduler benchmark for 8/16/32/64 added; measurements and physical/network benchmarks pending |
| Control | Programmer, scenes and effects | Not started | No controls implemented yet |
| Timeline | Super Scenes | Not started | Future milestone |
| Integration | MIDI / OSC / keyboard mappings | Not started | Future milestone |
| Touch | Touch editor / remote operation | Not started | Future milestone |
