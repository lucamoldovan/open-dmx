# Open DMX — Frontend UX Design

**Status:** Accepted direction; implementation in progress  
**Last updated:** 2026-12-18

## Decision: Hybrid console shell (D-015)

The application uses a hybrid layout:
- A compact global top bar for application identity, current project context, native-core health, output state and version.
- A persistent left workspace rail for Overview, Setup, Control, Show Builder and Touch.
- A large, flexible workspace canvas for the active task.
- Workspace navigation must not stop or reset the lighting engine.
- Output health remains visible globally; detailed output configuration and telemetry live in Overview until a dedicated output/settings workspace is warranted.

## Visual language

- Dark charcoal surfaces with restrained blue/steel accents.
- Thin separators and compact panels rather than generic rounded dashboard cards.
- Inter for interface text and DM Mono for technical values, labels and telemetry.
- Green indicates healthy/active, amber indicates caution, red indicates faults.
- Dense but legible layouts; responsive panel/grid behavior without forcing a four-universe assumption.
- Original Open DMX identity and assets. Daslight is a functional workflow reference, not a source for copied branding or artwork.

## Navigation and honesty

- Only implemented workspaces are interactive.
- Planned workspaces may be visible but must be disabled and clearly identified as unavailable; they must not simulate functionality.
- Current implemented frontend surface remains Overview and its virtual/network output controls and diagnostics.
- Setup, Control, Show Builder and Touch are navigation placeholders until their end-to-end workflows exist.

## Interaction constraints

- The React layer may poll display-only diagnostics and issue user commands.
- JavaScript timers must never schedule DMX output or define frame cadence.
- Live network output retains explicit operator acknowledgement and visible active state.
- Output start/stop and test-frame actions must remain explicit.
- Do not label scheduler submissions as proof of physical delivery or hardware interoperability.

## First implementation slice

The first frontend increment applies the hybrid shell to the existing Overview/output vertical slice. It does not claim fixture setup, fixture programming, show building, Touch, project file dialogs, or native desktop runtime validation.
