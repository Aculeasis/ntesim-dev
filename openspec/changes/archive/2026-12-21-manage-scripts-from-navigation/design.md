# Design

## Context

The local workspace needs a current source even with an empty library. A shared draft can overlay either a team preview or a saved script.

## Goals / Non-Goals

Limit changes to Studio navigation, the local draft hook and browser checks. Rust, CLI, WASM, Workers and storage formats stay unchanged.

## Decisions

Anchor a nonmodal panel beside Team list to keep navigation accessible. Keep the existing modal confirmation for deletion so Cancel receives focus. Group row actions behind one button to leave space for long names.

Clear scripts in a single draft update. Preserve a preview or restore the active script’s bundled preset with the default team as fallback. A blank saved draft would immediately repopulate the list. Reuse normal revision checks and autosave so other browser data survives.

## Risks / Trade-offs

Clearing includes the open local draft. State that scope in the confirmation and keep the action separate from per-row commands. Preserve temporary edits by leaving the shared overlay untouched.
