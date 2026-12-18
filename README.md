# Open DMX

Open DMX is a cross-platform DMX lighting-control application inspired by the functional workflows of Daslight 5. It prioritizes functional fidelity, reliable output and a professional operator workflow over pixel-identical recreation.

## Technology

- React + TypeScript + Vite — desktop interface.
- Tauri 2 — Windows, macOS and Linux desktop shell.
- Rust — domain model, lighting engine, deterministic timing and output drivers.

The main application is local-first and must work offline. The UI never owns DMX timing or writes directly to hardware.

## Current development status

The `feat/desktop-foundation` branch contains the initial frontend shell, Tauri bridge and Rust domain primitives. The native status command is diagnostic only. No DMX output backend, Art-Net, sACN or USB adapter driver is implemented yet.

## Run locally

Prerequisites: Node.js 22+, Rust stable, and the platform-specific Tauri 2 development dependencies.

```bash
npm install
npm run tauri dev
```

Build the frontend and run the hardware-independent domain tests:

```bash
npm run build
cargo test -p open-dmx-domain
```

See [Project Documentation](docs/project/README.md) for product decisions, architecture, repository audit and roadmap.

## Hardware policy

USB-DMX adapters do not share one universal protocol. Exact model, firmware and operating-system combinations must be tested before support is advertised. Output stays disabled until a real backend is implemented, validated and explicitly armed.

## Reference and intellectual property

The Daslight 5 manual is used as a functional reference for observable workflows. Open DMX uses its own implementation, branding and assets. No proprietary project-format or hardware-protocol compatibility is implied.
