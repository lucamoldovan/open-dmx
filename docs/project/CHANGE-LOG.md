# Open DMX — Project Change Log

## 2026-12-18 — Project documentation foundation
- Created persistent project documentation and established the Daslight 5 manual functional specification as reference.
- No application implementation or hardware compatibility was claimed.

## 2026-12-18 — Stack and output direction approved
- Recorded Windows, macOS and Linux support; React + TypeScript, Tauri 2 and Rust.
- Recorded broad common USB-DMX, Art-Net 4 and sACN/E1.31 targets.
- Documented distinct buffered serial, host-timed USB and device-specific USB/libusb driver families.

## 2026-12-18 — First-release direction and pre-coding architecture
- Owner confirmed functional fidelity, single-computer first release, output-first scope, canonical fixture model with GDTF import and more than four universes.
- Added the final pre-coding architecture baseline.

## 2026-12-18 — Repository audit and desktop foundation scaffold
- Audited remote `main`: documentation-only repository, with no application manifests, source, tests, CI or license.
- Added [Repository Audit](REPOSITORY-AUDIT.md) and a separate `feat/desktop-foundation` branch to preserve `main`.
- Added React + TypeScript/Vite frontend, Tauri 2 shell, Rust workspace, initial DMX domain primitives and cross-platform CI.
- Initial CI frontend build and domain tests passed on available runners; full workspace checks were still running at the time of this update.

## 2026-12-18 — Output contract and virtual backend
- Added a shared output-driver trait with explicit capabilities, health and lifecycle.
- Added an in-memory virtual backend that stores the latest complete frame per universe.
- Added a 16-universe test and latest-frame replacement test.
- CI verification for this increment is pending. No network or physical output backend is implemented.

## 2026-12-18 — CI follow-up and documentation cleanup
- Initial full Rust workspace checks exposed a missing Tauri icon asset; added the application icon and corrected the Tauri library target name.
- Clarified that the original top-level implementation roadmap is a historical planning reference; the active milestone tracker is `docs/project/ROADMAP.md`.
- Re-ran cross-platform CI against the corrected foundation. Final results are pending.
