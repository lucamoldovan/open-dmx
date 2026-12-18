# Open DMX — Project Change Log

## 2026-12-18 — Project documentation foundation
- Created persistent project documentation and established the Daslight 5 manual functional specification as reference.
- No application implementation or hardware compatibility was claimed.

## 2026-12-18 — Stack and output direction approved
- Recorded Windows, macOS and Linux support; React + TypeScript, Tauri 2 and Rust.
- Recorded broad common USB-DMX, Art-Net 4 and sACN/E1.31 targets.
- Documented distinct buffered serial, host-timed USB and device-specific USB/libusb driver families.

## 2026-12-18 — First-release direction and pre-coding architecture
- Owner confirmed functional fidelity, single-computer first release, output-first scope, canonical fixture model with GDTF import and more than four universes.
- Added the final pre-coding architecture baseline.

## 2026-12-18 — Repository audit and desktop foundation scaffold
- Audited remote `main`: documentation-only repository, with no application manifests, source, tests, CI or license.
- Added [Repository Audit](REPOSITORY-AUDIT.md) and a separate `feat/desktop-foundation` branch to preserve `main`.
- Added React + TypeScript/Vite frontend, Tauri 2 shell, Rust workspace, initial DMX domain primitives and cross-platform CI.
- Initial CI frontend build and domain tests passed on available runners; full workspace checks were still running at the time of this update.

## 2026-12-18 — Output contract and virtual backend
- Added a shared output-driver trait with explicit capabilities, health and lifecycle.
- Added an in-memory virtual backend that stores the latest complete frame per universe.
- Added a 16-universe test and latest-frame replacement test.
- CI verification for this increment is pending. No network or physical output backend is implemented.

## 2026-12-18 — CI follow-up and documentation cleanup
- Initial full Rust workspace checks exposed a missing Tauri icon asset; added the application icon and corrected the Tauri library target name.
- Clarified that the original top-level implementation roadmap is a historical planning reference; the active milestone tracker is `docs/project/ROADMAP.md`.
- Re-ran cross-platform CI against the corrected foundation. Final results are pending.

## 2026-12-18 — Scheduler, network output, fixture and project vertical slices
- Added a dedicated Rust output worker with monotonic fixed-cadence refresh, bounded universe count, latest-frame coalescing, shutdown and per-universe diagnostics.
- Added Art-Net 4 ArtDmx packet encoding and a configured unicast UDP adapter with explicit 15-bit Port-Address mapping.
- Added an ANSI E1.31-2018 sACN sender adapter with explicit universe mapping, priority and preview mode.
- Added canonical fixture profile/mode/channel types with 8/16-bit channel slots and validation.
- Added project schema v1, schema 0-to-1 migration, patch overlap validation, JSON development codec and atomic-save prototype.
- Added isolated GDTF package inspection using the `gdtf` crate. Full canonical profile conversion is not yet implemented.
- Added USB compatibility and performance/failure test plans. No USB hardware support is implemented.
- All new code awaits CI verification; network and physical hardware interoperability are not yet established.

## 2026-12-18 — Windows Tauri resource correction
- Cross-platform CI confirmed the Windows Tauri build also requires an ICO resource; the PNG-only icon was insufficient.
- Added a multi-resolution Windows ICO and declared both PNG and ICO bundle resources.
- The latest full workspace CI run is being used to validate the scheduler, protocol and project crates; final results are pending.

## 2026-12-18 — Multi-universe benchmark harness
- Added a repeatable virtual-output scheduler throughput example for 8, 16, 32 and 64 universes.
- The harness reports ticks, universe-frame submissions, calculated software throughput and scheduler errors.
- It does not measure real network delivery or physical DMX timing; those remain hardware/network integration tests.

## 2026-12-18 — Canonical fixture model refinement
- Refined physical DMX channels to hold one or two byte offsets and multiple mutually exclusive logical channels, matching the distinction in GDTF between physical DMX channels and logical attributes.
- Updated project validation test fixtures for the refined canonical model.
- GDTF conversion remains incomplete; the model refinement does not imply full GDTF feature coverage.

## 2026-12-18 — Protocol references and fixture model decision
- Added direct Art-Net 4, sACN crate and GDTF parser references to the architecture record.
- Recorded the distinction between physical DMX channels and multiple logical fixture attributes as D-014.

## 2026-12-18 — Failure isolation and persistence replacement tests
- Added scheduler fault-injection coverage proving a failing universe is reported while another universe continues to be sent.
- Added a project persistence test that creates a file and atomically replaces an existing project file. Cross-platform CI will validate OS-specific behavior.

## 2026-12-18 — Virtual output connected to desktop
- Added Tauri commands to start/stop the virtual output scheduler, submit a complete 512-slot frame and retrieve scheduler diagnostics.
- Connected the Overview workspace to those commands with explicit Start, Send Test Frame and Stop actions.
- Added display-only telemetry polling; the UI does not schedule DMX frames.
- The UI labels this as virtual/test output and explicitly states that no physical DMX signal or network packets are sent.
- Native desktop runtime verification is pending CI and local application testing.

## 2026-12-18 — First-pass GDTF profile conversion
- Extended the GDTF importer from package inspection to canonical profile conversion for single-break 8/16-bit channel layouts.
- Preserved multiple logical channels per physical channel, defaults and function ranges.
- Added explicit warnings/skips for unsupported breaks, widths, geometry/resource metadata, channel sets, relations, macros and snap/fade metadata.
- Full GDTF coverage and fixture-corpus validation remain open.

## 2026-12-18 — GDTF importer warning completeness
- Added explicit warnings for mode geometry selection and DMX channel initial-function selection, which the current canonical model does not preserve.

## 2026-12-18 — First release scope proposal
- Added a clearly labeled first-release scope proposal covering Setup, Control, network/USB output, reliability and deferred advanced workflows.
- No new product scope was treated as owner-approved; the proposal is tracked as an open question.

## 2026-12-18 — Network output connected to desktop controls
- Added Tauri start commands for Art-Net unicast and sACN/E1.31, plus shared frame submission and output status/stop commands.
- Added explicit application-to-protocol universe mapping at the native boundary.
- Added Overview configuration for Art-Net target/mapping and sACN source/priority/mapping.
- Added a mandatory operator acknowledgement before starting a network backend; test-frame transmission remains a separate explicit action.
- Art-Net discovery/subscription checks, sACN interface selection and real node/receiver interoperability are still pending. Do not treat successful startup as proof of fixture output.

## 2026-12-18 — Art-Net target validation
- Restricted the current Art-Net UDP adapter to IPv4 targets because its socket binds to an IPv4 local endpoint.
- Added validation for IPv6 target rejection; Art-Net target remains unicast UDP/6454.

## 2026-12-18 — CI dependency correction
- The first GDTF conversion build exposed a missing local dependency declaration from `fixture-import` to the canonical domain crate; added it explicitly.
- Removed an unused legacy-schema struct field after schema-version dispatch had already validated the version.
- Re-running the full cross-platform workspace checks; additional compiler feedback is still pending.

## 2026-12-18 — Native network arming and per-universe telemetry
- Added a second native-side confirmation check to Art-Net and sACN start commands; a frontend call without explicit confirmation is rejected.
- Exposed per-universe sent-frame counts and error details through the Tauri status response.
- Added per-universe health rows to the Overview workspace.
- The UI still requires operator verification of destination, mapping and network before a test frame is sent.

## 2026-12-18 — Re-arm network output after stop
- The Overview workspace now clears the network-output acknowledgement when an output backend is stopped, requiring a fresh confirmation before the next network start.

## 2026-12-18 — Cross-platform foundation CI verified
- GitHub Actions run [50258420826](https://github.com/lucamoldovan/open-dmx/actions/runs/50258420826) completed successfully.
- Frontend build, full Rust workspace tests and full Rust workspace checks passed on Ubuntu, Windows and macOS.
- This run covered the 512-slot domain, fixture model, project schema/migration/atomic replacement tests, scheduler coalescing/failure isolation, virtual output and the virtual-output Tauri bridge.
- Later commits add the GDTF first-pass converter, network Tauri commands, native network confirmation and per-universe UI telemetry; those later changes require their own green CI run.

## 2026-12-18 — Art-Net IPv4 validation CI fix
- Cross-platform CI caught that the IPv6 rejection test had been added before the corresponding validation branch was committed.
- Added the missing IPv4-only validation to ArtNetConfig; the Windows failure is fixed in source and the cross-platform suite is being rerun.

## 2026-12-18 — Reproducible dependency lockfile workflow
- Added a CI lockfile-preparation job that generates npm/Cargo lockfiles when absent or stale, uploads them for the same workflow run and commits updated lockfiles to feature branches.
- Frontend and Rust CI jobs now consume the generated lockfiles and use `npm ci` / `cargo --locked`.
- This removes the need for a local package-registry connection to produce the initial lockfiles.

## 2026-12-18 — Lockfiles committed
- The lockfile-preparation job generated and committed `package-lock.json` and `Cargo.lock` to the feature branch (commit `b869e4f4faeaa6b06bb2077c2767671612924372`).
- The latest CI run's lockfile job succeeded and the frontend passed `npm ci` plus `npm run build`; cross-platform Rust jobs are still running.


## 2026-12-18 — Expanded cross-platform CI verified
- GitHub Actions run [50260506383](https://github.com/lucamoldovan/open-dmx/actions/runs/50260506383) completed successfully.
- Lockfile generation, frontend `npm ci` / build, Rust workspace tests and Rust workspace checks passed on Ubuntu, Windows and macOS.
- The run verifies the GDTF first-pass converter, Art-Net/sACN native commands, network-output confirmation and per-universe telemetry in addition to the earlier foundation.
- Native Tauri application launch, installers and physical/network interoperability are still not proven by this CI workflow.

## 2026-12-18 — Art-Net discovery packet codec
- Added a pure ArtPoll request encoder and ArtPollReply parser in `crates/output-artnet/src/discovery.rs`.
- Parser validates the Art-Net identifier, opcode, minimum 207-byte reply prefix and Art-Net UDP port; it extracts node names/status, MAC, optional BindIndex and output Port-Addresses.
- Added unit tests for the request packet, node parsing, output-port filtering, unspecified-IP fallback and malformed replies.
- This is not live discovery: network-interface selection, directed-broadcast calculation, UDP polling, response collection, node lifecycle and subscription-aware routing remain open. The new tests are awaiting cross-platform CI.


## 2026-12-18 — Backend discovery and fixture-rendering foundation
- Added a bounded Art-Net discovery service. It binds to an explicitly supplied interface IPv4 on UDP/6454, broadcasts ArtPoll to a caller-supplied broadcast IPv4, collects replies for a bounded timeout, ignores malformed/unrelated packets and de-duplicates nodes by MAC address plus BindIndex.
- Exposed the discovery operation through a Tauri command. The caller must explicitly supply the interface and broadcast addresses; automatic OS interface enumeration and frontend selection are not included yet. Discovery never changes the configured ArtDmx unicast destination.
- Added the `open-dmx-engine` crate to compile canonical fixture profiles, patches and explicit logical-channel controls into complete 512-slot frames. It validates profiles, references, universe IDs, patch addresses, overlap and 8/16-bit value ranges; 16-bit values are emitted coarse/MSB first.
- Added an atomic multi-universe scheduler submission API. Capacity is preflighted for the complete batch before any pending frame is changed, preventing partial queue insertion on capacity rejection.
- Added a Tauri command to render fixture controls and submit all resulting universe frames through the batch API.
- Added unit tests for discovery configuration bounds, fixture rendering, address/value validation and atomic scheduler batch behavior. These latest changes have not yet passed CI; do not treat them as verified until the new cross-platform run completes.


## 2026-12-18 — Native project and GDTF backend boundary
- Added Tauri commands to validate project documents, load projects through the versioned decoder and save projects through the existing atomic-write path.
- Added a native GDTF import command accepting archive bytes and returning canonical fixture profiles plus warnings. Import result structures now derive serialization for the Tauri boundary.
- Kept file-dialog/UI integration out of this backend slice; the JSON project codec remains a development format, not a finalized public container.
- Cross-platform CI run [50266413599](https://github.com/lucamoldovan/open-dmx/actions/runs/50266413599) was triggered for the native integration changes; results are pending.


## 2026-12-18 — sACN interface binding and output validation
- Added optional explicit local IPv4 interface binding to the sACN sender using the supported `SacnSource::with_ip` API; the default remains OS-selected IPv4 multicast.
- Added validation for nonempty universe maps, 63-byte UTF-8 source-name limit and concrete unicast interface addresses.
- Art-Net output now rejects empty universe mappings.
- Exposed the optional sACN interface IPv4 through the Tauri start command. Existing callers can omit it to retain the default interface selection.
- Latest changes are awaiting cross-platform CI run [50266959237](https://github.com/lucamoldovan/open-dmx/actions/runs/50266959237). No real sACN receiver interoperability is claimed.


## 2026-12-18 — Backend project, import and fixture-preview services
- Added native Tauri commands to validate, load and atomically save project documents using the versioned project crate.
- Added native GDTF archive import from bytes, returning canonical fixture profiles and importer warnings.
- Added a side-effect-free fixture render preview command that returns complete 512-slot universe frames without an active output backend; the existing render-and-submit path continues to use atomic multi-universe queue insertion.
- Hardened persisted project validation against universe 0 and schema-version integer overflow, with regression tests.
- Added a stable sACN CID stored in the application config directory with an atomic first-write and reused through `SacnSource::with_cid_v4` / `with_cid_ip`; tests cover reuse and invalid stored identity handling.
- sACN interface selection remains explicit; per-universe unicast routing is still open.
- Cross-platform CI run [50267549744](https://github.com/lucamoldovan/open-dmx/actions/runs/50267549744) is pending; none of these latest changes are marked Tested until it passes.


## 2026-12-18 — Network inventory and stable sACN identity
- Added a native local-network inventory API exposing interface name, OS index, IPv4 addresses and loopback status, using a protocol-neutral shared network-interface crate.
- Added a Tauri command for the future interface selector. The UI is intentionally unchanged.
- Added stable sACN CID persistence in the desktop app config directory. The identity is created once, written through a synced temporary file with no-clobber semantics, validated on later starts and passed into the sACN source constructor. Invalid stored IDs produce an explicit error instead of silently creating a new identity.
- sACN output now uses the same persisted CID whether it binds to the OS-selected interface or a specifically selected local IPv4 address.
- Latest native changes are awaiting cross-platform CI; no live network interoperability is claimed.


## 2026-12-18 — First buffered USB output driver prototype
- Added `crates/output-enttec-pro`, a model-specific single-universe driver for the ENTTEC DMX USB Pro 70304 buffered serial-widget protocol.
- Added full-frame packet encoding tests for 0x7E / Label 0x06 / 513-byte payload / Null START Code / 512 slots / 0xE7.
- Added changed-frame suppression so identical scheduler refreshes do not produce redundant serial messages; the device's buffered output continues to refresh between updates.
- Added serial-port enumeration and a native start command that requires explicit physical-output confirmation.
- Configured `serialport` without default features to avoid a Linux libudev runtime dependency; hardware enumeration details may be reduced on Linux.
- The driver does not claim compatibility with Open DMX USB, Pro Mk2 dual-port mode or generic FTDI adapters. It does not send an automatic blackout on stop.
- Cross-platform CI run [50269629049](https://github.com/lucamoldovan/open-dmx/actions/runs/50269629049) is pending; physical hardware verification remains outstanding.


## 2026-12-18 — USB Pro buffered-frame hardening and interface metadata
- ENTTEC USB Pro output now suppresses identical frames after a successful serial write. This avoids retransmitting the 518-byte widget message on every 25 ms scheduler refresh while the adapter's internal buffer continues generating DMX.
- The driver retries a changed frame after a write error because the last successful frame is only updated after a complete write.
- The local network inventory now includes each IPv4 address, netmask, OS-reported broadcast address, interface operational state, point-to-point flag and MAC address. The Tauri command exposes this data for later interface selection and Art-Net discovery.
- Added/updated the performance plan for serial disconnects and changed-frame suppression. No physical USB or network hardware has been tested.


## 2026-12-18 — Art-Net interface-aware broadcast resolution
- The native discovery command now resolves the selected active interface's directed-broadcast address from OS interface metadata, instead of requiring the caller to calculate and supply it.
- Optional manual broadcast overrides are accepted only when they match the selected interface's reported broadcast. Down, loopback and no-broadcast interfaces are rejected before polling.
- Added regression tests for automatic resolution, inactive/loopback interfaces, missing broadcast metadata and mismatched overrides.
- This improves configuration safety but does not replace live Art-Net node/network interoperability testing; the latest code's CI run was cancelled before validation.


## 2026-12-18 — Shared network-interface architecture
- Extracted OS network interface enumeration into `crates/network-interfaces`, independent of the Art-Net and sACN protocol adapters.
- The shared crate exposes interface name/index, operational state, loopback and point-to-point flags, MAC address, and each IPv4 address with netmask and OS-reported broadcast metadata.
- Tauri Art-Net discovery uses the same inventory snapshot to resolve and validate the selected interface's directed broadcast; sACN can continue to bind by a selected local IPv4 address.
- The shared crate and the latest network-discovery refactor await cross-platform CI; no network hardware interoperability is claimed.


## 2026-12-18 — Hybrid frontend shell direction accepted
- Owner selected the hybrid console layout: global top bar, persistent left workspace rail and flexible central workspace.
- Added `docs/project/FRONTEND-UX-DESIGN.md` and decision D-015.
- Began applying the visual system to the existing Overview/output vertical slice. Setup, Control, Show Builder and Touch remain disabled until their workflows are implemented.
- This UI change does not alter Rust output timing or backend contracts. Verification is pending the next CI run.


## 2026-12-18 — Restrained lighting-console visual redesign
- Created `feat/daslight-inspired-ui-redesign` from the hybrid-shell branch.
- Reworked Overview into a compact output console with a contextual live monitor, table-based universe diagnostics and reduced card treatment.
- Removed purple styling and remote font dependency; moved to neutral graphite surfaces and restrained steel-blue selection.
- Kept all current output actions wired to the existing native commands; no fixture/programmer/scene features are represented as implemented.
- Added `docs/project/FRONTEND-VISUAL-REDESIGN.md` documenting reference analysis, visual rules and scope limits.
- CI verification pending.


## 2026-12-18 — Open DMX Overview console polish
- Continued work in the Open DMX repository on `feat/daslight-inspired-ui-redesign`; no KAVORA files or branches are part of this work.
- Refined operational hover/focus/active states, numeric telemetry alignment, warning/fault cues and the narrow-window layout.
- Kept the existing native output commands and honest capability boundaries unchanged. Setup, Control, Show Builder and Touch remain unavailable until their workflows are implemented.
- Frontend build and cross-platform desktop validation are pending CI for this commit.


## 2026-12-18 — Cross-platform interface and output fault audit
- Replaced unsupported `if-addrs` metadata calls with the `netdev` interface provider, preserving link state, interface index, point-to-point detection and MAC metadata needed by Art-Net discovery.
- Hardened Art-Net unicast destination validation and application-universe mapping; transport send failures now transition the driver to Faulted.
- Hardened sACN application-universe validation and fault reporting; successful transport sends restore the driver to Running.
- ENTTEC USB Pro serial write failures now fault and release the serial handle instead of appearing healthy; stopped/faulted drivers no longer report unchanged frames as successful writes.
- Scheduler status now follows driver recovery, and the native bridge distinguishes a connected core from an active output session.
- The Overview test-frame action now targets the first configured application universe rather than always assuming universe 1.
- Cross-platform CI is required before this audit increment can be marked tested. No physical fixture or network interoperability is claimed.


## 2026-12-19 — Frontend functional completion workstream
- Created `feat/frontend-functional-completion` from the latest audited frontend redesign head.
- Audited the current Overview-only React application, accepted UX direction, feature tracker, Rust Tauri command surface, canonical fixture model and versioned project document schema.
- Added a sequenced frontend completion plan with explicit acceptance criteria and an implementation/audit gate for every vertical slice.
- Confirmed FE-01 as the first implementation slice: project lifecycle, fixture profile library, GDTF import, fixture patching, network interface/discovery UI and USB port selection.
- This commit is documentation and workstream setup only; no frontend feature is claimed as implemented by it.


## 2026-12-19 — Functional frontend implementation pass
- Added active Setup and Control workspaces, replacing disabled navigation entries for those implemented slices.
- Wired project lifecycle, validation, GDTF import, fixture patching, hardware inventory and Art-Net discovery to existing native Tauri commands.
- Wired profile-driven fixture controls to offline rendering and explicit live submission.
- Added ENTTEC DMX USB Pro output selection and a clear protocol distinction from unsupported ENTTEC Open DMX USB.
- Added UI states for unsaved project changes, importer warnings, output confirmation, preview-only rendering and backend errors.
- Validation remains pending; no build/test pass is claimed until CI or local execution confirms it.

- Added a paged 512-slot manual DMX surface with staged values, bank navigation, numeric/slider controls and an explicit full-frame submission acknowledgement. This is direct universe output and intentionally has no HTP/LTP merge semantics.

- Added persisted fixture groups with native project validation, membership editing and Control workspace filtering.
- Added logical-attribute selection for fixture channels with multiple GDTF logical channels.

- Added persistent, validated scene snapshots with capture/recall/delete workflows. Recalling a scene restores programmer values only; no timed playback engine is implied.

- Added Show Builder cue sequence editor with persistent order, scene references, duration and fade metadata. Timed playback is explicitly not connected.
- Added local Touch page builder and touch-friendly scene trigger surface with explicit live-output arming. Remote Touch control remains unavailable.
- Corrected fixture programmer/Touch command payload serialization to match the native engine's camelCase FixtureControl contract.
