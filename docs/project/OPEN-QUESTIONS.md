# Open DMX — Open Questions

**Last updated:** 2026-12-18

Questions remain open until discussed, validated or tested. Do not silently assume an answer.

## Product and first usable release
- [ ] Review [First Release Scope Proposal](FIRST-RELEASE-SCOPE-PROPOSAL.md); it is not an approved scope decision.
- [x] Functional/workflow fidelity over pixel-identical visuals.
- [x] Single-computer / single-operator first release.
- [ ] Which Daslight workflows are mandatory for the first usable release?
- [ ] Which Setup/Control interactions must be in the first operator-ready slice?
- [ ] Which advanced features can be deferred?

## Platform and packaging
- [x] Windows, macOS and Linux are target platforms.
- [x] React + TypeScript, Tauri 2 and Rust.
- [ ] Validate Tauri webview rendering, native bridge and installers on all target OSes.
- [ ] Decide repository license and release-signing policy.
- [x] Commit reproducible npm and Cargo lockfiles; CI consumes them with `npm ci` and `cargo --locked`.

## Output and performance
- [x] Output-first; DMX input and RDM deferred.
- [x] Art-Net 4 and sACN/E1.31 are product targets.
- [x] Explicit protocol universe mapping; Art-Net ArtDmx configured unicast.
- [x] Implement bounded ArtPoll polling and response collection on an explicitly selected interface/broadcast address; Tauri command added, CI pending.
- [x] Add native local IPv4 interface inventory; frontend selection remains pending.
- [x] Include OS-reported IPv4 netmask and broadcast metadata in the native interface inventory.
- [ ] Wire interface selection into the UI and validate live node lifecycle on real Art-Net hardware.
- [ ] Implement Art-Net subscription-aware routing and diagnostics.
- [ ] Validate directed-broadcast address selection and UDP/6454 socket binding across Windows, macOS and Linux; the API currently requires caller-supplied IPv4 addresses.
- [x] Add optional explicit IPv4 interface binding for sACN multicast output; cross-platform CI and real network tests pending.
- [ ] Validate per-universe sACN unicast destinations and keep-alive behavior.
- [x] Persist and reuse the sACN source CID across application restarts.
- [ ] What universe-count/frame-rate combination can be guaranteed after benchmarks?
- [ ] Which output error conditions should fault the entire endpoint versus only one universe?
- [ ] What operator confirmation and recovery workflow should be used after endpoint loss?

## USB hardware
- [x] USB device families are separated into buffered serial, host-timed and device-specific USB/libusb.
- [x] Implement the first buffered serial protocol prototype against the ENTTEC DMX USB Pro 70304 API.
- [ ] Which exact USB interfaces, revisions and firmware can be physically tested first?
- [ ] Complete Windows/macOS/Linux model compatibility matrix.
- [ ] Define and test hot-unplug, reconnect, sleep/resume and safe-stop behavior per device. The ENTTEC Pro prototype currently releases the port without forcing blackout; confirm the intended operator policy before changing it.

## Fixture model and GDTF
- [x] Canonical internal fixture model with 8/16-bit channel slot support.
- [x] First-pass GDTF mapping for single-break 8/16-bit channels, multiple logical channels, defaults and function ranges.
- [ ] Complete GDTF mapping for channel sets, multiple DMX breaks, geometry, multi-beam fixtures, wheels, physical descriptions, relations and macros.
- [x] Expose GDTF archive conversion through a native command returning profiles and warnings.
- [ ] Audit `gdtf` 0.3 parser license, security, supported versions and fixture corpus coverage.
- [ ] Which GDTF version/features are mandatory for the first usable import?

## Project persistence
- [x] Versioned schema and project validation prototype.
- [x] Schema 0-to-1 migration test.
- [x] Atomic-save prototype.
- [x] Expose project validation/load/atomic-save operations through the native Tauri command boundary.
- [x] Reject universe 0 in persisted patches and guard schema-version integer conversion against overflow.
- [ ] Decide final public project file container, extension and asset packaging.
- [ ] Validate replacement and crash recovery on Windows, macOS and Linux.
- [ ] Define backup/recovery UX and forward/backward compatibility policy.

## Workflow and engine
- [x] Define a backend primitive for profile-driven fixture controls to complete DMX universe frames; this does not yet define scene merging or programmer priority semantics.
- [x] Expose side-effect-free offline fixture-frame preview to the native command boundary.
- [ ] Define scene contribution, priority, HTP/LTP and fade interruption semantics from the functional reference.
- [ ] Define first-release scene types and programmer controls.
- [ ] Decide whether a 3D visualizer is required long-term or optional.

## Resolution policy
When a question is answered, add an accepted decision to [Decision Log](DECISION-LOG.md), update affected product/roadmap/architecture documents and record it in [Change Log](CHANGE-LOG.md).
