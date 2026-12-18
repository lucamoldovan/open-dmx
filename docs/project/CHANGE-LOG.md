# Open DMX — Project Change Log

## 2026-12-18 — Project documentation foundation
- Created persistent project documentation and established the Daslight 5 manual functional specification as reference.
- No application implementation or hardware compatibility was claimed.

## 2026-12-18 — Stack and output direction approved
- Recorded Windows, macOS and Linux support; React + TypeScript, Tauri 2 and Rust.
- Recorded broad common USB-DMX, Art-Net 4 and sACN/E1.31 targets.
- Documented distinct buffered serial, host-timed USB and device-specific USB/libusb driver families.
- No hardware driver or protocol sender was claimed.

## 2026-12-18 — First-release direction and pre-coding architecture
- Owner confirmed functional fidelity, single-computer first release, output-first scope, canonical fixture model with GDTF import and more than four universes.
- Added the final pre-coding architecture baseline.

## 2026-12-18 — Repository audit and desktop foundation scaffold
- Audited remote `main`: documentation-only repository, with no application manifests, source, tests, CI or license.
- Added [Repository Audit](REPOSITORY-AUDIT.md) and a separate `feat/desktop-foundation` branch to preserve `main`.
- Added React + TypeScript/Vite frontend, Tauri 2 shell, Rust workspace, initial DMX domain primitives and cross-platform CI scaffold.
- CI and local build verification remain pending. No physical DMX output, Art-Net, sACN or USB support is implemented.
