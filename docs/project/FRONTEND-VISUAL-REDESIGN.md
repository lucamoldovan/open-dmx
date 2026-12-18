# Open DMX — Frontend Visual Redesign

**Status:** Approved direction / implementation in progress  
**Updated:** 2026-12-18

## Objective

Move the first frontend away from a generic SaaS/admin dashboard and toward a restrained, practical desktop lighting console. Daslight 5 is a workflow and information-layout reference; Open DMX must retain original branding, implementation and visual assets.

## Reference analysis

The reviewed Daslight 5 screenshots and product documentation show:
- A compact application toolbar with project and show-level controls.
- Persistent mode navigation for Setup, Control and Touch.
- Dense, aligned work areas rather than oversized dashboard cards.
- Scene/category tabs and compact control columns.
- A contextual inspector/control panel beside the active work area.
- A lower region for fixture selection, faders, mixer controls or timeline depending on workspace.
- Color used primarily to identify scenes, groups and active states, not as decorative gradients.

The current Open DMX shell is only an early Overview/output vertical slice. It is not yet structurally close to the full Daslight 5 Control workspace: it has no fixture groups, scene banks, programmer, live mixer, fader area, or timeline. Those must be implemented as real workflows before claiming layout parity.

## Accepted visual direction

- Keep the hybrid application structure: compact top toolbar, persistent left workspace navigation, flexible work area.
- Use neutral charcoal/graphite surfaces, subtle borders and restrained steel-blue focus/selection states.
- Avoid purple as a brand/accent color.
- Avoid gradients, oversized rounded cards, decorative glow, unnecessary badges, excessive uppercase micro-labels and empty dashboard metrics.
- Prefer compact rows, tables, tabs, aligned controls, clear separators and contextual side panels.
- Use color only where it carries operational meaning (active, warning, fault, fixture/scene identity).
- Prefer system UI fonts and monospace only for technical values; do not require a remote font download for the application to render correctly.
- Preserve readability and resizable layouts at normal desktop resolutions.

## Current implementation slice

The redesigned Overview keeps the real existing Rust-backed output controls:
- Virtual, Art-Net and sACN selection.
- Explicit network-output acknowledgement.
- Protocol mapping configuration.
- Start, stop and test-frame actions.
- Live scheduler/output diagnostics and per-universe errors.

It uses a compact output configuration area and a narrow live monitor instead of dashboard cards. It does not claim fixture control, patching, GDTF file selection, scenes, playback, effects, live mixer or Touch implementation.

## Functional and technical constraints

- React is a command/control and display layer only.
- Rust owns DMX scheduling and output timing; frontend timers may refresh display-only diagnostics only.
- Workspace navigation must not stop or reset playback/output.
- Unimplemented workspaces remain disabled rather than simulated.
- Scheduler submission counters must not be presented as proof of physical light output.
- Keep the UI compatible with dynamic universe collections; do not assume four universes.

## Reference sources

- Daslight 5 official feature overview: https://www.daslight.com/en/daslight5
- Daslight 5 manual, layout and workspace overview: https://dl.cqiled.com/docs/daslight5/daslight_5_manual_en.pdf


## Follow-up polish
- Added consistent hover, pressed, focus-visible and reduced-motion behavior.
- Improved numeric telemetry readability and preserved wide diagnostic tables with horizontal overflow rather than compressing technical values.
- At narrower windows, the output monitor moves below the configuration area and becomes a compact two-column readout.
- This remains an Overview/output interface pass. It does not simulate the not-yet-implemented Setup or Control workflows.
