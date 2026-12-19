# Action admission on a local clock

The `action` module provides an in-memory admission gate on one explicit local clock. It checks recovery, per-action cooldown and resource affordability atomically. It does not assert an NTE cooldown clock, duration, cost, resource scope or cancellation rule.

## Preconditions

Construction requires the clock ID, initial local time, initial recovery deadline, and a nonempty named action registry. Every action explicitly supplies `recovery_us`, `cooldown_us`, a `costs` map and `ready_at_us`. Costs refer to caller-selected pool IDs and integer quanta. An empty costs map or zero durations mean explicitly free/instant behavior; fields cannot be omitted to imply those values. Empty action/pool names are rejected.

`start(action, clock, local_time, pools)` first checks the matching clock, existing action, nondecreasing admitted local time, recovery deadline and action's ready deadline. Equality with a deadline permits admission. It checks both new deadlines for overflow and verifies every referenced resource before charging any pool. Unknown resources remain errors even when their declared cost is zero.

## Settlement and cooldowns

On success, all costs settle together; the actor's recovery deadline becomes `local_time + recovery_us`, only the chosen action's ready deadline becomes `local_time + cooldown_us`, and the last admitted time advances. The receipt records the action/clock/time, both deadlines and each paid cost. On any error, the entire gate and all pools remain byte-for-byte equivalent to their prior state. Errors do not wait, refill resources or advance the gate's last admitted time.

The caller supplies a reading from the bound scheduler clock. Pauses and rate changes affect when that local reading reaches a deadline; real elapsed time alone cannot expire a paused local cooldown. The gate does not advance clocks or read ambient time. One gate's recovery blocks all its actions; action cooldowns remain independent. Gates can explicitly share pools by naming the same pool, or use different pool IDs. No scope is inferred.

This initial technical policy starts recovery/cooldown on admission and binds both to one clock. Independent cooldown/recovery clocks, charges, cooldown reset/reduction, on/off-field requirements, forms, switches, counters, death, interrupts, cancellation/refunds and game action effects require further explicit contracts/evidence. An admitted action is not proof that subsequent effects or a game rotation are legal.
