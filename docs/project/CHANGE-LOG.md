# Open DMX — Project Change Log

## 2026-12-18 — Project documentation foundation
- Created the `docs/project/` documentation area and the product charter, feature tracker, roadmap, architecture notes, decision log and open questions.
- Established the Daslight 5 manual functional specification as the feature reference.
- No application implementation or hardware compatibility was claimed.

## 2026-12-18 — Cross-platform requirement and stack approved
- Recorded Windows, macOS and Linux as target platforms.
- Owner approved React + TypeScript, Tauri 2 and Rust.
- Documented the native lighting engine boundary and optional browser Touch direction.

## 2026-12-18 — DMX interface and network-output research
- Owner confirmed broad support for common/basic USB-DMX interfaces and Art-Net.
- Added sACN / ANSI E1.31 as a complementary network-output target.
- Researched ENTTEC Open DMX USB versus buffered DMX USB Pro behavior; documented that they need different timing/driver approaches.
- Added DMXKing-compatible Pro protocol devices, verified FTDI serial devices and device-specific USB/libusb adapters as compatibility targets.
- Documented OLA's useful device/protocol coverage and its platform limitation: it is not a complete Windows/macOS/Linux backend strategy.
- Added a modular output-driver architecture and explicit capability reporting.
- Prioritized virtual output, Art-Net, sACN, buffered serial USB, host-timed USB and then device-specific USB drivers.
- Added hardware-in-the-loop and per-model/per-OS compatibility requirements.
- No hardware driver or protocol sender is claimed as implemented or tested.


## 2026-12-18 — First-release direction and pre-coding architecture
- Owner confirmed functional/workflow fidelity over pixel-identical recreation.
- Confirmed a single-computer / single-operator first release; multi-computer show control is deferred.
- Confirmed DMX output first; DMX input and RDM are deferred.
- Confirmed an internal canonical fixture-profile model with GDTF import.
- Confirmed scalable output beyond four universes from the initial architecture; exact benchmark target remains open.
- Added the final pre-coding architecture baseline and updated roadmap, architecture notes, feature tracker and open questions.
- No implementation or hardware compatibility is claimed by these planning updates.
