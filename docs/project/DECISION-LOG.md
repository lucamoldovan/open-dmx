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
- **Context:** The project will span multiple discussions and implementation sessions. Requirements and decisions must not exist only in chat history.
- **Decision:** Maintain the project documentation under `docs/project/` in the Open DMX repository. Update it as requirements, decisions, feature status and implementation change.
- **Alternatives considered:** Rely on chat history; keep only one large roadmap document.
- **Rationale:** A structured repository record is reviewable, versioned and available alongside the code.
- **Consequences:** Meaningful changes must update the relevant project documents and change log. Never store secrets in documentation.

## D-001 — Use the Daslight 5 manual as the functional reference

- **Date:** 2026-12-18
- **Status:** Accepted
- **Context:** The goal is to recreate comparable workflows and user-visible capabilities.
- **Decision:** Use the reviewed Daslight 5 User Manual and the repository's functional specification as the primary feature reference.
- **Rationale:** It gives the project a concrete feature baseline and terminology.
- **Consequences:** Undocumented behavior remains an open question. Do not claim proprietary code, exact internal algorithms or file-format compatibility.

## D-002 — Keep unvalidated technical details open until discovery

- **Date:** 2026-12-18
- **Status:** Accepted
- **Context:** The repository and exact target hardware still need an audit.
- **Decision:** Framework selection can be approved at the product level, but implementation-specific details, drivers, protocols, process boundaries and hardware compatibility must remain subject to discovery and proof-of-concept validation.
- **Rationale:** A technology direction does not prove that every integration or device is feasible on every OS.
- **Consequences:** Continue M0 discovery and validate the chosen stack with a small cross-platform prototype before committing to broad hardware support.

## D-003 — Cross-platform support is a product requirement

- **Date:** 2026-12-18
- **Status:** Accepted
- **Context:** The owner wants Open DMX to support all three major desktop operating-system families.
- **Decision:** Windows, macOS and Linux are target platforms.
- **Alternatives considered:** Windows-first with other platforms later; Windows and macOS only.
- **Rationale:** The product should be designed and tested for all three rather than retrofitting portability after implementation.
- **Consequences:** Core logic must be OS-independent where possible; packaging, device access and hardware compatibility require per-OS validation. This does not imply every DMX adapter works on every OS.

## D-004 — Use React + TypeScript, Tauri 2 and Rust

- **Date:** 2026-12-18
- **Status:** Accepted — approved by project owner
- **Context:** The product needs a highly interactive, information-dense console UI and reliable native access to DMX hardware, MIDI, audio and network protocols. The owner confirmed the proposed stack.
- **Decision:**
  - **React + TypeScript** for the user interface.
  - **Tauri 2** for the cross-platform desktop application shell.
  - **Rust** for the native lighting engine, timing, project services and hardware/protocol integration.
  - A browser-based Touch client is a planned option, connected securely to the same application engine; its deployment model remains open.
- **Alternatives considered:** A browser-only website; Electron with a Node.js backend; a fully native Qt/C++ application.
- **Rationale:** This split combines web UI flexibility with a native engine that is independent of browser rendering and can isolate hardware access.
- **Trade-offs:** Rust has a learning curve; Tauri relies on platform webviews that require cross-platform testing; hardware drivers still need OS-specific work. Electron may offer a more uniform Chromium rendering environment but has a larger runtime footprint. Qt/C++ is a strong fully-native alternative but uses a different UI development model.
- **Consequences:** Proceed with repository discovery and a small cross-platform proof of concept. Keep DMX scheduling/output in Rust, never JavaScript timers. Validate webview behavior, packaging and target hardware before claiming support.
