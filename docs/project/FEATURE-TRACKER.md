# Open DMX — Feature Tracker

**Last updated:** 2026-12-18

Statuses: Not started, In progress, Blocked, Implemented, Tested, Deferred.

| Area | Feature | Status | Notes |
|---|---|---|---|
| Foundation | React + TypeScript frontend | In progress | Frontend CI build passed in earlier run |
| Foundation | Tauri 2 shell / Rust bridge | In progress | Virtual-output bridge compiled/tested on all CI platforms; network commands in current CI; local desktop launch/runtime pending |
| Foundation | Cross-platform CI | Tested | Expanded frontend build, Rust tests and checks passed on Ubuntu, Windows and macOS in run 50260506383; ArtPoll codec tests passed in run 50263698948; run 50266024834 passed frontend plus Linux/Windows; macOS queued. Latest network inventory, stable sACN CID, project/GDTF commands and ENTTEC USB Pro driver await run 50270751201 |
| Foundation | Reproducible lockfiles | Implemented | `package-lock.json` and `Cargo.lock` generated/committed; CI uses npm ci and cargo --locked |
| Foundation | Repository license | Blocked | Owner decision required |
| Foundation | Shared network-interface inventory | In progress | Uses netdev for cross-platform interface state, index, point-to-point flag, MAC and IPv4/netmask/broadcast metadata; latest cross-platform CI pending |
| Domain | 512-slot DMX frame | Tested | Existing boundary tests |
| Domain | Patch address validation | Tested | One-based addresses, 1..512 |
| Domain | Canonical fixture profile model | Tested | 8/16-bit physical channels, multiple logical channels, modes and functions; all-platform CI passed |
| Domain | Fixture profile validation | Tested | Footprint, offsets, overlaps, default/function ranges covered by tests |
| Domain | Fixture patch overlap validation | Tested | Project-level same-universe overlap tests pass across CI platforms |
| Import | GDTF-to-canonical first-pass conversion | In progress | Single-break 8/16-bit channels, logical channels, defaults and function ranges mapped; unsupported features generate warnings; corpus validation pending |
| Import | Native GDTF import command | In progress | Tauri command accepts archive bytes and returns converted profiles plus warnings; frontend file selection and latest cross-platform CI pending |
| Persistence | Versioned project document | Tested | Schema 1, schema 0 migration, validation and round-trip tests passed across CI platforms |
| Persistence | Native project load/save/validation commands | In progress | Tauri commands expose validated load and atomic save; UI file-dialog integration and latest cross-platform CI pending |
| Persistence | Project input hardening | In progress | Rejects universe 0 and schema-version integer overflow; new tests await CI |
| Persistence | Atomic project save | Tested | Same-directory tempfile save and replacement test passed on Linux, Windows and macOS CI |
| Output | Driver API and capabilities | Implemented | Shared lifecycle and capability contract |
| Output | Virtual backend | Tested | In-memory backend and Tauri Overview bridge compile/tests pass; local desktop runtime still pending |
| Output | Output scheduler | Tested | Dedicated thread, monotonic ticks, coalescing, universe cap, per-universe counters and failure-isolation tests pass on all CI platforms |
| Output | Atomic multi-universe batch submission | In progress | Whole-batch capacity preflight and all-or-nothing pending-frame updates added; tests await CI |
| Engine | Fixture-to-DMX frame compiler | In progress | Profile validation, patch overlap checks, explicit logical-channel controls, 8/16-bit MSB-first encoding and universe isolation; tests await CI |
| Engine | Offline fixture-frame preview command | In progress | Returns complete rendered 512-slot frames without requiring an active output backend; CI pending |
| Output | Scheduler failure isolation and diagnostics | Tested | Fault-injection tests pass; per-universe counters exposed through native status and Overview UI (latest UI CI pending) |
| Output | Art-Net ArtDmx packet encoding | Tested | 512-slot packet encoder and protocol field tests pass; IPv4/unicast validation passed in run 50260506383; network interoperability remains pending |
| Output | ArtPoll / ArtPollReply packet codec | Tested | Encoder/parser unit tests passed cross-platform in CI run 50263698948 |
| Output | Art-Net explicit-interface discovery service | In progress | Bounded UDP/6454 ArtPoll polling, response collection, malformed-packet filtering and MAC/BindIndex de-duplication; caller selects interface IPv4; Tauri resolves OS-reported broadcast metadata and accepts only matching directed or explicit limited broadcast; new tests await CI |
| Output | Art-Net unicast UDP sender | In progress | Single configured IPv4 unicast target, 15-bit Port-Address and one-based application-universe validation; transport errors fault the driver; discovery/subscriptions are separate and not automatically coupled |
| Output | sACN/E1.31 sender and Tauri start command | In progress | sacn 0.12 adapter, source/priority/map, one-based application-universe validation, optional explicit IPv4 interface binding, persistent CID, network-output arming and transport fault/recovery state; CI/interoperability pending |
| Output | USB buffered serial | In progress | ENTTEC DMX USB Pro single-port widget protocol encoder and serial driver added; serial write failure faults/releases the handle; no physical hardware verification yet |
| Output | USB serial port enumeration | In progress | Native command lists available serial ports; serialport 4.7.3 built without default libudev feature; CI pending |
| Output | USB host-timed OpenDMX | Not started | Dedicated timing/driver validation required |
| Output | Device-specific USB/libusb | Not started | Model-specific drivers only |
| Output | DMX input | Deferred | Not in first-release scope |
| Output | RDM | Deferred | Not in first-release scope |
| Performance | Multi-universe benchmark harness | In progress | Virtual scheduler benchmark for 8/16/32/64 added; measurements and physical/network benchmarks pending |
| Control | Programmer, scenes and effects | Not started | No controls implemented yet |
| Timeline | Super Scenes | Not started | Future milestone |
| Integration | MIDI / OSC / keyboard mappings | Not started | Future milestone |
| Touch | Touch editor / remote operation | Not started | Future milestone |


## Frontend UX increment — 2026-12-18
- Hybrid shell direction accepted (D-015): global top bar, persistent left workspace rail and flexible central work area.
- Initial Overview/output UI now uses the accepted shell and visual language.
- Frontend CI run [50276099856](https://github.com/lucamoldovan/open-dmx/actions/runs/50276099856): lockfile generation and `npm ci` / `npm run build` passed. Rust workspace tests/checks in that run were still in progress at the time of this tracker update.
- Setup, Control, Show Builder and Touch remain unimplemented and disabled. No fixture programming or project file-dialog workflow is claimed.
- Local native Tauri launch and hardware/network interoperability remain unverified.


## Frontend visual redesign — 2026-12-18
- Owner requested a closer, simpler lighting-console feel: fewer cards, no purple accent and less generic/AI-dashboard styling.
- Created `feat/daslight-inspired-ui-redesign` from `feat/frontend-hybrid-shell`.
- Reworked Overview into a compact output-console layout with neutral graphite surfaces, restrained steel-blue selection, a contextual monitor and table-based universe diagnostics.
- The redesign improves visual/workflow direction but is not full Daslight 5 layout parity: fixture groups, scene banks, programmer, live mixer, faders, FX and timeline remain unimplemented.
- Frontend CI run for redesign commit `bd08c72655da964349e9f995a291ad7f61b1e00b` was pending at the last check; do not mark the redesign tested until the workflow completes.


## Frontend visual polish — 2026-12-18
- Added a focused styling pass for operational states, focus visibility, table readability, warning/fault cues and narrow-window layout.
- No new workspace or output capability is claimed; only the existing Overview vertical slice is interactive.
- Validation for the latest styling commit is pending CI.


## Cross-platform output audit — 2026-12-18
- Fixed the failing network-interface crate by moving from unsupported `if-addrs` metadata calls to `netdev`; the cross-platform build must still pass before this is marked Tested.
- Added stricter Art-Net target and application-universe validation, transport fault states and explicit global-broadcast discovery handling.
- Added sACN application-universe validation and driver recovery reporting; hardened ENTTEC serial fault behavior and scheduler state recovery.
- Fixed native-core readiness reporting and mapped-universe test-frame selection in the Overview UI.
- CI for the complete audited head is pending. Local Tauri launch and physical/network output remain unverified.


## Daslight manual interface redesign — 2026-12-21
- New branch: `interface-redesign`, based on the latest `feat/daslight-inspired-ui-redesign` head.
- Manual coverage: all 77 pages reviewed; page-by-page topic map and extracted UI behavior recorded in `docs/project/INTERFACE-REDESIGN.md`.
- Setup UI prototype: fixture library search, patch options, universe channel grid/list, sample fixture footprints, 2D stage and properties panel.
- Control UI prototype: banks, scene trigger/edit affordances, fixture stage, feature/raw-fader programmer, scene inspector and optional Live Mixer drawer.
- Touch UI prototype: page controls, edit toggle, grid and eight documented control palette entries.
- **Status:** visual prototype only. Demo data is not persisted or connected to Rust. Scene playback, effects, channel merge, real patching, fixture profile import, timeline, mappings and remote Touch remain Not started.
- **Validation:** pending frontend CI and Windows desktop runtime review. No hardware output is connected to these demo controls.
