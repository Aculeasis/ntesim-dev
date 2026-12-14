# Day Off — Eclipse

`weapon:fork_rishi` is an orange Group One (Solid) Arc with no exclusive wearer. The item row binds `upgrade_pack_Fork_rank52_1`, `Breakthrough_pack_fork_rishi`, and `upgradestar_pack_fork_rishi`.

## Simulator behavior

### Activation and trigger mechanics

`haniel arc;` applies the field instantly in the simulator. A second press from two seconds after creation until natural expiry dismisses the field instantly and starts the separate three-second press cooldown. The original 300-second creation cooldown runs from the first press. Both presses use zero cost and zero recovery under the instantaneous timing model. The shared admission service requires a living active wearer outside recovery. The field credits up to five wearer-attributed defeats before dismissal or natural expiry. Switching preserves the original wearer's field and grants. Wearer death between reservation and delivery cancels the grant and consumes its reserved slot. The wearer's Ultimate alone leaves the field inactive.

## Open questions

The native dispatcher, condition-versus-counter ordering and final charge scaling remain unverified.

## Refinement scaling

`DT_ForkUpgradeStarDataTable` binds the corresponding `Buff_Fork_rishi1_Skill` variant and these `CT_ForkBuff` curves. The tooltip grants unconditional ATK and unlocks an Arc that restores Ultimate Energy when the wearer defeats an enemy during Eclipse. The source-language tooltip explicitly identifies the wearer as the killer.

| Rank | ATK (`AtkUp`) | Field (`CD2`) | Energy per defeat (`energy`) | Defeat cap (`stack`) | Arc cooldown (`CD`) |
| --- | --- | --- | --- | --- | --- |
| T1 | 30% | 40 s | 6 | 5 | 300 s |
| T2 | 35% | 40 s | 7 | 5 | 300 s |
| T3 | 40% | 40 s | 8 | 5 | 300 s |
| T4 | 45% | 40 s | 9 | 5 | 300 s |
| T5 | 50% | 40 s | 10 | 5 | 300 s |

Each curve uses the `buff_rishi_` prefix. `Buff_Fork_rishi1_Skill` applies additive `AtkUp` through `Cau_Fork_rishi2`, which selects the rank from the wearer's refinement buff. The bonus joins the base-ATK percentage sum. A wearer with 600 character base ATK has 1,112 combined base ATK with a maxed Day Off. Eclipse alone adds 333.6 ATK at T1 or 556 at T5.

## Base stats and scaling

The level 1 Arc starts at 33 base ATK and 13.20% Charge Efficiency. `DT_ForkUpgradeData` selects the level modifier, and `DT_ForkBreakthroughData` selects the cap and stage modifier. `DT_ForkModifyData` applies both ATK contributions and the stage's `ChargeGetEfficiencyBase` additively.

| Stage | Level cap | Level ATK at cap | Breakthrough ATK | Total base ATK at cap | Charge Efficiency |
| --- | ---: | ---: | ---: | ---: | ---: |
| 0 | 20 | 116 | 0 | 116 | 13.20% |
| 1 | 30 | 160 | 21 | 181 | 16.50% |
| 2 | 40 | 203 | 43 | 246 | 19.80% |
| 3 | 50 | 247 | 66 | 313 | 23.10% |
| 4 | 60 | 290 | 89 | 379 | 26.40% |
| 5 | 70 | 334 | 112 | 446 | 29.70% |
| 6 | 80 | 377 | 135 | 512 | 33.00% |

## Client evidence

The rank buff grants `GA_ForkTrigger_rishi` on input 18. The ability's activation component applies the `State.Property.SunEclipse` carrier `Buff_Fork_rishi_Skill_1`, whose duration uses `buff_rishi_CD2`. `CoolDwonCurveTable/GA_rishi_Skill` and the separate `GE_ShareCoolDown_rishi` carrier both bind 300 seconds. The latter declares `CheckSourceDeath=false` and `CheckSourceUnequip=false`.

On `BUFF_EVENT_KILL_ALL_PLAYER`, the field requests a self-applied counter (`Buff_Fork_rishi_Skill_2`, cap six) and a reward (`Buff_Fork_rishi_Skill_3`, cap five). `Con_Fork_rishi1` tests the counter against five. `Cau_Fork_rishi1` reads `buff_rishi_energy` at the wearer's rank and supplies the basis to the reward's `ChargeExecution`. The tooltip supports five rewards for wearer defeats.

Activation also grants `GA_ForkTrigger_rishi_RemoveSkill` on input 18 for up to 41 seconds. This ability removes the field and its own grant. Field finish also removes the grant. `GE_Fork_rishi_RemoveSkillCD` gives the press cooldown tag a two-second duration on activation, and the removal ability declares a three-second cooldown on that tag. Both abilities inherit pressed-input mode from `GA_TriggerGEBase`. The static assets are from the frozen client `bundle-v1` export.

## Checks and calculations

The [owner tests](../../../../crates/content/src/simulation/tests/rishi.rs) cover all five refinements, additive ATK, dismissal and expiry boundaries, defeat cap, attribution, off-field grants, pending callbacks after death, and reactivation at exactly 300 seconds. With 33% Charge Efficiency and zero starting carry, the modeled gains are 7 / 9 / 10 / 11 / 13 whole energy with carry 98 / 31 / 64 / 97 / 30 hundredths. That oracle checks the simulator's shared charge model.
