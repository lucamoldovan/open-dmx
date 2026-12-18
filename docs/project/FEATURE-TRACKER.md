# Open DMX — Feature Tracker

**Last updated:** 2026-12-18

Statuses: Not started, In progress, Blocked, Implemented, Tested, Deferred.

| Area | Feature | Status | Notes |
|---|---|---|---|
| Foundation | React + TypeScript frontend | In progress | Frontend CI build passed in earlier run |
| Foundation | Tauri 2 shell / Rust bridge | In progress | Virtual-output bridge compiled/tested on all CI platforms; network commands in current CI; local desktop launch/runtime pending |
| Foundation | Cross-platform CI | Tested | Expanded frontend build, Rust tests and checks passed on Ubuntu, Windows and macOS in run 50260506383; the later ArtPoll codec tests are awaiting the next run |
| Foundation | Reproducible lockfiles | Implemented | `package-lock.json` and `Cargo.lock` generated/committed; CI uses npm ci and cargo --locked |
| Foundation | Repository license | Blocked | Owner decision required |
| Domain | 512-slot DMX frame | Tested | Existing boundary tests |
| Domain | Patch address validation | Tested | One-based addresses, 1..512 |
| Domain | Canonical fixture profile model | Tested | 8/16-bit physical channels, multiple logical channels, modes and functions; all-platform CI passed |
| Domain | Fixture profile validation | Tested | Footprint, offsets, overlaps, default/function ranges covered by tests |
| Domain | Fixture patch overlap validation | Tested | Project-level same-universe overlap tests pass across CI platforms |
| Import | GDTF-to-canonical first-pass conversion | In progress | Single-break 8/16-bit channels, logical channels, defaults and function ranges mapped; unsupported features generate warnings; corpus validation pending |
| Persistence | Versioned project document | Tested | Schema 1, schema 0 migration, validation and round-trip tests passed across CI platforms |
| Persistence | Atomic project save | Tested | Same-directory tempfile save and replacement test passed on Linux, Windows and macOS CI |
| Output | Driver API and capabilities | Implemented | Shared lifecycle and capability contract |
| Output | Virtual backend | Tested | In-memory backend and Tauri Overview bridge compile/tests pass; local desktop runtime still pending |
| Output | Output scheduler | Tested | Dedicated thread, monotonic ticks, coalescing, universe cap, per-universe counters and failure-isolation tests pass on all CI platforms |
| Output | Scheduler failure isolation and diagnostics | Tested | Fault-injection tests pass; per-universe counters exposed through native status and Overview UI (latest UI CI pending) |
| Output | Art-Net ArtDmx packet encoding | Tested | 512-slot packet encoder and protocol field tests pass; IPv4/unicast validation passed in run 50260506383; network interoperability remains pending |
| Output | ArtPoll / ArtPollReply packet codec | In progress | ArtPoll encoder and ArtPollReply parser added with unit tests; cross-platform CI pending; no network polling lifecycle or interface selection yet |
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
