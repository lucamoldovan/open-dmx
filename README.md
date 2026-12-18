# Open DMX

Open DMX is a cross-platform DMX lighting-control application inspired by the functional workflows of Daslight 5. It prioritizes functional fidelity, reliable output and a professional operator workflow over pixel-identical recreation.

## Technology
- React + TypeScript + Vite — desktop interface.
- Tauri 2 — Windows, macOS and Linux desktop shell.
- Rust — domain model, deterministic output scheduler and protocol/device drivers.

The application is local-first and must work offline. The UI never owns DMX timing or writes directly to hardware.

## Current development state
The `feat/desktop-foundation` branch contains the initial frontend/Tauri shell, Rust domain and project model, output scheduler, virtual backend, Art-Net ArtDmx adapter, sACN adapter and first-pass GDTF profile importer. The Overview workspace can start the virtual backend, submit a test frame and inspect scheduler telemetry.

These are active prototypes awaiting CI and interoperability validation. The virtual backend is software-only and never emits a physical DMX signal. The Overview workspace can explicitly arm Art-Net unicast or sACN network output. The Rust backend now includes an explicit-interface ArtPoll discovery service and a Tauri discovery command; it resolves the directed broadcast from the selected active interface's OS-reported metadata and rejects mismatched manual overrides. Fixture controls can be compiled into complete universe frames and submitted atomically through the native scheduler. The native bridge also exposes project validation/load/atomic-save, GDTF archive import and offline fixture-frame preview. sACN can bind to an explicitly selected local IPv4 interface and reuses a persisted source CID across restarts. These backend increments are awaiting cross-platform CI; frontend interface-selection workflows and physical/network interoperability remain outstanding. The protocol-neutral `crates/network-interfaces` layer exposes each IPv4 address, netmask and OS-reported broadcast address for Art-Net discovery and future network adapters. A native command now enumerates local IPv4 interfaces for the future selector. Full GDTF feature coverage, host-timed OpenDMX and other USB families, operator workspaces and physical hardware verification are not complete. A first buffered serial prototype for the single-universe ENTTEC DMX USB Pro is now present, but no physical device has been tested.

## Run locally
Prerequisites: Node.js 22+, Rust stable (1.88+ baseline), and platform-specific Tauri 2 development dependencies. `package-lock.json` and `Cargo.lock` are committed; CI verifies them with `npm ci` and `cargo --locked`.

```bash
npm install
npm run tauri dev
```

Build and test the Rust workspace:

```bash
npm run build
cargo test --workspace
cargo fmt --all -- --check
```

See [Project Documentation](docs/project/README.md) for product decisions, architecture, compatibility matrix, performance plan and roadmap.

## Hardware policy
USB-DMX adapters do not share one universal protocol. Exact model, firmware and operating-system combinations must be tested before support is advertised. Network packet encoders are not proof of node interoperability. Output stays disabled until a backend is implemented, validated and explicitly armed.

## Reference and intellectual property
The Daslight 5 manual is used as a functional reference for observable workflows. Open DMX uses its own implementation, branding and assets. No proprietary project-format or hardware-protocol compatibility is implied.
