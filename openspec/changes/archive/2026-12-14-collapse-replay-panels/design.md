# Design

## Context

The four Replay panels share one clock. Rendering the actor cards and combat state requires reconstructing native frame data. The log, timeline and player only need the cursor.

## Goals / Non-Goals

Allow independent visibility, preserve expanded layout and avoid rendering hidden content. Keep simulation, native, WASM and Worker contracts unchanged.

## Decisions

- Keep the floating player and sample messages outside collapsible content. Position each keyboard-accessible toggle in existing corner space and keep it mounted while its content unmounts.
- Keep visibility in browser storage under independent stable keys, separate from saved scripts. Use in-memory state when access fails.
- Resolve the cursor independently of the detailed snapshot. Share one lazy snapshot per cursor among visible consumers and retain the event limit for equal-time steps.

## Risks / Trade-offs

Unmounting releases observers and DOM, including transient popovers. Keep user selections such as log filters outside expensive rendering. Check that the corner controls clear existing buttons on narrow screens.
