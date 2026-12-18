# Open DMX — Architecture Notes

**Status:** Approved product architecture with initial desktop and virtual-output foundation; runtime details remain prototype-validated  
**Last updated:** 2026-12-18

## Confirmed product-level constraints
- One authoritative project model and lighting state.
- UI rendering must not block DMX frame scheduling.
- Hardware/protocol drivers are isolated behind a stable interface.
- Fixture profiles define semantic attributes and physical channel mappings.
- A DMX universe has 512 slots; multi-universe output must scale beyond four.
- Inactive channel contribution differs from explicit DMX value zero.
- Output merge/priority rules must be deterministic and testable.
- Project files must be versioned, validated and recoverable.
- Hardware features are capability-gated; simulator mode is required.
- Windows, macOS and Linux are target platforms.
- First release is single-computer / single-operator.
- Functional/workflow fidelity takes priority over pixel-identical visuals.
- Internal canonical fixture model with GDTF import.
- Output first; DMX input and RDM deferred.
- Art-Net 4, sACN/E1.31 and broad model-verified USB-DMX support are product targets.

## Approved technology direction
- **UI:** React + TypeScript with Vite.
- **Desktop shell:** Tauri 2.
- **Native core:** Rust workspace.
- **Package tooling:** npm; a lockfile is required for reproducible builds.
- **Desktop boundary:** typed Tauri commands/events. Initial command is diagnostic only.
- **Touch/remote:** optional authenticated browser client; not part of current scaffold.

## Initial repository layout
- `apps/desktop/`: React application and Tauri shell.
- `crates/domain/`: hardware-independent domain primitives.
- `crates/output-api/`: driver lifecycle, capability and frame-submission contract.
- `crates/output-virtual/`: in-memory output backend for tests and development.
- `docs/project/`: product decisions and implementation record.

Add further crates as vertical slices require them; do not create empty crates solely to mirror a diagram.

## Output-driver contract
All output backends consume the same resolved frame representation. The current trait defines capabilities, start, frame submission, health and stop. It is intentionally synchronous and minimal at this stage; scheduler ownership, bounded delivery, endpoint identity and asynchronous driver execution are not yet implemented.

The virtual backend stores the latest full frame per application universe ID in a dynamically sized ordered map. It has no four-universe ceiling and reports no physical DMX input or RDM capability. This is a software test backend, not a physical output driver.

Planned driver families:
1. Virtual output and deterministic recording/replay.
2. Art-Net 4 sender and discovery.
3. sACN/E1.31 sender.
4. Buffered serial USB (ENTTEC Pro family and only verified compatible models).
5. Host-timed USB (ENTTEC Open DMX USB family and verified compatible models).
6. Device-specific USB/libusb adapters.

## Initial implementation constraints
- Frontend is presentation only; no JavaScript DMX timing.
- Rust owns future frame scheduling and hardware I/O.
- Native status command does not start output.
- Domain frame has exactly 512 slots; user-facing addresses are one-based.
- No protocol sender, USB driver or hardware support is implemented.

## Validation still required
- Tauri webview, native bridge and packaging on all target OSes.
- Deterministic output scheduler, bounded queues and fault isolation.
- Universe/frame-rate benchmarks above four universes.
- GDTF parser/license/version audit.
- Project persistence format and migrations.
- USB model/firmware/OS compatibility matrix.
- Output disconnect/crash/shutdown policy.
