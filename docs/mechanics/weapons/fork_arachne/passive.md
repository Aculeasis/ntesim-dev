# Eternal Waltz — passive

- Native identity: `weapon:fork_Arachne`.
- Responsibility: this card owns the item's combat passive behavior in the frozen Global package.
- Weapon Quality: `EItemQuality::ITEM_QUALITY_ORANGE`; Group: `ECharacterGroupType::CHARACTER_GROUP_TYPE_FIVE`.

## Base stats and scaling

The equipped Arc adds its level's `Fork_rank52_3_lv*` ATK and the selected
terminal `fork_Arachne_rank5_stage*` ATK to character base ATK. The terminal
breakthrough also adds `HPMaxUp` to the character's HP-percent zone. The bindings
come from `DT_ForkItemData`, `DT_ForkUpgradeData`, `DT_ForkBreakthroughData` and
`DT_ForkModifyData`. Level 1 at stage 0 grants 28 ATK and 16.50% HP.

| Breakthrough | Level cap | Level ATK at cap | Breakthrough ATK | Total Arc ATK at cap | HPMaxUp |
|---|---:|---:|---:|---:|---:|
| 0 | 20 | 96 | 0 | 96 | 16.50% |
| 1 | 30 | 132 | 18 | 150 | 20.62% |
| 2 | 40 | 168 | 36 | 204 | 24.75% |
| 3 | 50 | 204 | 55 | 259 | 28.87% |
| 4 | 60 | 240 | 74 | 314 | 33.00% |
| 5 | 70 | 276 | 93 | 369 | 37.12% |
| 6 | 80 | 312 | 112 | 424 | 41.25% |

## Refinement scaling

**Passive Name**: Arachne

> Increases Max HP by <lv>{0}</>. Increases Mental DMG dealt by <lv>{1}</> for <lv>{2}</>s after the wearer casts an Ultimate.

Parameters across refinement ranks T1 to T5 from `DT_ForkUpgradeStarDataTable` and `CT_ForkBuff`:

| Rank | `buff_Arachne_Hp` | `buff_Arachne_Up` | `buff_Arachne_CD` (seconds) |
|---|---|---|---|
| T1 | 20.00% | 10.00% | 10 |
| T2 | 23.00% | 12.00% | 10 |
| T3 | 26.00% | 14.00% | 10 |
| T4 | 29.00% | 16.00% | 10 |
| T5 | 32.00% | 18.00% | 10 |

## Activation and trigger mechanics

The decoded `Buff_Fork_Arachne_Lv1` through `Buff_Fork_Arachne_Lv5` defaults each
add `HPMaxUp` and apply `Buff_Fork_Arachne_Effect` to the wearer on
`BUFF_EVENT_Q_SKILL_BEGIN`. Each tier buff removes the timed effect from the
wearer on `BUFF_EVENT_FINISH`. The timed effect adds
`DamageUpPsychicallyBase`, reads its duration from `CT_ForkBuff:buff_Arachne_CD`,
and aggregates by target with a one-stack cap. The combat dossier indexes
these six effects in `effect_parameters.jsonl`. The decoded
`Cau_Fork_Arachne_HP` and `Cau_Fork_Arachne_UP` magnitude functions reference
the five equipped tier classes and evaluate their respective curve rows.

`weapons.eternal_waltz_v1` adds the permanent Max HP percentage once against
character base HP during build compilation. Successful Ultimate admission
grants the wearer the 10-second additive Mental bonus before same-time hits.
Recasting refreshes one instance. Switching preserves its world-time deadline,
and expiry precedes equal-time hits. The bonus applies to ordinary
Mental packets. Psyche and Nova follow their separate damage policies.
Integer HP settlement and the exact callback, refresh, and expiry timing are
simulator hypotheses. Equipment stays fixed during a run. Native dispatch of
`BUFF_EVENT_FINISH` and its relationship to defeat remain unverified.

The [continuing script](../../../../examples/eternal-waltz-mental-cycles.nte)
funds two paid A0 Fadia initial Bursts from zero energy through real Normal
chains and switches to Mint between cycles. Rust checks all refinements with
static base/final HP10000 and additional general bonus25%. Fadia's native B4
membership adds10% of base HP once, so live MaxHP is11000. Level8 initial Burst
coefficients .067 + 4*.021 + .108 sum to .259, giving
**3846.15/3903.13/3960.11/4017.09/4074.07**
noncritical damage per activation. The general and Mental bonuses add; DEF1080
does not mitigate these Mental packets. Guaranteed critical checks multiply
each exact packet by1.5 before rounding. Ordinary Psyche packets and Mint's
attacks remain equal to a passive-free control. Both windows expire and the
240 total energy spent is retained, without replenishing or resetting state.
Native source compilation, WASM and actual Worker compare complete reports,
aggregation and replay at T1..T5. Existing tests retain exact expiry, refresh,
failed admission and cross-element cases. The fixture uses the native finite
owner clock and ordinary Burst branch, spends120 energy each time and exits
Lilith before its follow-ups. Other owner branches retain their independent
Fadia checks; this fixture does not establish frame-measured gameplay timing.

## Independent calculation

At level 80 and stage 6, a wearer with 600 character base ATK and 10,000
character base HP has 1,024 combined base ATK. With no other HP modifiers, T1
gives 16,125 Max HP from 41.25% secondary HP plus 20% passive HP. The temporary
10% Mental bonus joins the ordinary additive damage bonus during the window.
