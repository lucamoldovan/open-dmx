# USB-DMX Compatibility Matrix

**Last updated:** 2026-12-18  
**Status:** Research baseline only — no USB driver is implemented or hardware-verified.

Open DMX will not claim generic "FTDI compatible" support. Each entry must identify the exact product, hardware revision, firmware, transport/protocol, operating system and test evidence.

| Device family / candidate | Transport family | Windows | macOS | Linux | Current status |
|---|---|---|---|---|---|
| ENTTEC DMX USB Pro | Buffered FTDI serial / Pro widget protocol | Unverified | Unverified | Unverified | Candidate; protocol implementation and hardware tests required |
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
