# Open DMX — Product Charter

**Status:** Product direction approved; detailed scope remains in progress  
**Last updated:** 2026-12-18

## 1. Vision

Create a professional, dependable DMX lighting-control application inspired by the workflows and breadth of Daslight 5. It should let a lighting operator patch fixtures, program looks, build effects, run a live show and operate a simplified control surface.

The project prioritizes functional and workflow fidelity over pixel-for-pixel visual recreation, while using an original professional interface, code, branding, assets and documented project format.

## 2. Product outcomes

- Configure fixtures, personalities, universes and DMX addresses.
- Organize fixtures into groups and spatial layouts.
- Program and combine scenes predictably.
- Create reusable effects and chases.
- Output stable DMX data through common USB interfaces and network protocols.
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

The functional reference is not proof of proprietary implementation details. Where the manual is silent, behavior must be discussed, tested or explicitly marked as an Open DMX design decision.

## 5. Confirmed platform requirement

The product is intended to support Windows, macOS and Linux. Cross-platform support is a product requirement, not merely a future possibility.

## 6. Approved application architecture direction

- **React + TypeScript** for the UI.
- **Tauri 2** for the desktop application on Windows, macOS and Linux.
- **Rust** for the native lighting engine, deterministic timing, project services and hardware/protocol integration.

The main operator application is a desktop application and must work locally without requiring an internet connection. A browser-based Touch client is planned as an option for phones and tablets; its deployment, pairing and permission model remain open.

## 7. Confirmed DMX output scope

Open DMX must aim for broad support of common/basic USB-DMX interface families, not one vendor or one device. The initial compatibility targets include:

- ENTTEC DMX USB Pro and Pro Mk2 family.
- ENTTEC Open DMX USB and compatible host-timed interfaces.
- DMXKing interfaces where the exact model uses a supported/verified protocol.
- Common FTDI serial devices where protocol compatibility is confirmed.
- Additional known USB/libusb devices through dedicated drivers.

Network output targets include **Art-Net 4** and **sACN / ANSI E1.31**.

This does not promise compatibility with every anonymous USB-DMX clone. Device transport, firmware, timing, operating-system permissions and capabilities differ. Every advertised device must be tested and listed by exact model and supported OS. DMX input and RDM are separate capabilities and are not implied by output support.

## 8. Confirmed first-release direction

- Functional/workflow fidelity to the Daslight 5 reference takes priority over exact visual recreation.
- The first release is single-computer / single-operator first. Multi-computer show control is deferred; the architecture should avoid blocking a future remote client.
- Initial scope prioritizes DMX output. DMX input and RDM are deferred and must remain separate capabilities.
- Open DMX uses an internal canonical fixture-profile model and plans to import GDTF profiles into that model. GDTF is an import format, not the runtime's required internal representation.
- The output architecture must support more than four universes from the beginning. There is no confirmed fixed upper limit yet; the exact initial performance target and supported universe count must be established through benchmarks and protocol/hardware validation.

## 9. Success criteria

A first usable release should allow an operator to:
- Create and save a project.
- Add fixture profiles and patch fixtures without address collisions.
- Organize fixtures into groups.
- Preview channel levels without physical hardware.
- Output a programmed scene to virtual output and at least one verified real output path.
- Create and trigger scenes with predictable merge/fade behavior.
- Recover a saved project after closing and reopening the app.

## 10. Research references

- ENTTEC product documentation for [Open DMX USB](https://www.enttec.com/product/dmx-usb-interfaces/open-dmx-usb/) and [DMX USB Pro](https://www.enttec.com/product/dmx-usb-interfaces/dmx-usb-pro-professional-1u-usb-to-dmx512-converter/).
- [ENTTEC USB interface input/output distinctions](https://support.enttec.com/dmx/usbdmx/usbdmx-input-output).
- [Art-Net 4 background and specification](https://art-net.org.uk/background/).
- [ANSI E1.31 / sACN standard](https://tsp.esta.org/tsp/documents/docs/ANSI_E1-31-2018.pdf).
- [Open Lighting Architecture supported protocols and USB devices](https://docs.openlighting.org/ola/doc/latest/).
- [OLA USB serial device support](https://docs.openlighting.org/ola/conf/ola-usbserial.conf.html).

These sources inform the product requirements; they do not establish that Open DMX has implemented or tested the listed integrations.
