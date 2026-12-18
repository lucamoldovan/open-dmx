# Open DMX — Project Documentation

This folder is the persistent project record and source of truth for product requirements, decisions, architecture, status and engineering evidence.

## Start here
- [Product Charter](PRODUCT-CHARTER.md) — product vision and constraints.
- [Decision Log](DECISION-LOG.md) — accepted owner decisions and engineering baselines.
- [Active Roadmap](ROADMAP.md) — current milestones and exit criteria.
- [Feature Tracker](FEATURE-TRACKER.md) — implementation status; UI controls alone do not count as complete.
- [Architecture Notes](ARCHITECTURE-NOTES.md) — actual current implementation and constraints.
- [Final Pre-Coding Architecture](FINAL-PRE-CODING-ARCHITECTURE.md) — architecture baseline used to begin implementation.
- [Repository Audit](REPOSITORY-AUDIT.md) — initial remote repository state and audit findings.
- [Open Questions](OPEN-QUESTIONS.md) — unresolved decisions and validation work.
- [Change Log](CHANGE-LOG.md) — meaningful code, decision and documentation changes.
- [USB Compatibility Matrix](USB-COMPATIBILITY-MATRIX.md) — model/OS support evidence; all current entries unverified.
- [GDTF Import Mapping](GDTF-IMPORT-MAPPING.md) — currently mapped structures, warning behavior and missing coverage.
- [Frontend Functional Completion Plan](FRONTEND-FUNCTIONAL-COMPLETION-PLAN.md) — ordered frontend delivery slices and per-feature audit gates.\n- [First Release Scope Proposal](FIRST-RELEASE-SCOPE-PROPOSAL.md) — proposed first operator-usable release, pending owner approval.
- [Performance and Failure Test Plan](PERFORMANCE-AND-FAILURE-TEST-PLAN.md) — multi-universe benchmark and fault-injection plan.

## Reference documents
- [Daslight 5 Functional Specification](../DASLIGHT-5-FUNCTIONAL-SPECIFICATION.md) — functional inventory derived from the manual.
- [Initial Implementation Roadmap](../IMPLEMENTATION-ROADMAP.md) — historical planning document; the active roadmap above takes precedence.

## Documentation rules
1. Keep owner-confirmed requirements separate from engineering proposals.
2. Record rationale, trade-offs and follow-up validation for decisions.
3. Update feature status only when implementation and evidence justify it.
4. Record failed tests and limitations, not just successes.
5. Never claim a protocol or hardware device is supported based only on packet code or a passing compile.
6. Never store secrets, private credentials or personal data in the repository.
