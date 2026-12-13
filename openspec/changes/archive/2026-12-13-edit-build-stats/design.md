## Context

Inspection already supplies exact additive totals and projected stats. The dialog currently displays only the source snapshot.

## Goals / Non-Goals

Keep changes local until Apply. Preserve the native CLI, Worker, combat projection and DSL grammar.

## Decisions

- Require the complete canonical additive map on WASM build edits. Compare it with Rust inspection and use token edits for the selected actor so unrelated source and comments survive. Keep exact ratios through percentage formatting and parsing to avoid rounding other keys when editing one field.
- Share form validation and serialization between preview and Apply. Inspect a temporary edited script on tab entry. This avoids simulation and repeated work on keystrokes.
- Compare displayed quantities directly for counts, rates and full multipliers. Compare one plus the value for additive bonuses. Use the original build as the stable baseline across repeated previews. These are individual stat changes, independent of DPS.

## Risks / Trade-offs

- Partial cap typing could prematurely lower levels. Clamp on valid cap input and retain loaded values.
- Hidden neutral rows could mask losses. Keep a row when either snapshot is non-neutral and distinguish zero from an absent input.

## Migration Plan

Update the WASM bundle and Studio together. Existing saved scripts need no migration.
