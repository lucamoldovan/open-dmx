# Open DMX — Open Questions

**Last updated:** 2026-12-18

Questions remain open until discussed, validated or tested. Do not silently assume an answer.

## Product and platform

- [ ] Which operating systems must the first release support?
- [ ] Is the primary app a native desktop app, a web app wrapped as desktop, or something else?
- [ ] Is a close visual recreation of Daslight important, or is workflow/functional fidelity the priority?
- [ ] Which Daslight features are mandatory for the first usable release?
- [ ] Which features can be deferred to later releases?
- [ ] Is the application intended for one operator/computer, or should multi-computer show control be supported?

## DMX hardware and protocols

- [ ] What exact USB-DMX adapter models must be supported first?
- [ ] Do we have the devices physically available for testing?
- [ ] Should Art-Net and sACN be supported in the first release?
- [ ] Is DMX input required, and through which hardware?
- [ ] Are MIDI, OSC and audio input required in the first release?
- [ ] What should output do on device disconnect or application crash?

## Workflow and user experience

- [ ] Which Setup workflow is most important: patch grid, list, fixture stage, or all?
- [ ] Should the initial Control workspace prioritize scene banks, programmer controls or both?
- [ ] Which scene types are required for the first usable show?
- [ ] How close should scene trigger/edit interactions follow Daslight?
- [ ] Should Touch be a separate web client or an embedded/responsive part of the application?
- [ ] Is a 3D visualizer a required long-term goal or optional?

## Engineering and release

- [ ] What project file format should Open DMX use?
- [ ] Which fixture profile sources/formats should be supported?
- [ ] What is the preferred installer/update experience?
- [ ] What level of automated test and hardware-in-the-loop coverage is expected?
- [ ] What performance/latency targets should be measured and published?

## Resolution policy

When a question is answered:
1. Add an accepted decision to [Decision Log](DECISION-LOG.md).
2. Update the product charter, roadmap or architecture notes if affected.
3. Update the feature tracker where scope/status changes.
4. Record the change in [Change Log](CHANGE-LOG.md).


## Resolved product requirements

- [x] Windows, macOS and Linux are all target platforms.

## Stack proposal awaiting approval

- [ ] Approve or reject React + TypeScript for the interface, Tauri 2 for the desktop shell and Rust for the native core.
- [ ] Decide whether the Touch client should be served by the desktop app or run as a separately deployed web client.
- [ ] Validate Tauri webview rendering consistency on Windows, macOS and Linux with a small UI prototype.
- [ ] Validate Rust access to the first target DMX interface(s) on each intended OS.
