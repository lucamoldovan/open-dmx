# Open DMX — Project Documentation

This folder is the persistent working record for product planning and development. Update it whenever a meaningful requirement, decision, milestone, implementation change, test result or limitation is established.

## Documents

| Document | Purpose |
|---|---|
| [Product Charter](PRODUCT-CHARTER.md) | Product vision, target users, principles and scope |
| [Feature Tracker](FEATURE-TRACKER.md) | Feature inventory and implementation status |
| [Roadmap](ROADMAP.md) | Active phases, milestones, dependencies and exit criteria |
| [Architecture Notes](ARCHITECTURE-NOTES.md) | Confirmed architecture, proposals and unresolved technical choices |
| [Final Pre-Coding Architecture](FINAL-PRE-CODING-ARCHITECTURE.md) | Implementation baseline and module boundaries |
| [Repository Audit](REPOSITORY-AUDIT.md) | Verified initial GitHub tree, documentation analysis and implementation gaps |
| [Decision Log](DECISION-LOG.md) | Important decisions, rationale, alternatives and consequences |
| [Open Questions](OPEN-QUESTIONS.md) | Questions that need discussion or validation |
| [Change Log](CHANGE-LOG.md) | Human-readable record of meaningful project changes |

## Documentation rules

1. Treat this folder as the persistent project memory. Do not rely on chat history as the only record.
2. Record user-approved requirements and decisions. Mark proposals as **Proposed** until agreed.
3. Never present an assumption as a confirmed requirement.
4. Every feature must have a status: Not started, In progress, Blocked, Implemented, Tested, or Deferred.
5. A feature is not complete because a UI control exists. It needs implementation, tests and documented limitations.
6. For each meaningful implementation change, update the relevant feature status, roadmap and change log.
7. Record the reason for important decisions, alternatives considered, trade-offs and date.
8. Keep documentation accurate. If implementation disagrees with docs, identify and resolve the discrepancy.
9. Link to the functional reference and cite manual page ranges when a requirement comes from the Daslight 5 manual.
10. Never store credentials, API keys, passwords or other secrets in project documentation.

## Reference documents
- [Daslight 5 Functional Specification](../DASLIGHT-5-FUNCTIONAL-SPECIFICATION.md)
- [Initial Implementation Roadmap](../IMPLEMENTATION-ROADMAP.md)

The functional specification describes the reference product. These documents track the decisions and actual state of **Open DMX**.
