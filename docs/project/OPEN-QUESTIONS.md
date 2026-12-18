# Open DMX — Open Questions

**Last updated:** 2026-12-18

Questions remain open until discussed, validated or tested. Do not silently assume an answer.

## Product and platform
- [x] Windows, macOS and Linux are target platforms.
- [x] Primary product is a desktop app with web UI and native backend.
- [x] Functional/workflow fidelity takes priority over pixel-identical recreation.
- [x] First release is single-computer / single-operator.
- [ ] Which Daslight features are mandatory for the first usable release?
- [ ] Which features can be deferred to later releases?

## Approved technology
- [x] React + TypeScript, Tauri 2 and Rust.
- [ ] Validate Tauri webview rendering on Windows, macOS and Linux.
- [ ] Validate native bridge and packaging on all target operating systems.
- [ ] Decide whether Touch is served by desktop app or separately deployed.

## DMX hardware and protocols
- [x] Broad common/basic USB-DMX interface support is a product requirement.
- [x] Art-Net 4 and sACN/E1.31 output are product targets.
- [x] DMX input and RDM deferred from first release.
- [ ] Which exact USB-DMX adapters can be tested first?
- [ ] What should output do on device disconnect, application crash and shutdown?
- [ ] What universe-count/frame-rate target above four should be guaranteed?

## Workflow and user experience
- [ ] Which Setup workflow is most important: patch grid, list, fixture stage, or all?
- [ ] Should initial Control prioritize scene banks, programmer controls or both?
- [ ] Which scene types are required for first usable show?
- [ ] Which Daslight interactions are essential for the first vertical slice?
- [ ] Is a 3D visualizer required long-term or optional?

## Engineering and release
- [x] Internal canonical fixture model with GDTF import.
- [ ] Which GDTF version/features and parser should be supported first?
- [ ] What project file format should Open DMX use?
- [ ] Which installer/update experience is preferred?
- [ ] What test/hardware-in-the-loop coverage is expected?
- [ ] What license should the public repository use?
- [ ] Which OS and hardware combinations are available for initial testing?
- [ ] What dependency and supply-chain policy should be used?

## Resolution policy
When a question is answered, add an accepted decision to [Decision Log](DECISION-LOG.md), update affected product/roadmap/architecture documents and record it in [Change Log](CHANGE-LOG.md).
