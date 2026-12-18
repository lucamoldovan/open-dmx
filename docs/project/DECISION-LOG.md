# Open DMX — Decision Log

This log records agreed decisions and why they were made. It is not a transcript of private internal reasoning.

## Decision record format

For each decision record:
- ID and date.
- Status: Proposed, Accepted, Superseded or Rejected.
- Context/problem.
- Decision.
- Alternatives considered.
- Rationale and trade-offs.
- Consequences and follow-up work.

---

## D-000 — Use this folder as the persistent project record

- **Date:** 2026-12-18
- **Status:** Accepted
- **Decision:** Maintain the project documentation under `docs/project/` and update it as requirements, decisions, feature status and implementation change.
- **Rationale:** A structured repository record is reviewable, versioned and available alongside the code.
- **Consequences:** Meaningful changes must update relevant documents and the change log. Never store secrets in documentation.

## D-001 — Use the Daslight 5 manual as the functional reference

- **Date:** 2026-12-18
- **Status:** Accepted
- **Decision:** Use the reviewed Daslight 5 User Manual and repository functional specification as the primary feature reference.
- **Rationale:** It gives the project a concrete feature baseline and terminology.
- **Consequences:** Undocumented behavior remains an open question. Do not claim proprietary code, exact internal algorithms or file-format compatibility.

## D-002 — Keep unvalidated technical details open until discovery

- **Date:** 2026-12-18
- **Status:** Accepted
- **Decision:** Implementation-specific details, drivers, protocols, process boundaries and hardware compatibility remain subject to discovery and proof-of-concept validation.
- **Rationale:** A technology direction does not prove that every integration or device is feasible on every OS.

## D-003 — Cross-platform support is a product requirement

- **Date:** 2026-12-18
- **Status:** Accepted
- **Decision:** Windows, macOS and Linux are target platforms.
- **Consequences:** Core logic should be OS-independent where possible; packaging, device access and hardware compatibility require per-OS validation. This does not imply every DMX adapter works on every OS.

## D-004 — Use React + TypeScript, Tauri 2 and Rust

- **Date:** 2026-12-18
- **Status:** Accepted — approved by project owner
- **Decision:** React + TypeScript for the UI, Tauri 2 for the desktop shell, Rust for the native lighting engine and integrations. A secure browser-based Touch client is planned; deployment details remain open.
- **Trade-offs:** Rust has a learning curve; Tauri webviews and hardware drivers require cross-platform testing.
- **Consequences:** Keep DMX scheduling/output in Rust, never JavaScript timers.

## D-005 — Broad DMX interface and network output support

- **Date:** 2026-12-18
- **Status:** Accepted — product requirement
- **Context:** The owner wants Open DMX to support the common/basic DMX interface landscape rather than a single adapter, and explicitly wants Art-Net.
- **Decision:** Design a modular output-driver system with these product targets:
  - ENTTEC DMX USB Pro and Pro Mk2 family.
  - ENTTEC Open DMX USB timing-driven interface.
  - DMXKing interfaces using documented/compatible protocols, with model-specific capability handling.
  - Common FTDI serial devices where their protocol matches a supported driver.
  - Additional USB/libusb devices through dedicated, identified device drivers rather than assuming a universal USB-DMX protocol.
  - Art-Net 4 network output.
  - sACN / ANSI E1.31 network output.
- **Rationale:** USB-DMX products differ in transport, firmware, buffering and timing. A driver abstraction permits broad coverage without compromising the output engine. Art-Net and sACN provide network output to compatible nodes.
- **Alternatives considered:** Support only one vendor; depend entirely on one external daemon; treat all USB adapters as generic serial devices.
- **Trade-offs:** Broad compatibility requires device identification, per-OS access/permissions, physical hardware tests and a published compatibility matrix. Some inexpensive adapters may remain unsupported or require community/device-specific drivers.
- **Consequences:** Implement virtual output first, then Art-Net and sACN network drivers, then a reliable buffered serial driver family, then host-timed Open DMX and selected libusb devices. No model is marked supported until tested on each claimed OS.
- **Scope clarification:** This decision means broad common-device support, not a guarantee to support every anonymous/clone USB adapter on the market. DMX input and RDM capabilities must be tracked separately from DMX output.


## D-006 — First-release product and workflow direction

- **Date:** 2026-12-18
- **Status:** Accepted — approved by project owner
- **Context:** The Daslight 5 reference describes a broad product. The first release needs a clear target so implementation can be prioritized without losing the longer-term direction.
- **Decision:** Prioritize functional/workflow fidelity over pixel-identical visual recreation. Build the first release for one operator on one computer. Defer multi-computer show control. Prioritize DMX output; defer DMX input and RDM.
- **Alternatives considered:** Exact visual recreation as the primary goal; multi-computer architecture and operation in the first release; bidirectional DMX/RDM scope from day one.
- **Rationale:** Observable workflows and reliable output deliver user value sooner. Single-computer scope reduces coordination and security complexity while preserving a future path to remote operation. Input and RDM require separate hardware capabilities and validation.
- **Consequences:** First-release acceptance criteria and roadmap must focus on single-computer operation and output. Do not expose unimplemented input/RDM controls as working features.

## D-007 — Internal fixture model with GDTF import

- **Date:** 2026-12-18
- **Status:** Accepted — approved by project owner
- **Decision:** Open DMX will own an internal canonical fixture-profile model. GDTF is an import format that maps into this model; runtime engine behavior must not depend directly on raw GDTF structures.
- **Rationale:** A stable internal model allows validation, normalization, engine-friendly channel mapping and future importers without coupling runtime behavior to one external file format.
- **Trade-offs:** Requires a deliberate importer, schema/version strategy, coverage reporting and tests against real fixture files. Not every GDTF feature should be silently discarded.
- **Consequences:** Define the internal profile schema before implementing fixture patching. The importer must report unsupported or partially mapped data and preserve source provenance where useful. Exact GDTF version and supported feature subset remain open.

## D-008 — Scalable multi-universe output from the first architecture

- **Date:** 2026-12-18
- **Status:** Accepted — approved by project owner
- **Decision:** The initial architecture must support more than four DMX universes. Do not hard-code a four-universe product limit or design assumptions around a single/four-universe output path.
- **Rationale:** Universe count affects patching, scheduling, network output, monitoring, project format and performance. Scalability needs to be structural from the start.
- **Trade-offs:** Requires measured performance targets, explicit resource limits, per-universe diagnostics and careful network/USB capability modelling. A USB interface may expose fewer universes than the application/network engine.
- **Consequences:** Separate application universe capacity from each physical device's port/universe capacity. Benchmark and document a guaranteed initial universe count and frame rate before public release; the exact numeric target remains open.
