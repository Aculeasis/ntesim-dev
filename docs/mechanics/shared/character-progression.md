# Character progression

`character-stats REQUEST.json` reports base, growth and breakthrough HP,
ATK and DEF, plus Ultimate Energy capacity. The
[typed character definitions](../../../crates/data/src/constants/character/definitions.rs)
supply those base inputs, element and weapon group. Default Crit Rate is 5%,
additional Crit DMG is 50%, and Charge and Break efficiency are both 100%.
Equipment and live buffs apply through [damage and stat zones](damage-and-stat-zones.md).

For purchased and effective talent levels see [action projection](native-action-projection.md). For individual effects see the [character index](../characters/README.md).

## Request and scope

The [example request](../../../examples/character-constants.json) uses schema
1, content ID `ntesim-current`, a canonical `character:NATIVE_ID` and integer
level and breakthrough. The service rejects unsupported identities, unknown
fields and invalid values. Its `character-constants-v1` report retains each
calculation term and input fingerprints for replay.

This service projects static stats. Combat adapters own skill, passive and
awakening behavior. A valid stat projection alone leaves build legality and
whether the build can be acquired in game unverified.

## Exact growth rule

For base stat `B`, level `L` and breakthrough stage `S`:

```text
HP/DEF growth = round_positive(B * 8 * (L - 1) / 100)
ATK growth    = round_positive(B * 5 * (L - 1) / 100)
HP/DEF bonus  = round_positive(B * 8 * S / 10)
ATK bonus     = round_positive(B * 5 * S / 10)
total         = B + growth + bonus
```

Round growth and bonus separately to the nearest integer, with positive
halves rounded up. Only the selected stage's breakthrough bonus applies.
The [level caps](../../../crates/data/src/constants/character/progression.rs)
for stages 0–6 are `20, 30, 40, 50, 60, 70, 80`. Level must be at least
1 and at most the selected cap. Stage 0 contributes zero breakthrough bonus.
Talent progression uses the same caps.

## Character passives

Each ordinary character passive is automatically purchased when the build
meets its breakthrough requirement. Its own combat activation conditions
still apply. Build declarations carry no separate purchase state.
