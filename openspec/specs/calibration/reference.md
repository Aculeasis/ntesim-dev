# Independent formula controls

The public `verify-tabular` operation is retired. Independent direct-hit controls live in the [core combat tests](../../../crates/core/src/combat/tests.rs), beside the evaluated arithmetic. See [requirements](spec.md).

## Arithmetic and applicability

These controls compare raw damage before rounding for supplied physical packets, including guaranteed critical results where independently calculated. They do not include owner passives, a timeline or captured game hits. Expected numbers must remain authored independently of production evaluation.


## Evidence limits

The controls allow `1e-10` percent for binary floating-point evaluation. For example, `1151 × 2.014725 × 1.542 × 1.1 × 0.5 × 0.8 = 1573.360161318`. Multiplying by `1.94` gives `3052.31871295692` on crit. The flat-ATK case gives `(1200 × 1.5 + 100) × 1.3 × 0.5 × 0.8 = 988`, or `1976` on crit. With 30% DEF shred the independent example gives `1000 × 1080 / (1080 + 756) = 10000/17`. Positive resistance yields `2000 × 2 × 1.2 × .5 × .8 = 1920` (critical `3840`). The selected negative-resistance curve gives `500 × 7/6 = 1750/3`.

Arithmetic agreement establishes neither action timing nor kit or team DPS. See the [calculator evidence](../../../docs/DRIVE_CALCULATOR_RESEARCH.md) and [resistance model](../../../docs/mechanics/shared/damage-and-stat-zones.md#resistance), including the unresolved external calculator conflict.
