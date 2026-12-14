# Design

## Context

Party inspection and execution share Rust build projection. Studio also reads the authored additions back into its build editor.

## Goals / Non-Goals

Keep one level per script. Account progression, training costs and separate editor panels are out of scope.

## Decisions

- Keep an optional integer through compilation and WASM. The existing Worker carries the script. Settings uses the Rust edit path so blank input removes a key without collapsing zero.
- Select a cumulative typed row from the client modifier table. Merge exact additions before HP and DEF rounding and initial resource selection. Attribute the contribution to Puka separately so editing a character cannot copy training into the script.

## Risks / Trade-offs

Users may already include training in manual stats. Document that overlap and keep existing scripts unchanged when the option is absent.
