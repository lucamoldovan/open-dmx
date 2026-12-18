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
- [ ] Implement interface-aware directed-broadcast ArtPoll polling, response collection and node lifecycle. The packet codec exists; live discovery is not yet implemented.
- [ ] Implement Art-Net subscription-aware routing and diagnostics.
- [ ] Select and validate Art-Net directed-broadcast address calculation and socket binding per network interface.
- [ ] Validate sACN multicast, unicast, interface binding, CID persistence and keep-alive behavior.
- [ ] What universe-count/frame-rate combination can be guaranteed after benchmarks?
- [ ] Which output error conditions should fault the entire endpoint versus only one universe?
- [ ] What operator confirmation and recovery workflow should be used after endpoint loss?

## USB hardware
- [x] USB device families are separated into buffered serial, host-timed and device-specific USB/libusb.
- [ ] Which exact USB interfaces, revisions and firmware can be tested first?
- [ ] Complete Windows/macOS/Linux model compatibility matrix.
- [ ] Define and test hot-unplug, reconnect, sleep/resume and safe-stop behavior per device.

## Fixture model and GDTF
- [x] Canonical internal fixture model with 8/16-bit channel slot support.
- [x] First-pass GDTF mapping for single-break 8/16-bit channels, multiple logical channels, defaults and function ranges.
- [ ] Complete GDTF mapping for channel sets, multiple DMX breaks, geometry, multi-beam fixtures, wheels, physical descriptions, relations and macros.
- [ ] Audit `gdtf` 0.3 parser license, security, supported versions and fixture corpus coverage.
- [ ] Which GDTF version/features are mandatory for the first usable import?

## Project persistence
- [x] Versioned schema and project validation prototype.
- [x] Schema 0-to-1 migration test.
- [x] Atomic-save prototype.
- [ ] Decide final public project file container, extension and asset packaging.
- [ ] Validate replacement and crash recovery on Windows, macOS and Linux.
- [ ] Define backup/recovery UX and forward/backward compatibility policy.

## Workflow and engine
- [ ] Define scene contribution, priority, HTP/LTP and fade interruption semantics from the functional reference.
- [ ] Define first-release scene types and programmer controls.
- [ ] Decide whether a 3D visualizer is required long-term or optional.

## Resolution policy
When a question is answered, add an accepted decision to [Decision Log](DECISION-LOG.md), update affected product/roadmap/architecture documents and record it in [Change Log](CHANGE-LOG.md).
