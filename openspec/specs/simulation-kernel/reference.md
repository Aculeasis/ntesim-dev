# Event and clock kernel

[Kernel requirements](spec.md) cover clock scheduling and resource settlement. Content owners define game clock bindings and death policies.

The [scheduler](../../../crates/core/src/kernel/scheduler/mod.rs) represents time in integer microseconds. Measurement precision depends on the source. Every clock has an explicit nonnegative rate expressed in millionths; rate zero pauses future local deadlines. Fractional local phase is retained across advances and rate changes. No FPS, hitstop duration, clock binding or animation multiplier is inferred from asset coordinates.

Each clock owns a deadline heap. Global monotonically assigned event IDs order events at equal real timestamps, including different clocks and local deadlines that round to the same real tick. A delivered event can schedule an immediate causal child; earlier queued events keep their order. Future, canceled and unknown events cannot be cited as delivered causes.

`pop_before(horizon)` advances all clocks to the earliest eligible event, or to the explicit horizon if none is due. Backward horizons fail. Cancellation removes pending eligibility without emitting an event. Rates can change while tasks retain their local deadlines. Checked arithmetic rejects overflow before partial time advancement. There is no ambient system time, sleep or IO in the kernel.

`clock_readings()` returns all clock rates, integer local readings and retained fractional phases without mutation. Fraction denominators are 1,000,000; overflow fails instead of truncating. Synthetic [state observations](../state-observations/reference.md) bind these readings to current actor/resource/target/RNG state in a causal effect trace.

`schedule_batch_after` enqueues a same-clock, same-deadline batch with contiguous IDs after checking the clock, delivered cause, deadline and ID capacity. Even empty batches validate references. Errors preserve IDs, tasks and clocks. Synthetic actor invocation schedules leaf effects atomically with admission and costs. See the [timeline compiler](../synthetic-rotations/reference.md).

## Resource and health settlement

Pools store exact integer quanta with explicit capacity and initial value. The caller supplies the unit/quantization rule; no NTE rounding rule is asserted. Grants report both applied and excess amounts. Resource spending rejects shortages atomically. Capacity reductions return the amount removed instead of silently losing it.

Health settlement receives damage after a separately validated formula. Shields have explicit source IDs and a caller-selected absorption order. Oldest/newest policies are technical options for tests, not confirmed NTE stacking rules. Damage reports per-shield absorption, HP loss, overkill and death separately. Healing reports applied/excess amounts and cannot implicitly revive a dead recipient. Revival and event cancellation on death need independent policies and are not implemented by this primitive.

[Action admission](../../../docs/mechanics/shared/action-admission.md) checks local recovery and cooldowns and spends across pools atomically. Later effects settle individually. See [exact arithmetic](../../../docs/mechanics/shared/exact-scaling-arithmetic.md) and the [DPS relevance policy](../product-scope/reference.md#dps-relevance-and-modeling-boundary).
