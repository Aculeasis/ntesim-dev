# Camellia Society — Silent Garden

`weapon:fork_jingmotingyuan` is the orange Group Five Arc Camellia Society.
Silent Garden is its passive and active Arc.

## Simulator behavior

### Activation and trigger mechanics

The simulator grants one stack to the payer
  on positive settled HP consumption, including off-field wearers. Incoming
  damage, shield absorption, zero consumption and an action tag alone grant none.

- **Modeled policy:** `weapons.jingmotingyuan_v1` uses one wearer-only additive CRIT DMG buff, capped at four stacks. Every positive consumption refreshes the shared five-second duration, including at cap. Expiry is half-open; a cost at expiry starts one fresh stack. Switching preserves the wearer buff and never transfers it to the active teammate. - **Executable input:** explicit research `hp_cost_events` settle real integer HP consumption and produce typed `hp_cost_receipts`; see the [runner contract](../../../../openspec/specs/combat-execution/reference.md#explicit-hp-consumption). They require `combat.hp_cost_fixture_v1`, bypass shields and incoming-damage callbacks, and preserve at least one HP. Dead actors pay zero. These are declared scenario costs, not recovered native ability costs or automatic Arc dispatch.
- **Arc input:** `baicang arc;` (or another compatible equipped wearer) admits Arc through the shared engine. It requires the living active wearer outside recovery, consumes 5% of current HP once and starts the source-bound 25-second cooldown. Failed admission consumes neither HP nor RNG. Exact HP costs round to nearest integer, with halves upward, and preserve at least one HP under the explicit bounded model. Positive payment grants the CRIT DMG stack before the Arc packets; shields and incoming-damage callbacks remain separate.
- All five `Buff_Fork_serenity_EquipSkill*` assets grant
  `GA_ForkTrigger_Serenity_Skill1` and `GA_ForkTrigger_Serenity_Skill2` on
  InputID 18. Both abilities return weight 1 from `K2_GetAbilityWeight` and
  reference `buff_tingyuan_CD2` and `GE_ShareCoolDown_serenity`. Their owner
  effect `Buff_Fork_serenity_1_1` uses `Cau_Fork_serenity1_1_new` to read
  `buff_tingyuan_HPreduce` and current HP, and carries the native IgnoreShield
  tag. The simulator makes one equal-weight seeded draw per activation and
  wearer. The Incantation trains total 1.20/1.26 ATK at T1 and 2.00/2.10 ATK at
  T5. Each packet settles damage and crit separately per eligible dummy. Arc
  damage rows have Incantation type, source category F and zero `ChargeAdd`
  and `UnbalValue`. The simulator grants no ordinary character-hit energy or
  chain advancement for these packets. Switching preserves the wearer
  cooldown, draw stream and pending packets. Owner defeat before delivery
  cancels those packets while retaining the cost, draw and cooldown.
- Harsh Rebuke spawns projectiles, and Incessant
  Nagging spawns damage-trigger actors. The ability defaults give
  `DelayExecContainer` values of 0.30/0.60 s and `DelayEndAbility` values of
  1.30/0.37 s. These fields do not establish impact timestamps, cancel windows
  or target caps. `weapons.jingmotingyuan_v1` settles the ordered group at
  activation with no added recovery and delivers it to all in-range stationary
  dummies under the product target contract.

Each actual Arc or Word HP cost adds one five-second CRIT DMG stack. A Normal that generates a Word uses the existing stack count for its own hit. An Arc payment applies its stack before the Arc packets. Baicang's B4 adds 20% of base ATK to both attack and Arc packets. The continuing scenario uses seven-packet Normal chains and retains the Word counter and Arc cooldown through switches. [Source scenario](../../../../examples/silent-garden-cycles.nte), [Baicang](../../characters/baicang/action-damage.md#damage-and-gauges)

## Open questions

Native independent-versus-shared stack expiry remains unverified.

Native impact, cancellation, candidate eligibility, shared cooldown across duplicate weapons, target selection and HP rounding remain unverified.

## Refinement scaling

The tooltip puts the CRIT DMG increase `{1}` before the duration `{0}` in
English. It allows up to four stacks. Silent Garden consumes `{2}` of current
HP and has a `{3}` second cooldown. Harsh Rebuke deals five Incantation hits
at `{4}` ATK each. Incessant Nagging deals six Incantation hits at `{5}` ATK,
with the sixth hit dealing double damage.

The refinement rows in `DT_ForkUpgradeStarDataTable` bind the values in
`CT_ForkBuff` for T1 through T5.

| Rank | Stack duration | CRIT DMG per stack | Current HP cost | Arc cooldown | Harsh packet | Nagging packet | Nagging final packet |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| T1 | 5 s | 12% | 5% | 25 s | 24% ATK | 18% ATK | 36% ATK |
| T2 | 5 s | 14% | 5% | 25 s | 28% ATK | 21% ATK | 42% ATK |
| T3 | 5 s | 16% | 5% | 25 s | 32% ATK | 24% ATK | 48% ATK |
| T4 | 5 s | 18% | 5% | 25 s | 36% ATK | 27% ATK | 54% ATK |
| T5 | 5 s | 20% | 5% | 25 s | 40% ATK | 30% ATK | 60% ATK |

The six ordered tooltip bindings are `buff_tingyuan_CD`,
`buff_tingyuan_CritDamageUp`, `buff_tingyuan_HPreduce`, `buff_tingyuan_CD2`,
`GE_Fork_serenity_Skill1_Damage1` and `GE_Fork_serenity_Skill2_Damage`.
`Cau_Fork_serenity_Skill2_Damage2` reads the separate final-hit curve
`GE_Fork_serenity_Skill2_Damage2`. Every value is exactly twice the regular
Nagging curve, which the simulator uses to derive the final coefficient.

## Base stats and scaling

The item row joins `upgrade_pack_Fork_rank5_5` and
`Breakthrough_pack_fork_jingmotingyuan` through `DT_ForkUpgradeData` and
`DT_ForkBreakthroughData` to `DT_ForkModifyData`. The weapon starts at 43
base ATK and 4.80% CRIT Rate at level 1.

| Stage | Level cap | Level ATK | Stage ATK | Total base ATK | CRIT Rate (`CritBase`) |
| --- | ---: | ---: | ---: | ---: | ---: |
| 0 | 20 | 148 | 0 | 148 | 4.80% |
| 1 | 30 | 204 | 30 | 234 | 6.00% |
| 2 | 40 | 259 | 61 | 320 | 7.20% |
| 3 | 50 | 315 | 92 | 407 | 8.40% |
| 4 | 60 | 370 | 123 | 493 | 9.60% |
| 5 | 70 | 426 | 154 | 580 | 10.80% |
| 6 | 80 | 481 | 185 | 666 | 12.00% |

## Client evidence

The passive tooltip requires HP loss without taking damage. The CRIT DMG bonus caps at four stacks per source.

English and Chinese `buff_fork_jingmotingyuan_effect`
strings agree on the stack cap, hit counts and doubled final hit.
The equipment cue `GC_Buff_Fork_Serenity` listens via
`AsyncTaskWaitApplyAbilityDamage` and applies `Buff_Fork_serenity_1_2` when
the wearer is both instigator and damaged character. This excludes attacks
from other characters. Which costs the native task delivers at zero HP loss
remains unknown. The simulator requires a positive payment.

Public sources also corroborate the tooltip's HP cost, cooldown and damage
trains. [NTE.wiki](https://www.nte.wiki/arcs/camellia-society/),
[NTE Build](https://www.ntebuild.com/arcs/camellia-society)

## Checks and calculations

A character with 600 base ATK reaches 1,266 base ATK with the maxed weapon.
The weapon adds 12 percentage points to CRIT Rate. Each active Silent Garden
stack adds its tier's ratio to the wearer's additive CRIT DMG zone.

With 1,000 ATK, coefficient 1, DEF factor 1/2 and RES factor 4/5, a noncritical hit deals 400. Starting at +100% CRIT DMG, one to four T1 stacks give 848/896/944/992 critical damage. A fifth payment refreshes at 992 and expiry returns damage to 800. Four T5 stacks give 1,120. Starting at 1,000 HP, payments of 50 + 100 + 200 + 100 + 100 leave 450 regardless of damage dealt.

| Noncritical Arc damage | Harsh Rebuke | Incessant Nagging |
| --- | ---: | ---: |
| T1 | 5 × 96 = 480 | 5 × 72 + 144 = 504 |
| T5 | 5 × 160 = 800 | 5 × 120 + 240 = 840 |

From 1,000 HP, casts at 0 and 25 s leave 950 and 902 HP (47.5 rounds to 48). The T1 payment raises the same packet's critical multiplier to 2.12 before quantization. See [payment and Arc boundaries](../../../../crates/content/src/simulation/tests/jingmotingyuan.rs).
