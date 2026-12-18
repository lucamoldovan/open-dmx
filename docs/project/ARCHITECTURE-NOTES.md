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
- `crates/engine`: profile-driven fixture control validation and deterministic complete-universe frame compilation.
- `crates/fixture-import`: GDTF parser boundary and first-pass conversion into canonical single-break 8/16-bit profiles, with explicit warnings for unsupported structures.
- `crates/output-api`: common driver lifecycle, capability and frame submission contract.
- `crates/output-virtual`: in-memory output backend.
- `crates/output-scheduler`: dedicated worker, bounded universe count, latest-frame coalescing and per-universe diagnostics.
- `crates/output-artnet`: ArtDmx packet encoder, unicast UDP output adapter, ArtPoll/ArtPollReply codec and bounded explicit-interface discovery service.
- `crates/output-sacn`: ANSI E1.31-2018 sender adapter.\n- `crates/network-interfaces`: protocol-neutral OS interface inventory, IPv4/netmask/broadcast metadata and link state.
- `crates/output-enttec-pro`: single-universe buffered ENTTEC DMX USB Pro serial-widget output driver.
- `apps/desktop/src-tauri`: desktop bridge for output lifecycle, Art-Net discovery, local interface inventory, fixture rendering, project validation/load/atomic-save and GDTF archive import. It also persists the stable sACN source CID. The UI/file-dialog integration is still pending. The native bridge exposes a side-effect-free fixture-frame preview command, returning complete 512-slot frames without requiring an active output backend.

## Output scheduler contract
The scheduler owns its driver on a dedicated Rust thread. Producers submit complete 512-slot frames keyed by application `UniverseId`.

- At most one pending frame is retained per universe; a newer pending frame replaces the older one.
- Multi-universe batches are capacity-preflighted and inserted under one lock, so capacity rejection cannot partially queue a project render.
- Distinct active/pending universes are bounded by configuration. The initial default is 64 as a resource guard, not a guaranteed product capacity.
- A monotonic clock drives output ticks. The default tick is 25 ms (40 Hz); intervals below 23 ms are rejected in this initial implementation.
- Every active universe is offered to its driver each tick, even if its data did not change. Buffered device drivers may suppress identical physical writes when the hardware continues refreshing its internal frame buffer.
- A slow tick does not cause catch-up bursts; the next deadline is moved forward.
- Errors are recorded globally and per universe. A failed universe does not prevent other universes being attempted. Per-universe send/error counters are exposed through the Tauri status command and Overview telemetry.
- Shutdown stops the worker and invokes the driver's stop method. The scheduler does not inject a universal blackout frame.

The 23 ms lower bound and 25 ms default are engineering defaults for the current prototype, not a published performance guarantee. Protocol and hardware-specific timing limits still apply.

## Output adapters
### Virtual
The in-memory backend stores the latest full frame per application universe. It is the default safe test backend and does not touch physical devices. It is selectable from the Overview workspace.

### Art-Net 4
The adapter encodes full 512-slot ArtDmx packets (OpDmx, protocol revision 14) and sends them to a configured IPv4 unicast target on UDP port 6454. It requires an explicit mapping from application universe IDs to 15-bit Art-Net Port-Addresses. Duplicate and out-of-range mappings are rejected.

The Overview workspace and Tauri bridge expose explicit target/mapping configuration and a mandatory network-output acknowledgement enforced again by the native command. The discovery codec parses ArtPollReply identity and output Port-Addresses. The discovery service binds UDP/6454 to an explicitly supplied local interface IPv4, enables broadcast, sends ArtPoll to the caller-supplied broadcast IPv4, collects replies for a bounded 100–5000 ms window and de-duplicates by MAC/BindIndex. A Tauri command exposes this operation. A separate native command enumerates interface names, indexes, operational state, MAC addresses and IPv4 address/netmask/OS-reported broadcast tuples. The Art-Net discovery call still requires the caller to explicitly pair an interface IPv4 with its broadcast address; frontend selection and live discovery validation remain outstanding. Discovery does not automatically change the ArtDmx target, which remains a separately configured unicast endpoint. Subscription-aware routing and live hardware interoperability remain outstanding.

### sACN / E1.31
The adapter uses the Rust `sacn` crate, registers configured data universes and sends 513 bytes per universe: Null START Code plus 512 DMX slots. Application universe IDs map explicitly to sACN universes 1–63999. Priority and preview-data mode are configurable.

The Overview workspace and Tauri bridge expose source name, priority and universe mapping with a mandatory network-output acknowledgement enforced again by the native command. The adapter uses IPv4 multicast by default and can bind to an explicitly supplied local IPv4 interface through `SacnSource::with_cid_ip` (or use `with_cid_v4` for OS-selected routing). Per-universe unicast destinations and synchronization groups remain follow-up work. The Tauri bridge creates a UUID CID once in the application config directory using an atomic file write and reuses it on later starts; an invalid stored CID is surfaced as an error rather than silently rotating the source identity. The scheduler refreshes active universes on its 25 ms cadence, so unchanged sACN data is currently transmitted continuously rather than using a lower-rate keep-alive policy; this is correct for a steady refresh baseline but can be optimized after packet-level tests.

Network output startup and a successful UDP send do not prove receiver subscription, packet delivery or fixture response. Hardware/network interoperability testing remains mandatory.

## Fixture rendering engine
The `crates/engine` crate accepts validated canonical profiles, patches and explicit fixture controls. It validates profile references, mode names, patch addresses, universe IDs and patch overlap before rendering. Physical channels default to the first logical channel's declared default; explicit controls select a logical-channel index and value. Eight-bit values write one slot; sixteen-bit values write coarse/MSB then fine/LSB. Multiple logical channels on one physical channel are mutually exclusive in this first renderer: conflicting simultaneous controls are rejected instead of silently choosing one. The result is a complete `DmxFrame` per application universe. The Tauri `render_and_submit_fixture_controls` command compiles all frames before submitting them through the scheduler's atomic multi-universe batch API. Scene merging, HTP/LTP, fades and programmer override semantics are not implemented by this primitive.

## Canonical fixture model
A profile has manufacturer/model identity and one or more modes. A mode has a footprint and physical channel definitions. A physical channel carries one or two zero-based byte offsets (coarse/MSB to fine/LSB), 8/16-bit resolution and one or more mutually exclusive logical channels. Each logical channel carries a semantic attribute, default value and DMX function ranges.

Validation rejects invalid footprints, duplicate mode names, overlapping physical channel slots, invalid resolution layouts, out-of-range defaults and invalid function ranges. More advanced GDTF concepts such as multiple DMX breaks, channel sets, virtual channels, geometry-linked emitters, relations and complex sub-fixtures are not yet represented.

## GDTF importer boundary
The importer parses GDTF archives with the `gdtf` crate and performs a first-pass conversion into canonical profiles for single-break 8/16-bit DMX channels. It maps physical offsets, multiple logical channels, defaults and DMX function ranges. It rejects unsupported channel widths/breaks and reports warnings for geometry/resource metadata, channel sets, relations, macros, snap/fade timing, explicit initial-function selection and other features not represented yet.

No unsupported feature may be silently treated as imported. The parser dependency still requires license, version, security and curated-corpus review before release. See [GDTF Import Mapping](GDTF-IMPORT-MAPPING.md).

## Project persistence
The project crate currently has schema version 1, profile/patch validation, overlap detection, schema 0-to-1 migration, JSON encoding/decoding and a same-directory temporary-file atomic-save prototype. Tests cover round-trip, migration, overlap rejection and replacement of an existing file.

JSON is a development codec only. The final public project container, extension, asset packaging, recovery UX and migration policy are not yet approved. The schema must not be treated as stable for external integrations yet. Project persistence is not yet exposed in the desktop UI.

## USB hardware policy
A model-specific output prototype exists for the single-universe ENTTEC DMX USB Pro 70304 buffered serial-widget protocol. It sends full frames only when content changes, allowing the device's internal buffer to maintain DMX refresh. The native bridge enumerates serial ports and requires explicit physical-output confirmation before opening the selected port. Packet/config tests exist, but no hardware-in-the-loop verification has been performed. It does not claim support for Open DMX USB, Pro Mk2 dual-port mode or generic FTDI adapters. Device families remain separate:
1. Buffered FTDI serial (ENTTEC DMX USB Pro family and only individually verified compatible models).
2. Host-timed OpenDMX-style interfaces.
3. Device-specific USB/libusb devices.

Exact model, firmware and OS combinations require a compatibility matrix and hardware-in-the-loop tests. Connector type or chipset alone is not proof of compatibility.

See [USB Compatibility Matrix](USB-COMPATIBILITY-MATRIX.md) and [Performance and Failure Test Plan](PERFORMANCE-AND-FAILURE-TEST-PLAN.md).

## Safety and failure policy — current engineering baseline
- Network output requires an explicit acknowledgement in the Overview workspace.
- Never silently switch a configured output endpoint to another device.
- Surface disconnects and send failures; preserve per-universe diagnostics.
- Do not assume that sending all-zero DMX is a universally safe stop action.
- sACN stream termination is handled by the sender's drop behavior; Art-Net currently stops transmitting when the app stops.
- USB safe-stop behavior must be defined per adapter model and rig before physical support is enabled.
- The Overview test-frame action sends live data when a network backend is active; operators must verify destination and universe mapping first.

## Validation status
- The frontend build and full Rust workspace tests/checks passed on Ubuntu, Windows and macOS in CI run [50258420826](https://github.com/lucamoldovan/open-dmx/actions/runs/50258420826).
- Reproducible `package-lock.json` and `Cargo.lock` are now committed; the expanded CI workflow uses `npm ci` and `cargo --locked`.
- That run verified the domain, project schema/migration/atomic replacement, scheduler coalescing/failure isolation, virtual backend and virtual-output Tauri bridge.
- Expanded CI run [50260506383](https://github.com/lucamoldovan/open-dmx/actions/runs/50260506383) passed lockfile generation, frontend build, Rust workspace tests and Rust workspace checks on Ubuntu, Windows and macOS. Follow-up run [50263698948](https://github.com/lucamoldovan/open-dmx/actions/runs/50263698948) passed the ArtPoll/ArtPollReply packet codec tests. Run [50266024834](https://github.com/lucamoldovan/open-dmx/actions/runs/50266024834) passed the frontend and Linux/Windows Rust test/check jobs; macOS was still queued at the last check. The latest additions (live discovery service, fixture-rendering engine, atomic batch queue, sACN interface binding and native project/GDTF commands) are being validated in the current CI run [50266959237](https://github.com/lucamoldovan/open-dmx/actions/runs/50266959237).
- Live Art-Net node and sACN receiver interoperability tests remain pending.
- GDTF import corpus validation remains pending.
- USB hardware/firmware/OS matrix and disconnect tests remain pending.
- Tauri installer/package builds and local operator workflow testing remain pending.

## Protocol and parser references
- [Art-Net 4 Protocol Specification](https://art-net.org.uk/downloads/art-net.pdf) — ArtDmx packet structure, Port-Address and unicast/subscription behavior.
- [sacn 0.12.0 Rust documentation](https://docs.rs/sacn/0.12.0/sacn/) — ANSI E1.31-2018 sender/receiver implementation and universe limits.
- [GDTF 0.3.0 Rust documentation](https://docs.rs/gdtf/0.3.0/gdtf/) — parser/object model; parser coverage must be validated independently.
- [GDTF Share](https://gdtf-share.com/) — fixture-description ecosystem reference.


## Native project and fixture-import boundary
- The Tauri native layer exposes project validation, load and save commands using the `open-dmx-project` crate. Save uses the existing same-directory atomic-write implementation; schema validation remains centralized in the project crate.
- The Tauri native layer accepts GDTF archive bytes and an optional filename, delegates conversion to `open-dmx-fixture-import`, and returns canonical profiles with warnings. The importer remains a separate crate and does not depend on Tauri.
- Project JSON remains the development codec and the final public project container/extension is still undecided. The UI/file-dialog integration is deliberately deferred to the frontend phase.
- The new Tauri commands and serialization boundary are awaiting cross-platform CI; successful compilation does not establish native desktop runtime or real fixture-corpus compatibility.



### USB — ENTTEC DMX USB Pro (first buffered serial prototype)
The first USB adapter is deliberately narrow: one configured serial port mapped to one application universe, targeting the ENTTEC DMX USB Pro 70304 buffered widget protocol. The driver opens the selected serial port at the documented virtual-COM setting, sends Label 0x06 messages with a 513-byte payload (Null START Code plus 512 slots), and skips identical frames because the buffered widget continues outputting its last frame. It closes the serial handle on stop. It does not claim support for ENTTEC Open DMX USB, Pro Mk2 dual-port mode, or generic FTDI devices.

The native bridge exposes serial-port enumeration and a physical-output start command with a second native-side confirmation. The driver does not inject a blackout on stop; the correct hold/blackout behavior is still an explicit rig-policy question. The serial-port library is configured without its default libudev feature to avoid adding a runtime libudev dependency, though Linux port-enumeration metadata may be reduced. Packet codec tests do not establish device compatibility; hardware tests across all three desktop OSes remain required.

References: [ENTTEC DMX USB Pro API specification](https://cdn.enttec.com/pdf/assets/70304/70304_DMX_USB_PRO_API.pdf), [ENTTEC DMX USB Pro product specifications](https://www.enttec.com/product/dmx-usb-interfaces/dmx-usb-pro-professional-1u-usb-to-dmx512-converter/), [serialport 4.7.3 documentation](https://docs.rs/serialport/4.7.3/serialport/).

## Project persistence hardening
- Project validation rejects application universe ID 0, even when a patch has been deserialized from JSON.
- Schema-version parsing uses checked conversion rather than truncating oversized unsigned JSON integers into a valid legacy version.
- Tauri commands expose project validation, load through the versioned decoder and same-directory atomic save.
- The final public project container/extension and asset packaging remain undecided; the current JSON codec is still a development format.
