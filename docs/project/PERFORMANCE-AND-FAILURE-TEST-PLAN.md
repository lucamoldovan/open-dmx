# Performance and Failure Test Plan

**Last updated:** 2026-12-18  
**Status:** Initial benchmark plan; targets are test points, not guaranteed product limits.

## Scheduler behavior
- Default scheduler interval: 25 ms (40 Hz).
- Prototype rejects intervals below 23 ms.
- The worker uses monotonic time and avoids catch-up bursts.
- Every active universe is refreshed every tick.
- One latest pending frame per universe; repeated submissions coalesce.
- Multi-universe render batches are inserted atomically after capacity preflight.

## Universe-count test matrix
| Test point | Universes | Frame interval | Approx. output frames/sec |
|---|---:|---:|---:|
| Minimum multi-universe | 8 | 25 ms | 320 |
| Initial scale | 16 | 25 ms | 640 |
| Extended scale | 32 | 25 ms | 1,280 |
| Stress point | 64 | 25 ms | 2,560 |

The 64-universe default scheduler cap is a configurable resource guard only. No universe-count guarantee is made by this test plan.

## Measurements
- Tick interval mean, p95, p99 and maximum.
- Per-universe output age and send latency.
- Frame submissions, coalesced updates, rejected submissions and driver errors.
- CPU and memory usage.
- Network packet rate, loss and jitter for Art-Net/sACN.
- UI responsiveness while the output worker is saturated.

## Failure injection
- One universe returns errors while other universes continue (automated fault-injection test added).
- Driver startup fails.
- Driver stops unexpectedly or reports Faulted.
- Output queue reaches configured universe capacity.
- Multi-universe render batch exceeds capacity; verify that no subset of the batch is queued.
- Producer submits faster than output cadence.
- Shutdown occurs with pending frames.
- Existing project file is atomically replaced on Windows, macOS and Linux (automated replacement test added).
- Network destination disappears and returns.
- ENTTEC USB Pro disconnects during a changed-frame write; verify error reporting and explicit recovery.
- Repeated identical ENTTEC USB Pro frames do not cause repeated serial writes; changed frames are transmitted.

## Pass criteria to define from evidence
- No unbounded queue growth.
- No stale-frame backlog after a burst; newest pending value wins.
- No scheduler drift accumulation after a slow tick.
- A single universe error does not corrupt other universe frames.
- Errors are visible in diagnostics with endpoint/universe context.
- Safe stop behavior is documented and tested for each driver.

## Virtual benchmark harness
A repeatable software-only harness is available:

```bash
cargo run -p open-dmx-output-scheduler --example multi_universe_benchmark -- 8 16 32 64
```

It measures scheduler ticks and virtual universe-frame submissions over a three-second interval per test point. It does not measure network packet delivery, hardware latency, OS scheduling jitter under load, or physical DMX refresh quality. Record actual output, machine/OS details and CI or local commit SHA before using any result to set a product guarantee.
