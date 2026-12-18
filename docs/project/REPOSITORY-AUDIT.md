# Open DMX — Repository Audit

**Audit date:** 2026-12-18  
**Audited ref:** `main` at `ba0bc2afa6f6f27423548136f4a9405e5959d063`  
**Status:** Initial remote GitHub audit; local toolchain not yet inspected

## Repository baseline

The GitHub repository metadata, current `main` ref, recursive Git tree and project documents were inspected. The repository was documentation-only at the audited commit.

| Area | Finding |
|---|---|
| Default branch | `main` |
| Visibility | Public |
| Application source | None |
| Frontend manifest | No `package.json` |
| Rust workspace | No root `Cargo.toml` |
| Tauri app | No Tauri config or bridge |
| Tests | No test suite |
| CI | No GitHub Actions workflow |
| License | No license file or repository license metadata |
| Documentation | Functional spec, initial roadmap and eight project docs |
| Build artifacts/releases | None in repository tree |

## Documentation analysis

### Consistent decisions
- Functional/workflow fidelity over pixel-identical recreation.
- React + TypeScript, Tauri 2 and Rust.
- Windows, macOS and Linux are target platforms.
- Single-computer / single-operator first release.
- DMX output first; DMX input and RDM deferred.
- Internal canonical fixture model with GDTF import.
- More than four universes by design; exact guaranteed count is benchmark-dependent.
- Art-Net 4 and sACN/E1.31 network output targets.
- USB support must be model- and OS-specific.
- Virtual output is required for development and tests.
- UI rendering must not own output timing.

### Gaps and ambiguities
1. The first usable release is not bounded. The manual-derived feature inventory is broad; implementation should be driven by complete vertical slices.
2. Output scheduling remains conceptual: queue ownership, coalescing, rate policy, lifecycle and disconnect behavior need executable contracts.
3. Protocol universe mapping needs explicit boundary validation. App universe IDs must not be conflated with Art-Net Port-Addresses or sACN universe numbers.
4. The minimum canonical fixture schema is not yet defined, particularly channel functions, coarse/fine pairs, mode footprints, logical attributes and import diagnostics.
5. GDTF parser selection needs maintenance, license, supported-version, parser-safety and multi-beam review.
6. Project format needs a round-trip prototype covering versioning, migration, assets and atomic save/recovery.
7. Disconnect, crash and shutdown output policies are unresolved; blackout must not be assumed universally safe.
8. No exact USB hardware inventory or OS test matrix is recorded.
9. Universe/frame-rate performance targets above four universes remain open.
10. License, dependency policy, signing and installer/update strategy are unresolved.

### Documentation maintenance
- The original `docs/IMPLEMENTATION-ROADMAP.md` still calls itself technology-agnostic despite the approved stack. Retain it as the initial planning reference; the active `docs/project/ROADMAP.md` is authoritative.
- The active roadmap should bound the first release around a complete Setup → program → output → save/reopen workflow.
- Developer setup instructions and a reproducible lockfile are missing at baseline.

## Recommended sequence
1. Establish a minimal React/Tauri/Rust shell and prove the native bridge.
2. Add hardware-independent DMX domain primitives and tests.
3. Implement virtual multi-universe output and diagnostics.
4. Define driver capability and scheduler contracts.
5. Implement Art-Net and sACN with packet-level tests.
6. Audit GDTF parser choices and create a fixture corpus.
7. Add USB adapters one transport family at a time.
8. Validate a complete first-release workflow before broadening features.

## Audit boundary
This is a remote repository audit. It does not establish that Node, Rust, Tauri system dependencies or physical DMX hardware are installed locally.
