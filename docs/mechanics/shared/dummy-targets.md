# Anonymous stationary dummy targets

All eligible dummies are stationary and in range. The action determines which dummies qualify and how many receive a hit. For owner-specific targeting see the [character index](../characters/README.md).

## Explicit target inputs

Declare each [target](../../NTE_DSL.md#targets) with HP, common resistance and either DEF or a level. For example, this boss has 1080 DEF and control immunity.

```nte
target lvl=80 hp=100000000 resist%=0.2 boss=true;
```

In `DT_MonsterPackData`, `DamageResistPsychicallyBase` sets Mental resistance independently of Normal and Psyche resistance.

The standard dummy uses `600 + 6 × target level` DEF. Training dummies at levels 50, 60, 70 and 80 have 900, 960, 1020 and 1080 base DEF with no percentage or flat adjustments. Applying that progression at other levels is a modeling assumption. Use `def` to override it.

`boss` is an explicit eligibility assumption for character/gear effects. It never resolves an enemy identity. Multiple target declarations create multiple dummies; all are in range, subject only to each owner's recipient cap/distribution rule. Coordinates do not participate in this model: `pos` and structured `position_mm` inputs reject, and the UI displays no position map. Target level remains an explicit mechanic input, including Zero's level-gated execute condition. There are no concrete enemy catalogs, native profile or pack lookups, spawn/level arrays, enemy forms, enemy skills, scripted boss phases or automatic target presets. `type` and `pack` fields reject, including in legacy imported requests.

## Recipient caps

Damage boxes default to ten targets, even when they specify a radius. A local `MaxCount` overrides that limit. Spheres have separate limits.

When a character uses the trace count as a recipient cap, it applies per request. A primary-first request takes the living aim, then living dummies in declaration order. With 13 dummies, cap 10 and aim t12, each request can hit t12 and t0–t8. Native handling of multiple traces on one recipient is unknown.

Keep existing caps. Further distinctions that only affect groups above ten are low priority for typical DPS scenarios. The uncapped Support requests for Akane and Aurelia inherit box limits of ten in the client. Edgar and Daffodil use spheres with a limit of twelve. Exe's second Support spawn has a ten-target box separate from its clone requests. Revisit these cases if a rotation needs that many living targets. Single-target versus area damage still matters with two targets.

## Break and incoming damage

`original_atk` optionally supplies a nonnegative integer initial dummy ATK for
[Haniel's B2 Nova extraction](../characters/haniel/action-damage.md#its-friendship-b2).
There is no default. Reached extraction rejects omission, while explicit zero
is legal and funds no grant. Exact runtime ATK and source-specific transfer/
rollback receipts are reported separately from HP damage. This assumption
never generates attacks or determines an incoming-damage event's amount.

Adler's Temperance can reduce reported live ATK by 20% of the authored original ATK for its status lifetime. This percentage reduction is independent of Haniel's capped extraction ledger.

Declare `break_gauge` and `broken_duration` to enable the [Break state machine](content-break-model.md). `max_break_gauge` defaults to the initial gauge. Omitting the profile supplies no gauge. The incoming gauge multiplier starts at one. Damage-relevant dynamic modifiers must belong to a checked mechanic. The simulator resolves these values without looking up individual enemies.

Explicit incoming-damage/critical/parry assumptions use the shared [incoming settlement contract](incoming-damage-harness.md) and retain their costs, windows and callbacks. They do not simulate an enemy AI or encounter.

## Runtime data policy

Only values consumed by simulation mechanics belong in runtime content. Store them in typed Rust constants with a concrete consumer and independent checks. Raw exports, unused fields and speculative catalogs stay outside Git; JSON is transport/export, not runtime constant storage. The [agent guide](../../../AGENTS.md) and [decision](../../decisions/0009-anonymous-targets-and-typed-content.md) enforce this boundary.
