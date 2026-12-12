# Design

## Context

Review oversized files, dense directories, complex functions and scattered state machines throughout the project. Starting points include `simulation/runtime/execution.rs` under content, research trial collection, `web/src/app/App.tsx`, `tools/browser_acceptance.mjs` and `tools/checkpoint.py`. The cost is the unrelated behavior a reader must reconstruct to change one path.

## Goals / Non-Goals

Make each change of state and each reason to edit a module discoverable from a small entry point. Include production, tests, tooling and UI. Preserve externally visible behavior. Keep the existing scheduler, RNG, clock domains, transport protocols and execution limits.

## Decisions

Inventory module and function spans, branching, nesting, shared writes, imports, number of independent callers, directory fanout and recent co-edits. Rank within each language and area. Inspect mixed responsibilities even in small files and behavior spread across many tiny wrappers. For each large or complex candidate, name independent reasons to change it, entry points, state it can mutate and the smallest boundary that would let one reason change independently. Document cohesive exceptions such as generated tables. Size informs review and supplies no target.

Decompose files and directories along those responsibilities. Extract decisions with named inputs and outcomes, group state with its invariants, simplify nested control flow and remove mirrored flags where reachable states allow it. Keep orchestration and error precedence visible. Move existing consumers to the real owner. Splitting a file into numbered parts, moving a giant method behind a facade or distributing unrestricted mutable access fails this test.

For each stateful workflow trace trigger, precondition, authoritative state, mutation, queued effects, publication and terminal paths. Include interrupted and resumed execution. For instance, parked actions, pending energy waits and unqueued waits span `execution.rs`, `program.rs`, `time.rs` and `stopping.rs`. Encapsulate their transitions and accounting together. Separate report assembly and observation from advancing the scheduler. Apply this analysis independently to research aggregation, Worker partitioning and restoration, UI session lifetime and tooling. Keep legitimate provisional state and independently scoped clocks. Do not impose a universal state machine.

For tests split by the behavior under test, keep fixture ownership clear and preserve test discovery. Group related modules where the directory obscures the owner. Maintain navigation, affected guides and focused commands with each move.

## Risks / Trade-offs

Extracting a predicate may reorder fallible reads. Capturing a context may prolong a borrow or retain a stale session. Compare transitions and side effects at each branch, especially equal-time delivery, cancellation, failure, cleanup and repeated starts.

## Migration Plan

Use `docs/architecture-audit/README.md` and `docs/architecture-audit/scope.md` from the repository root. Start from the current tree. No prerequisite or prior audit receipt is required. The selected `tasks.md` owns progress across contexts. Examples are probes. Discover, implement and verify every applicable family within this change.

Refactor one workflow or responsibility cluster at a time. Compare valid and failing paths on the same inputs before starting the next. Revert only an unsafe extraction. Repeat the inventory and demonstrate a reduced set of unrelated dependencies or writers for each migrated cluster.

**Luna assignment** — Start the latest available Luna with `fork_turns="none"` and `reasoning_effort="xhigh"`. Rank files, functions and directories in disjoint areas. Trace every writer and early exit of each candidate. Which distinct edits share state accidentally, and which large units are cohesive? Include paths omitted by size ranking. Return bounded path and symbol evidence, missed consumers and a counterexample. Research only. The primary agent decides, edits and runs checks.
