# Design

## Context

The stage steps through ordered trace, hit and boundary entries. A frame commits atomically. Individual trace entries have no private intermediate actor state.

## Goals / Non-Goals

Preserve stage controls, stepping and rotation lanes. Inspect the selected frame alongside a copyable event. Keep exact transport and comparison arithmetic. Avoid new simulation rules or public actions.

## Decisions

- Record actor-wide attributes with the engine's live modifier resolution and expose missing owner counters through their existing query bindings. Keep packet-only outcomes in the event inspector.
- Use the selected event's recorded boundary for state inspection. Leave the playback cursor and native event ordering untouched. Use native clock bases for countdowns.
- Follow recorded hit and command links into the executed script, keeping source independent of edits to the draft. Reuse Studio panels, buttons, colors and responsive layout.
- Keep the failure diagnostic and a direct failure download. Remove technical sample preparation, verification and raw build views from the interface.

## Risks / Trade-offs

Sparse deltas keep repeated observations small. Exercise initial, selected and final state, time ties, changing selections and missing source locations. Long effects lists can grow the page. Only the virtualized event list needs a nested vertical scroll.
