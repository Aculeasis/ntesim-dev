## Context

The source can contain exact non-round levels. A replay may have equal-time events. Browsing the team catalog should not create named copies.

## Goals / Non-Goals

Preserve source identity, causality and existing work. Avoid changing combat or report data.

## Decisions

- Query weapon choices from Rust via WASM when the picker opens. Reuse action preflight to detect an actor’s arc input and filter by weapon group and supported activation in one pass. Compiling a candidate for each option blocked the browser for hundreds of milliseconds. Validate the final edited source before replacing the draft. Keep manual level input and ten-level steppers, legal caps and illustrated keyboard-accessible lists.
- Anchor a small dismissible action list to the group. Reuse the lane allocator with an optional row limit and keep zoom and filters independent.
- Preserve the active preset across reload while excluding untouched previews from the named list. Promote on edit or explicit save. Recognize old unmodified catalog entries by exact preset identity, source and default name. Preserve custom or unknown sources.

## Risks / Trade-offs

Protect deliberate duplicates and imports, including identical source. Verify narrow layouts, focus, exact event seeks and script restoration in Chromium.
