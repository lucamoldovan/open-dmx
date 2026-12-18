# Open DMX — Product Charter

**Status:** Product direction approved; detailed scope remains in progress  
**Last updated:** 2026-12-18

## 1. Vision

Create a professional, dependable DMX lighting-control application inspired by the workflows and breadth of Daslight 5. It should let a lighting operator patch fixtures, program looks, build effects, run a live show and operate a simplified control surface.

The project should reproduce functional capabilities and useful workflows, while using original code, branding, assets and a documented project format.

## 2. Product outcomes

- Configure fixtures, personalities, universes and DMX addresses.
- Organize fixtures into groups and spatial layouts.
- Program and combine scenes predictably.
- Create reusable effects and chases.
- Output stable DMX data through explicitly supported hardware and network protocols.
- Operate shows live without accidentally damaging stored programming.
- Synchronize playback to tempo, audio or supported external clocks.
- Build timeline-based shows.
- Map supported external controllers.
- Provide a simplified Touch/operator interface.
- Diagnose output, input and hardware problems.

## 3. Product principles

1. **Reliable output first.** A stable lighting engine is more important than visual polish.
2. **One source of truth.** All workspaces and input methods operate on one project and lighting engine.
3. **Hardware honesty.** Advertise only hardware and protocols actually implemented and tested.
4. **No fake features.** Every visible control must work or be clearly marked unavailable.
5. **Safe live operation.** Blind edits, temporary overrides, release behavior and output faults must be explicit.
6. **Professional workflow.** Favor information-dense, responsive console layouts over generic dashboard cards.
7. **Recoverable projects.** Use versioned files, validation, backups and migrations.
8. **Testable behavior.** Important engine behavior must be deterministic and covered by tests.
9. **Capability-aware UI.** Hide or disable features that the selected hardware cannot support.
10. **Documented evolution.** Record decisions and implementation changes in this folder.

## 4. Reference and scope

The primary functional reference is [the Daslight 5 Functional Specification](../DASLIGHT-5-FUNCTIONAL-SPECIFICATION.md), based on the 77-page user manual reviewed for this project.

The reference covers Setup, Control, Touch, fixtures, patching, scenes, effects, Super Scenes, synchronization, external mappings, visualizer, hardware management, standalone operation and project settings.

The functional reference is not proof of proprietary implementation details. Where the manual is silent, behavior must be discussed, tested or explicitly marked as an Open DMX design decision.

## 5. Confirmed platform requirement

The product is intended to support **Windows, macOS and Linux**. Cross-platform support is a product requirement, not merely a future possibility. The implementation and release process must include platform-specific packaging, testing and hardware compatibility validation.

## 6. Approved application architecture direction

The approved technology stack is:

- **React + TypeScript** for the user interface and interactive workspaces.
- **Tauri 2** for packaging the desktop application on Windows, macOS and Linux.
- **Rust** for the native lighting engine, deterministic timing, project services and hardware/protocol integration.

The main operator application is a desktop application, not a browser-only website. Its core lighting and DMX output functionality must work locally without requiring an internet connection.

A browser-based Touch client is planned as an option for phones and tablets. Its deployment model, pairing flow and permissions still need to be designed. It must connect securely to the same authoritative lighting engine.

The approved stack is a product-level decision; implementation details and hardware compatibility still require a repository audit and proof-of-concept validation.

## 7. Success criteria

A first usable release should allow an operator to:
- Create and save a project.
- Add fixture profiles and patch fixtures without address collisions.
- Organize fixtures into groups.
- Preview channel levels without physical hardware.
- Output a programmed scene to a verified supported interface.
- Create and trigger scenes with predictable merge/fade behavior.
- Recover a saved project after closing and reopening the app.

Later releases can add advanced effects, timeline programming, synchronization, external mappings, Touch and visualizer functionality.
