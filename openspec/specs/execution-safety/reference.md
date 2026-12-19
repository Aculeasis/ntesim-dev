# Execution limits and failure reports

## Execution limits

The [bounded execution requirement](spec.md#requirement-bounded-execution) defines the guaranteed default budgets. [Core limits](../../../crates/core/src/execution/limits.rs) and [compiler limits](../../../crates/content/src/dsl/compiler.rs) apply independently and define the field defaults.

| Field | Scope |
| --- | --- |
| `max_events` | Settled events. Also bounds dummy count at preflight, independently of party and recipient caps. |
| `maxSteps` | Evaluated expression nodes and live operations per trial. Configurable from 1 to 1,000,000. Expression depth is limited to 128. |
| `maxActions` | Yielded actions, waits and commands including implicit switches. Configurable from 1 to 100,000. |
| `max_horizon_us` | Absolute safety ceiling in microseconds, independent of relative duration and pauses. |
| `max_proc_depth` | Nested callbacks; default 4. |
| `max_pool_capacity` | Resource capacity; default 1,000,000,000. |
| `max_active_shields` | Shields per actor; default 32. |

Source failures retain partial reports and located `work_limit`, `action_limit`, `event_limit` or `horizon` diagnostics with the configured limit. Show relative progress separately from the absolute ceiling. [Live script completion](../script-execution/spec.md#requirement-flexible-stop-policy) depends on the selected stop policy.

## Causal ordering

The [execution harness queue](../../../crates/core/src/execution/engine/queue.rs) orders by `(time_us, priority, sequence_id)`. At equal time and priority, the lower u64 sequence runs first. [CausalPriority](../../../crates/core/src/execution/limits.rs) orders phases from `mode_pause` through admission, resource costs, buff updates, hits, reactions, callbacks and settlement to `observation`.

The [synthetic clock scheduler](../simulation-kernel/reference.md) breaks real-time ties by global event ID. [Live script inputs](../script-execution/reference.md#translation) follow already settled same-time work. Advance directly to eligible events and deadlines, recalculating the absolute endpoint at timer-pause transitions.

## Atomicity and replay

The [execution harness](../../../crates/core/src/execution/engine/runtime.rs) checks admission before spending or scheduling. A failed operation or postcondition restores pre-step state and halts with `halt_diagnostic { failed_step_index, time_us, code, message }`. A settled step counts even if its postcondition fails. Event exhaustion leaves the next event unsettled. Replaying the same input must reproduce the committed trace, final state and both hashes.

## State invariants

[Invariant checks](../../../crates/core/src/execution/engine/invariants.rs) run at initialization, after each settled step and at finalization.

- Each pool balances `initial + granted = current + spent + overflow`.
- Actor and target HP stay within bounds. A participant is alive exactly when HP is positive.
- Shield count, remaining HP and maximum proc depth stay within their bounds.
- Unless the party is wiped, the active index identifies a living actor.

A failed postcondition produces `INVARIANT_VIOLATION`. `invariants_passed: true` describes the retained state after rollback. Check `success` and `halt_diagnostic` for execution failure. Initial or final invariant errors propagate without a report.

## CLI execution harness

Core takes explicit clock and input values and uses no filesystem, network, DOM or host clock.

[`execution-stats`](../../../docs/RUNBOOK.md#structured-research-examples) returns the [typed report](../../../crates/core/src/execution/model/receipts.rs) with final state, chronological events, pool audits, counters, `state_sha256` and `trace_sha256`. Even on success, `quality` is `incomplete` and `combat_adapter_complete` and `game_dps_computed` are false.

Requests require schema 1, `content_id="ntesim-current"`, ordered actor identities and initial resources within capacity. Positive costs and grants require named pools. Elemental damage requires a source actor for level-based defense mitigation.

`Pool` handles resource operations. `VitalState` handles healing and shield/HP absorption. Reject duplicate shield identities and overflow in retained counters, including overheal, observation and sequence counts. Propagate serialization errors before hashing state or trace.
