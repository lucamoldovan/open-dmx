# Open DMX — Architecture Notes

**Status:** Approved product direction; initial implementation layers in active validation  
**Last updated:** 2026-12-18

## Product constraints
- Windows, macOS and Linux desktop support.
- React + TypeScript UI, Tauri 2 shell, Rust native core.
- Single-computer / single-operator first release.
- Functional/workflow fidelity over pixel-identical Daslight recreation.
- Offline core operation.
- Output first; DMX input and RDM deferred.
- More than four universes from the first architecture; numeric guaranteed capacity remains benchmark-gated.
- Canonical internal fixture model with GDTF import.
- No JavaScript timers or UI rendering loop may own DMX output timing.

## Current Rust workspace
- `crates/domain`: 512-slot frame, patch address, canonical fixture profile/channel/mode and fixture patch types.
- `crates/project`: versioned project document, validation, patch overlap detection, JSON codec and atomic-save prototype.
- `crates/fixture-import`: GDTF archive parser boundary and import inspection report. Full canonical mapping is not complete.
- `crates/output-api`: common driver lifecycle, capability and frame submission contract.
- `crates/output-virtual`: in-memory output backend.
- `crates/output-scheduler`: dedicated worker, bounded universe count, latest-frame coalescing and per-universe diagnostics.
- `crates/output-artnet`: ArtDmx packet encoder and unicast UDP output adapter.
- `crates/output-sacn`: ANSI E1.31-2018 sender adapter.
- `apps/desktop/src-tauri`: desktop bridge, native app shell and safe virtual-output commands for start/submit/status/stop.

## Output scheduler contract
The scheduler owns its driver on a dedicated Rust thread. Producers submit complete 512-slot frames keyed by application `UniverseId`.

- At most one pending frame is retained per universe; a newer pending frame replaces the older one.
- Distinct active/pending universes are bounded by configuration. The initial default is 64 as a resource guard, not a guaranteed product capacity.
- A monotonic clock drives output ticks. The default tick is 25 ms (40 Hz); intervals below 23 ms are rejected in this initial implementation.
- Every active universe is refreshed each tick, even if its data did not change.
- A slow tick does not cause catch-up bursts; the next deadline is moved forward.
- Errors are recorded globally and per universe. A failed universe does not prevent other universes being attempted.
- Shutdown stops the worker and invokes the driver's stop method. The scheduler does not inject a universal blackout frame.

The 23 ms lower bound and 25 ms default are engineering defaults for the current prototype, not a published performance guarantee. Protocol and hardware-specific timing limits still apply.

## Output adapters
### Virtual
The in-memory backend stores the latest full frame per application universe. It is the default safe test backend and does not touch physical devices.

### Art-Net 4
The first adapter encodes full 512-slot ArtDmx packets (OpDmx, protocol revision 14) and sends them to a configured unicast target on UDP port 6454. It requires an explicit mapping from application universe IDs to 15-bit Art-Net Port-Addresses. Duplicate and out-of-range mappings are rejected. Art-Net discovery, subscriptions and node management are not implemented yet.

Art-Net 4's current specification requires ArtDmx unicast to subscribed nodes; this implementation intentionally does not enable broadcast. A configured target is not evidence that a node has subscribed or that a fixture received the data.

### sACN / E1.31
The adapter uses the Rust `sacn` crate, registers configured data universes and sends 513 bytes per universe: Null START Code plus 512 DMX slots. Application universe IDs map explicitly to sACN universes 1–63999. Priority and preview-data mode are configurable. The scheduler's continuous refresh cadence provides repeated data; packet timing and keep-alive behavior require network integration testing.

The adapter currently uses IPv4 multicast defaults. Interface binding, explicit unicast destinations, source CID persistence and synchronization groups remain follow-up work.

## Canonical fixture model
A profile has manufacturer/model identity and one or more modes. A mode has a footprint and channel definitions. A physical channel carries one or two zero-based byte offsets (coarse/MSB to fine/LSB), 8/16-bit resolution and one or more mutually exclusive logical channels. Each logical channel carries a semantic attribute, default value and DMX function ranges.

Validation rejects invalid footprints, duplicate mode names, overlapping physical channel slots, invalid resolution layouts, out-of-range defaults and invalid function ranges. More advanced GDTF concepts such as multiple DMX breaks, channel sets, virtual channels, geometry-linked emitters, relations and complex sub-fixtures are not yet represented.

## GDTF importer boundary
The importer parses GDTF archives with the `gdtf` crate and performs a first-pass conversion into canonical profiles for single-break 8/16-bit DMX channels. It maps physical offsets, multiple logical channels, default values and DMX function ranges. It rejects unsupported channel widths/breaks and reports warnings for geometry/resource metadata, channel sets, relations, macros, snap/fade timing and other features not represented yet. No unsupported feature may be silently treated as imported. The parser dependency still requires license, version, security and curated-corpus review before release.

## Project persistence
The project crate currently has schema version 1, profile/patch validation, overlap detection, schema 0-to-1 migration, JSON encoding/decoding and a same-directory temporary-file atomic-save prototype.

JSON is a development codec only. The final public project container, extension, asset packaging, recovery UX and migration policy are not yet approved. The schema must not be treated as stable for external integrations yet.

## USB hardware policy
No physical USB driver is implemented. Device families remain separate:
1. Buffered FTDI serial (ENTTEC DMX USB Pro family and only individually verified compatible models).
2. Host-timed OpenDMX-style interfaces.
3. Device-specific USB/libusb devices.

Exact model, firmware and OS combinations require a compatibility matrix and hardware-in-the-loop tests. Connector type or chipset alone is not proof of compatibility.

See [USB Compatibility Matrix](USB-COMPATIBILITY-MATRIX.md) and [Performance and Failure Test Plan](PERFORMANCE-AND-FAILURE-TEST-PLAN.md).

## Safety and failure policy — current engineering baseline
- Never silently switch a configured output endpoint to another device.
- Surface disconnects and send failures; preserve per-universe diagnostics.
- Keep output disabled until an operator explicitly arms a configured backend.
- Do not assume that sending all-zero DMX is a universally safe stop action.
- sACN stream termination is handled by the sender's drop behavior; Art-Net currently stops transmitting when the app stops.
- USB safe-stop behavior must be defined per adapter model and rig before physical support is enabled.

## Validation still required
- CI test/check/format results for all workspace crates on Windows, macOS and Linux.
- Live Art-Net node and sACN receiver interoperability tests.
- GDTF mapping from a curated real-world profile corpus.
- Atomic-save replacement behavior on Windows, macOS and Linux.
- Benchmarks at 8, 16 and 32 universes at 25 ms, with 64 as a stress point.
- USB hardware/firmware/OS matrix and disconnect tests.
- Tauri bridge, packaging and UI integration.

## Protocol and parser references
- [Art-Net 4 Protocol Specification](https://art-net.org.uk/downloads/art-net.pdf) — ArtDmx packet structure, Port-Address and unicast/subscription behavior.
- [sacn 0.12.0 Rust documentation](https://docs.rs/sacn/0.12.0/sacn/) — ANSI E1.31-2018 sender/receiver implementation and universe limits.
- [GDTF 0.3.0 Rust documentation](https://docs.rs/gdtf/0.3.0/gdtf/) — parser/object model; its own documentation describes the parser as fairly lax and focused on close-to-spec object representation.
- [GDTF 1.2 standard overview](https://gdtf-share.com/) — external fixture-description format reference.

These are implementation references, not evidence that the Open DMX adapters have passed interoperability testing.
