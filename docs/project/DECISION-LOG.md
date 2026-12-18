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

## D-002 — Keep technical stack and hardware choices open until discovery

- **Date:** 2026-12-18
- **Status:** Accepted
- **Context:** The current project documentation does not establish a confirmed application stack, target OS matrix or exact supported DMX hardware.
- **Decision:** Do not lock framework, language, driver or hardware support before discussing target requirements and inspecting the repository.
- **Rationale:** These choices materially affect architecture and compatibility.
- **Consequences:** Complete M0 discovery before committing to a production architecture.
