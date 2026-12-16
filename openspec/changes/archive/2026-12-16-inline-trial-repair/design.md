## Context

The editor overlays a native textarea on highlighted source. The run can publish a completed prefix before a failure, switching the view to Results.

## Goals / Non-Goals

Keep one editable draft and one canonical execution. Retain the existing Rust rules, WASM transport and report formats.

## Decisions

- Use the existing editor highlight and an inline diagnostic that can be dismissed for editing. A second source viewer would separate the error from the edit again.
- Require exact source identity for location and repair. Match the native rejected swap and adjacent standalone commands before offering a deletion. Retain manual editing for ambiguous commands.
- Use the Worker sample path on the compiled draft with the original seed. Keep verification separate from the batch so it cannot change statistics, history or exported reports.
- Keep a compact outcome and access to the diagnostic on other tabs and after edits. Preserve ordinary compile diagnostics and unlocated Worker errors.

## Risks / Trade-offs

Wrapped lines and mobile folding affect positioning. Check both in a browser. A later edit can invalidate a pending retry, so bind its result to the tested draft.

Compiler feedback opens on navigation so typing stays uninterrupted. A transposition hint requires a unique successful compilation through the existing WASM client. Unlocated Worker errors use the regular Run path after controller teardown.
