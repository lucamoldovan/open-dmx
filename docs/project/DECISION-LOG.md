# Open DMX — Decision Log

This log records agreed decisions and why they were made. It is not a transcript of private internal reasoning.

## Decision record format
For each decision record: ID and date; status; context/problem; decision; alternatives considered; rationale/trade-offs; consequences/follow-up work.

## D-000 — Use this folder as the persistent project record
- **Date:** 2026-12-18
- **Status:** Accepted
- **Decision:** Maintain the project documentation under `docs/project/` and update it as requirements, decisions, feature status and implementation change.
- **Rationale:** A structured repository record is reviewable, versioned and available alongside code.
- **Consequences:** Meaningful changes must update relevant documents and the change log. Never store secrets here.

## D-001 — Use the Daslight 5 manual as the functional reference
- **Date:** 2026-12-18
- **Status:** Accepted
- **Decision:** Use the reviewed Daslight 5 User Manual and repository functional specification as the primary feature reference.
- **Rationale:** It provides a concrete feature baseline and terminology. Undocumented behavior remains open; do not claim proprietary algorithms or file compatibility.

## D-002 — Keep unvalidated technical details open until discovery
- **Date:** 2026-12-18
- **Status:** Accepted
- **Decision:** Implementation-specific details, drivers, protocols, process boundaries and hardware compatibility remain subject to discovery and proof-of-concept validation.

## D-003 — Cross-platform support is a product requirement
- **Date:** 2026-12-18
- **Status:** Accepted
- **Decision:** Windows, macOS and Linux are target platforms.
- **Consequences:** Core logic should be OS-independent where possible; packaging, device access and hardware compatibility require per-OS validation. This does not imply every adapter works on every OS.

## D-004 — Use React + TypeScript, Tauri 2 and Rust
- **Date:** 2026-12-18
- **Status:** Accepted — approved by project owner
- **Decision:** React + TypeScript for UI, Tauri 2 for desktop shell, Rust for native engine and integrations. A secure browser Touch client is planned; deployment details remain open.
- **Consequences:** DMX scheduling/output belongs in Rust, never JavaScript timers.

## D-005 — Broad DMX interface and network output support
- **Date:** 2026-12-18
- **Status:** Accepted — product requirement
- **Decision:** Target ENTTEC DMX USB Pro/Pro Mk2, ENTTEC Open DMX USB, model-verified DMXKing/FTDI-compatible devices, selected USB/libusb drivers, Art-Net 4 and sACN/E1.31.
- **Rationale:** USB devices differ in transport, firmware, buffering and timing; one generic driver is unsafe.
- **Trade-offs:** Broad compatibility requires exact model/OS tests and may exclude anonymous clones.
- **Consequences:** Virtual output first, then network, buffered USB, host-timed USB and selected device-specific drivers. Input/RDM capabilities are separate.

## D-006 — First-release product and workflow direction
- **Date:** 2026-12-18
- **Status:** Accepted — approved by project owner
- **Decision:** Functional/workflow fidelity over pixel-identical visuals; one operator on one computer; defer multi-computer control; output first; defer DMX input and RDM.
- **Consequences:** First-release acceptance criteria focus on single-computer operation and output.

## D-007 — Internal fixture model with GDTF import
- **Date:** 2026-12-18
- **Status:** Accepted — approved by project owner
- **Decision:** Own an internal canonical fixture-profile model; import GDTF into it rather than coupling runtime to raw GDTF structures.
- **Consequences:** Audit parser licenses, versions and coverage; test multiple modes, 16-bit attributes and multi-beam fixtures.

## D-008 — Scalable multi-universe output from the first architecture
- **Date:** 2026-12-18
- **Status:** Accepted — approved by project owner
- **Decision:** Domain, project model, scheduler, UI and protocol mapping must support more than four universes without a hard-coded four-universe ceiling.
- **Consequences:** Use dynamic collections, per-universe diagnostics and benchmarks before publishing a numeric maximum.

## D-009 — Initial desktop foundation tooling
- **Date:** 2026-12-18
- **Status:** Accepted as an implementation baseline; subject to CI validation
- **Decision:** Use Vite, npm, a root Cargo workspace and a hardware-independent `open-dmx-domain` crate. Keep Tauri commands diagnostic-only until application/domain contracts exist.
- **Alternatives:** More elaborate monorepo tooling, separate repositories, or embedding domain behavior in Tauri handlers.
- **Rationale:** Smallest maintainable start that keeps core testable outside desktop shell.
- **Trade-offs:** Lockfile and cross-platform Tauri validation remain required.
- **Consequences:** First vertical slice is desktop shell and domain invariants; no output support is implied.
