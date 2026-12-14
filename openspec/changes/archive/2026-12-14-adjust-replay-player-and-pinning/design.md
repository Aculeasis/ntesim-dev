# Design

## Context

Replay already has a fixed player, local panel preferences and a per-sample row selection.

## Goals / Non-Goals

Keep both interactions local to Replay. Rust, WASM, workers and report formats stay unchanged.

## Decisions

Reuse the panel preference storage for the left edge, defaulting to the right. Move the same player with CSS to preserve playback. Keep a nullable row selection above the collapsible contents. A null selection follows the inspected frame. Reserve the pressed state and inset border for the pinned row. Apply the same interaction to targets.

## Risks / Trade-offs

Check narrow viewports for overflow and blocked storage for continued interaction. A full-width mobile player can occupy the same space on both sides.
