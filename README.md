# Open DMX

Open DMX is a cross-platform DMX lighting-control application inspired by the functional workflows of Daslight 5.

## Approved technology direction

- **React + TypeScript** — interactive user interface and workspaces.
- **Tauri 2** — desktop application shell for Windows, macOS and Linux.
- **Rust** — native lighting engine, deterministic DMX timing, project services and hardware/protocol integrations.

The main operator product is a desktop application and must work locally without an internet connection. A browser-based Touch client is planned as an optional remote interface; its deployment and authentication model are still being designed.

The UI must never be responsible for real-time DMX scheduling. DMX frame generation and output belong in the native Rust core.

## Development documentation

- [Daslight 5 Functional Specification](docs/DASLIGHT-5-FUNCTIONAL-SPECIFICATION.md) — feature inventory and behavior reference covering Setup, Control, fixture profiles, patching, scene types, effects, Super Scenes, live operation, mappings, Touch, remote operation, visualizer, hardware tools and standalone features.
- [Implementation Roadmap](docs/IMPLEMENTATION-ROADMAP.md) — initial UI structure, engine requirements, phased implementation plan and acceptance tests.
- [Project Documentation Index](docs/project/README.md) — current product decisions, feature tracker, roadmap, architecture notes, open questions and change log.

## Current status

The technology direction is approved. Repository and hardware discovery, detailed architecture, and a cross-platform proof of concept are the next steps. No specific USB-DMX adapter or network protocol should be advertised as supported until it has been implemented and tested on the relevant operating systems.

## Hardware note

DMX USB adapters do not share one universal protocol. Identify and test exact adapter models before claiming support. Simulator mode should be available for development, and real output should include clear device status, output arming and safe disconnect behavior.

## Reference and intellectual property

The Daslight 5 manual is used as a functional reference for observable workflows. Open DMX should use its own implementation, branding and assets. Do not claim compatibility with proprietary project formats or hardware protocols without verified support.
