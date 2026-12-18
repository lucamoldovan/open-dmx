# USB-DMX Compatibility Matrix

**Last updated:** 2026-12-18  
**Status:** Research baseline plus one driver prototype — no USB device is hardware-verified.

Open DMX will not claim generic "FTDI compatible" support. Each entry must identify the exact product, hardware revision, firmware, transport/protocol, operating system and test evidence.

| Device family / candidate | Transport family | Windows | macOS | Linux | Current status |
|---|---|---|---|---|---|
| ENTTEC DMX USB Pro 70304 | Buffered FTDI serial / Pro widget protocol | Unverified | Unverified | Unverified | Driver prototype and packet tests added; hardware HIL required on each OS |
| ENTTEC DMX USB Pro Mk2 | Buffered FTDI serial, dual-port model | Unverified | Unverified | Unverified | Candidate; dual independent port mapping must be tested |
| ENTTEC Open DMX USB | Host-timed FTDI USB | Unverified | Unverified | Unverified | Candidate; host timing and OS driver behavior require separate implementation |
| DMXKing models documented as Pro-compatible | Model-specific Pro-compatible serial protocol | Unverified per model | Unverified per model | Unverified per model | Candidate only; do not infer compatibility across the brand |
| Other FTDI/libusb adapters | Device-specific | Unverified | Unverified | Unverified | No generic support claim |

## Required evidence before a row can become Supported
- Exact retail model, hardware revision and firmware recorded.
- USB VID/PID and interface/endpoint details captured.
- Transport protocol and licensing reviewed.
- Open, configure, send continuous frames, stop and reconnect tests pass.
- Correct channel data and frame cadence verified with a DMX analyzer or known-good receiver.
- Hot unplug, reconnect, application crash and OS sleep/resume behavior tested.
- Cross-platform permission, driver and packaging behavior tested.
- Known limitations and safe-stop behavior documented.

## Driver families must remain separate
1. Buffered serial: adapter maintains frame transmission/buffering; host sends complete frame updates.
2. Host-timed: host software must generate break/MAB/DMX timing. This is sensitive to scheduling and platform behavior.
3. Device-specific USB/libusb: each product requires a protocol-specific implementation.

## Failure behavior baseline
- A disconnect marks the endpoint faulted and is surfaced to the operator.
- Do not silently switch to another endpoint.
- Do not automatically send a blackout unless the exact device and rig policy has been validated.
- Reconnect requires an explicit, observable state transition; automatic retry may be added with bounded backoff after testing.
- An output endpoint must be exclusively owned by one driver instance.

No device in this matrix is currently marked Supported.

## Implemented prototype boundary — ENTTEC DMX USB Pro 70304
- Crate: `crates/output-enttec-pro`.
- Protocol: ENTTEC Pro widget framing (0x7E start, Label 0x06, little-endian payload length 513, Null START Code 0x00, 512 slots, 0xE7 end).
- Serial transport: explicitly selected OS serial-port path; 57600 is the documented virtual-COM setting for this widget and does not control USB bus speed.
- Application mapping: exactly one application universe per configured driver instance. The adapter sends only when frame contents change; the hardware buffer handles continuous DMX output between updates.
- Native commands: enumerate serial ports; start the selected Pro output only after explicit physical-output confirmation.
- Current stop behavior: closes the serial handle and does not inject a blackout. This is intentionally not presented as a validated safe-stop policy.
- Tests: packet framing and config validation only. No USB device, DMX analyzer or real fixture test has been performed.

The Pro API defines the packet framing and send-DMX label in [ENTTEC's official API specification](https://cdn.enttec.com/pdf/assets/70304/70304_DMX_USB_PRO_API.pdf). The current product specification lists one DMX output universe and a maximum output refresh rate of 40 FPS; the scheduler's default 25 ms cadence is 40 Hz, but actual timing still needs hardware measurement. See [ENTTEC product specifications](https://www.enttec.com/product/dmx-usb-interfaces/dmx-usb-pro-professional-1u-usb-to-dmx512-converter/).
