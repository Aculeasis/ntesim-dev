# Design

## Context

The failure reported at `49f1a8b` reproduced at `2fb598b` with the shared
`crates/research/tests/fixtures/source-mean-overflow.nte` and
`source-mean-overflow.json` inputs. Run `batch-script` with those files, then
`compare-scripts` with the same script on both sides and the same request.
Before the fix, all six seeds qualified, mean damage was `166/1` and mean DPS
was null, yet the batch exited 0. The comparison blamed subtraction overflow
even though each per-seed delta was zero.

Averaging Python `Fraction(r["total_damage_exact"]) * 1000000 / r["relative_elapsed_us"]`
over the six execution reports gives
`4518586212788469817460593129008216100000/424584869844506678693579097877697342037`.
Both terms exceed `u128`. The checked sum first overflows at seed 46.

## Goals / Non-Goals

Keep bounded exact arithmetic and the mean of per-run rates. Preserve the wire
types, run eligibility, synthetic policy, search ranking and `batch-game-built`.

## Decisions

Only aggregate when the retained eligible count equals the requested seed
count. This preserves budget diagnostics and prevents averaging prefixes.
Compute each mean independently so a failed operand, sum or final division
leaves the other mean intact. Record the first failure for each metric with
its stage and the seed where applicable. Completion requires both results.

In `source/compare.rs`, pair eligible rows and check coverage across all
requested pairs before subtracting means. Determine each delta from its own
operands, preserving other deltas after a failure. The first comparison error
identifies a missing operand or a failed signed subtraction. Arm reports retain
the underlying arithmetic diagnostics.

CLI dispatch already uses completion for exit status. WASM exports the same
comparison object and `report_json`. Studio renders absent ratios as unavailable.

## Risks / Trade-offs

The self-comparison must preserve the zero damage delta and all paired rows.
A separate regression with complete arms exercises actual delta overflow.
Search keeps its separate coverage and success flags. The change affects
research aggregation after combat, leaving simulation and Studio sampling
unchanged.

## Migration Plan

Land the focused change and its checks together. No data migration is required.
