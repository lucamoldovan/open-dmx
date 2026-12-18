# Open DMX — Architecture Notes

**Status:** Approved product architecture with initial desktop scaffold; runtime details remain prototype-validated  
**Last updated:** 2026-12-18

## Confirmed product-level constraints
- One authoritative project model shared by all workspaces.
- One authoritative lighting state and output-resolution pipeline.
- UI rendering must not block DMX frame scheduling.
- Hardware and protocol drivers must be isolated behind a stable interface.
- Fixture profiles define semantic attributes and physical channel mappings.
- A 512-slot DMX universe model, with scalable multi-universe output beyond four universes from the initial architecture.
- Channel inactivity must remain distinct from explicit DMX value zero.
- Output merge/priority rules must be deterministic and testable.
- Project files must be versioned, validated and recoverable.
- Hardware-dependent features must be capability-gated.
- A simulator must support development without physical hardware.
- Windows, macOS and Linux are target platforms.
- First release is single-computer / single-operator; multi-computer show control is deferred.
- Functional/workflow fidelity is prioritized over pixel-identical Daslight visuals.
- Internal canonical fixture-profile model with GDTF import boundary.
- Initial release prioritizes output; DMX input and RDM are deferred.
- More than four universes must be supported by design; exact tested target remains benchmark-dependent.
- Common USB-DMX interface families, Art-Net 4 and sACN/E1.31 are product-level output targets.

## Approved technology direction
- **UI:** React + TypeScript, using Vite as the initial development/build tool.
- **Desktop shell:** Tauri 2.
- **Native core:** Rust workspace. The first crate is `open-dmx-domain`.
- **Package tooling:** npm is the initial frontend package manager; commit a lockfile before calling builds reproducible.
- **Desktop boundary:** typed Tauri commands/events. Initial command returns native runtime status only.
- **Touch/remote:** optional responsive browser client using an authenticated connection to the same application engine; not part of this scaffold.

## Initial repository layout
- `apps/desktop/`: React application and Tauri shell.
- `crates/domain/`: hardware-independent domain primitives.
- `docs/project/`: product decisions and implementation record.

Grow into the crate layout in [Final Pre-Coding Architecture](FINAL-PRE-CODING-ARCHITECTURE.md) as vertical slices justify each boundary. Do not create empty crates solely to mirror a diagram.

## Output-driver architecture
All output backends consume the same resolved universe-frame stream. The lighting engine must not know vendor-specific packet formats or USB details.

Planned driver families:
1. Virtual output and deterministic recording/replay.
2. Art-Net 4 sender and discovery.
3. sACN/E1.31 sender.
4. Buffered serial USB (ENTTEC Pro family and only verified compatible models).
5. Host-timed USB (ENTTEC Open DMX USB family and verified compatible models).
6. Device-specific USB/libusb adapters.

Each driver reports capabilities separately. Unknown capabilities remain unknown. No device is marked supported until its exact model, firmware and operating-system combination has passed testing.

## Initial implementation constraints
- Frontend is presentation only; no JavaScript DMX timing.
- Rust owns future frame scheduling and hardware I/O.
- The first native command is diagnostic only and does not start output.
- The initial domain frame has exactly 512 slots; user-facing addresses are one-based.
- No output protocol, USB driver or hardware support is implemented by this scaffold.

## Validation still required
- Tauri webview behavior on Windows, macOS and Linux.
- Native build and frontend-to-Rust bridge on each target OS.
- Performance benchmarks above four universes.
- GDTF parser/license/version audit.
- Project persistence format and migrations.
- USB model/firmware/OS compatibility matrix.
- Output disconnect/crash/shutdown policy.
