# Open DMX — Open Questions

**Last updated:** 2026-12-18

Questions remain open until discussed, validated or tested. Do not silently assume an answer.

## Product and platform

- [x] Windows, macOS and Linux are target platforms.
- [x] The primary product is a desktop application built with web UI technology and a native backend.
- [x] Functional/workflow fidelity takes priority over pixel-identical visual recreation.
- [ ] Which Daslight features are mandatory for the first usable release?
- [ ] Which features can be deferred to later releases?
- [x] First release is single-computer / single-operator; multi-computer show control is deferred.

## Approved technology direction

- [x] React + TypeScript for the interface, Tauri 2 for the desktop shell and Rust for the native core.
- [ ] Validate Tauri webview rendering consistency on Windows, macOS and Linux with a small UI prototype.
- [ ] Validate Rust access to target DMX interfaces on each intended OS.
- [ ] Decide whether the Touch client should be served by the desktop app or run as a separately deployed web client.

## DMX hardware and protocols

- [x] Broad support for common/basic USB-DMX interface families is a product requirement.
- [x] Art-Net 4 output is a product requirement.
- [x] sACN / ANSI E1.31 output is included in the planned network-output scope.
- [ ] Which exact USB-DMX adapter models can we physically test first?
- [ ] Which models should be in the first public compatibility list?
- [ ] Which USB/libusb devices beyond the common serial families are worth implementing?
- [x] First release prioritizes DMX output; input is deferred.
- [x] RDM is deferred from the first release.
- [ ] What should output do on device disconnect or application crash?
- [ ] What exact universe-count and frame-rate target above four universes should be guaranteed and benchmarked?

## Workflow and user experience

- [ ] Which Setup workflow is most important: patch grid, list, fixture stage, or all?
- [ ] Should the initial Control workspace prioritize scene banks, programmer controls or both?
- [ ] Which scene types are required for the first usable show?
- [ ] How close should scene trigger/edit interactions follow Daslight?
- [ ] Is a 3D visualizer a required long-term goal or optional?

## Engineering and release

- [ ] What project file format should Open DMX use?
- [x] Use an internal canonical fixture-profile model and support GDTF import.
- [ ] Which GDTF version/features and external fixture-profile sources should be supported first?
- [ ] What is the preferred installer/update experience?
- [ ] What level of automated test and hardware-in-the-loop coverage is expected?
- [ ] What performance/latency targets should be measured and published?

## Resolution policy

When a question is answered:
1. Add an accepted decision to [Decision Log](DECISION-LOG.md).
2. Update the product charter, roadmap or architecture notes if affected.
3. Update the feature tracker where scope/status changes.
4. Record the change in [Change Log](CHANGE-LOG.md).

## Newly resolved first-release decisions

- [x] Prioritize functional/workflow fidelity over exact visual recreation.
- [x] Single-computer / single-operator first release; defer multi-computer show control.
- [x] DMX output first; defer DMX input and RDM.
- [x] Internal canonical fixture-profile model with GDTF import.
- [x] Support more than four universes from the initial architecture; exact guaranteed count/performance target remains open for benchmarking.
