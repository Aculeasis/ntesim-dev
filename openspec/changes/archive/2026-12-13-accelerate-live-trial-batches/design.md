# Design

## Context

Prepared Studio runs execute a detailed first sample and compact later trials. The four-Worker controller spends most of its time in three compute Workers, while the fourth compiles the program and commits observations. In the slow team sample, RNG can change damage without changing the course of combat. Other scripts branch on stochastic effects or target HP.

## Goals / Non-Goals

Reduce elapsed time on four cores and avoid temporary allocations. Keep identical samples and aggregates for every seed, ordered failure and stop behavior, exact arithmetic, and full single-seed execution for diagnostics and replay. No approximation, saved timelines, cross-run state, extra threads or new script switches.

## Decisions

1. Group only adjacent compact trials requested together. Evaluate the live interpreter and scheduler in lockstep for equal state. Keep varying values in separate lanes. Each RNG draw uses the original stream and bound at the hit that needs it. The same causal rules govern each lane. Sharing is local to this group and starts from fresh state.
2. Keep a conservative eligibility boundary for owner and gear dependencies. Reject shared execution on any unproven dependency, differing connection or HP threshold, incompatible random stream or incomplete execution. Discard speculative results and execute individually from the original seeds in order. Never infer eligibility from equal sample counts or use a team's name as a key.
3. Reuse checked receipt accumulation and ordinary collection. Preserve offset zero and detailed replay. Bound memory by the existing chunk sizes. Use the same Rust grouping operation in the native throughput driver and the WASM adapter. Keep scalar checks as the reference.
4. Measure Worker transport, first delivery and scheduling independently. Keep the configured pool size and the bounded ordered commit queue. Changes to assignment must preserve cancellation, earliest failure and the first one-trial update. The primary also computes chunks and receives the detailed first seed. Send engine bytes only until the Worker confirms initialization. No UI contract changes.
5. Calculate each lane's damage at the current hit. Keep the current event's amounts only, so Hexed can read its parent and Blackbird can accumulate applied HP under the original per-generation filters. Share Exe control only for single targets. Use the monotone damage ledger to prove all remaining HP stays above the active thresholds.
6. Profile independent execution too. Avoid cloning paused events for ownership checks, redundant status data on refresh and whole switch state for successful compact support dispatch. Keep ordinary skips read-only and preserve the detailed rollback path. Borrow ability and packet identifiers during live readiness and input recovery queries, using the same owner selector for submission. Silent Garden's random branch prevents grouping only when the ARC is actually activated.
7. Keep the first full report immediately available to exports. Create the interactive playback model and seed picker on the first visit to Replay for each run. Deliver a chart selection to the mounted model and keep the view mounted on subsequent tab changes. Measure the first visit cost separately from Run.

## Risks / Trade-offs

Future effects may consume variable state. Make the review boundary explicit, guard unsupported cases and test both equivalence and fallback. Group overhead may lose on divergent inputs. Compare those separately. Use the production controller for paired four-core timings and isolated measurements to explain changes.
