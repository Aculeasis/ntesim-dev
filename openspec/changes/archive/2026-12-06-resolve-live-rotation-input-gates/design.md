# Design

## Context

The source runner already recomputes owner input deadlines after causal events. Its lookahead only sees the next action in straight-line code or an already counted repeat. The live interpreter owns lexical scope, instruction budgets and the actual selection of actions.

## Goals / Non-Goals

Resolve guards that choose an immediate input at the earliest supported gate for the selected action. Retain the current Rust, CLI, WASM and Worker interfaces, source ranges, explicit windows and replay execution. Team list sources and catalog are outside the edit scope.

## Decisions

1. Retain the direct-action fast path. For a live `if` or `while` with an immediate action path, inspect the reachable next actions and the ordinary completion fallback. Scan only pure control before that first action. An explicit wait, state write or observation-only block ends lookahead. Use the existing lexical scopes and expression evaluator for short-circuit predicates with a bounded preview.
2. Advance only through actual queued events and candidate owner gates. Before the first eligible gate, settle causal work and reproject upon events. At an eligible gate select from the current state and yield only if that specific input can start. Recheck after further actual events or gates when the chosen input is still locked. Treat cinematic release as part of every deadline. Completion is the fallback for a branch with no resolvable immediate action. Let the actual interpreter report errors and execute the chosen branch.
3. Keep preview separate from authored instruction budgets, command receipts, RNG and combat mutations. Reuse the normal input and native replay paths for commits. Share the same behavior across native, WASM and Worker. Test a guard that changes after a settled contact and equivalent guarded and straight-line rotations.

## Risks / Trade-offs

An earlier guard may see a different cooldown, resource or buff. Regressions must distinguish intentional differences in reached inputs from damage, timing and transport defects. Record known Team list failures without editing the scripts. Compare the same 1,000-trial WASM workload before and after the change and report mechanics changes alongside elapsed CPU-facing execution time.
