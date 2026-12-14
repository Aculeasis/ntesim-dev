# Drawn Blade — Crimson Hexblade

`weapon:fork_yaodao` is a Purple group-three Arc with no character
exclusivity. The retired `DT_ForkItemData` row supplies the English item name
and pack bindings.

## Simulator behavior

`weapons.yaodao_v1` and `weapons.yaodao_separate_packet_v1` use the action
gameplay tag `ntesim.trigger.parry_attack` or the explicit
`InputActionRole::ParryAttack` as the trigger. Each connected wearer hit
from such an action emits one Incantation ATK child at the same time and
target, with its own receipt and crit calculation. The runner omits the
child's post-hit callbacks.

## Open questions

Native Parry admission, child timing and multiplicity, and modifier and callback eligibility remain unverified.

## Refinement scaling

> Deals additional Incantation DMG equal to `{0}` of ATK when the wearer triggers a Parry Attack.

`DT_ForkUpgradeStarDataTable` binds one wearer-only `Buff_Fork_yaodao_LvN`
per tier and uses `GE_Fork_yaodao_Skill_Damage` from `CT_ForkBuff`. The
`bIsPercent` flag controls display. Each stored value is an ATK coefficient.

| Tier | ATK coefficient | Display |
| --- | ---: | ---: |
| T1 | 2 | 200% |
| T2 | 2.3 | 230% |
| T3 | 2.6 | 260% |
| T4 | 2.9 | 290% |
| T5 | 3.2 | 320% |

## Base stats and scaling

`DT_ForkUpgradeData` binds levels 1–80 to `Fork_rank4_3` ATK modifiers, and
`DT_ForkBreakthroughData` binds stages 0–6 to `fork_yaodao_rank4` modifiers in
`DT_ForkModifyData`. Level 1 starts at 25 base ATK and 15% ATK.

| Stage | Level cap | Level ATK at cap | Stage ATK | Total base ATK at cap | ATK bonus |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 20 | 88 | 0 | 88 | 15% |
| 1 | 30 | 121 | 18 | 139 | 18.75% |
| 2 | 40 | 154 | 36 | 190 | 22.5% |
| 3 | 50 | 187 | 54 | 241 | 26.25% |
| 4 | 60 | 220 | 72 | 292 | 30% |
| 5 | 70 | 253 | 90 | 343 | 33.75% |
| 6 | 80 | 286 | 109 | 395 | 37.5% |

At level 80, a character with 600 base ATK reaches 995 combined base ATK.
The 37.5% secondary stat joins the regular `AtkUp` sum applied to that base.

## Client evidence

The PC_140 / logic 566459 tier exports listen for the wearer's
`BUFF_EVENT_PARRY_ATTACK` and execute `GE_Fork_yaodao_damage` on
`HTTargetType_AttackTarget` without an application requirement.
`GE_Fork_yaodao_damage` inherits `GE_DamageBase` and adds `CoefAdd` through
`Cau_Fork_yaodao`, which reads the curve at the active tier on the owner.
The `DT_SkillDamageData` row specifies Incantation, a null damage source
category, empty base scaling arrays, and zero `ChargeAdd`,
`HeterochromeAdd`, and `UnbalValue`. Its `FixedCritRate` is also zero,
which the shared native metadata parser treats as ordinary live crit.

The expansion export contains a separate `Buff_Fork_yaodao_Delay` that
applies `Buff_Fork_yaodao_Effect` when its 0.2 s duration ends. The latter
listens for before- and after-hit events gated by `Con_Fork_JieTi_1`, which
checks melee use and the absence of `Buff_Fork_JieTi_CD`. The route from
the equipped tier buffs to this separate chain is unverified.

## Checks and calculations

The [Rust tests](../../../../crates/content/src/simulation/tests/yaodao.rs)
exercise the tag and role triggers, ordinary-hit exclusion, parent receipt
isolation, and continuing T1–T5 cycles. At 1000 ATK with crit, damage bonuses
and mitigation disabled, the five child damage results are 2000, 2300,
2600, 2900 and 3200.
