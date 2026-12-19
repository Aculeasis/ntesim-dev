# Day Off — Eclipse

`weapon:fork_rishi` is an orange Group One (Solid) Arc with no exclusive wearer. The item row binds `upgrade_pack_Fork_rank52_1`, `Breakthrough_pack_fork_rishi`, and `upgradestar_pack_fork_rishi`.

## Simulator behavior

### Activation and trigger mechanics

`haniel arc;` applies the field instantly in the simulator. A second press from two seconds after creation until natural expiry dismisses the field instantly and starts the separate three-second press cooldown. The original 300-second creation cooldown runs from the first press. Both presses use zero cost and zero recovery under the instantaneous timing model. The shared admission service requires a living active wearer outside recovery. The field credits up to five wearer-attributed defeats before dismissal or natural expiry. Switching preserves the original wearer's field and grants. Wearer death between reservation and delivery cancels the grant and consumes its reserved slot. The wearer's Ultimate alone leaves the field inactive.

## Open questions

The native dispatcher, condition-versus-counter ordering and final charge scaling remain unverified.

## Refinement scaling

`DT_ForkUpgradeStarDataTable` binds the corresponding `Buff_Fork_rishi1_Skill` variant and these `CT_ForkBuff` curves. The tooltip grants unconditional ATK and unlocks an Arc that restores Ultimate Energy when the wearer defeats an enemy during Eclipse. The source-language tooltip explicitly identifies the wearer as the killer.

Each curve uses the `buff_rishi_` prefix. `Buff_Fork_rishi1_Skill` applies additive `AtkUp` through `Cau_Fork_rishi2`, which selects the rank from the wearer's refinement buff. The bonus joins the base-ATK percentage sum. A wearer with 600 character base ATK has 1,112 combined base ATK with a maxed Day Off. Eclipse alone adds 333.6 ATK at T1 or 556 at T5.

See [refinement parameters](../../shared/weapon-refinement-values.md) for the tier values.

## Client evidence

The rank buff grants `GA_ForkTrigger_rishi` on input 18. The ability's activation component applies the `State.Property.SunEclipse` carrier `Buff_Fork_rishi_Skill_1`, whose duration uses `buff_rishi_CD2`. `CoolDwonCurveTable/GA_rishi_Skill` and the separate `GE_ShareCoolDown_rishi` carrier both bind 300 seconds. The latter declares `CheckSourceDeath=false` and `CheckSourceUnequip=false`.

On `BUFF_EVENT_KILL_ALL_PLAYER`, the field requests a self-applied counter (`Buff_Fork_rishi_Skill_2`, cap six) and a reward (`Buff_Fork_rishi_Skill_3`, cap five). `Con_Fork_rishi1` tests the counter against five. `Cau_Fork_rishi1` reads `buff_rishi_energy` at the wearer's rank and supplies the basis to the reward's `ChargeExecution`. The tooltip supports five rewards for wearer defeats.

Activation also grants `GA_ForkTrigger_rishi_RemoveSkill` on input 18 for up to 41 seconds. This ability removes the field and its own grant. Field finish also removes the grant. `GE_Fork_rishi_RemoveSkillCD` gives the press cooldown tag a two-second duration on activation, and the removal ability declares a three-second cooldown on that tag.

Both abilities inherit `GA_TriggerGEBase.ReleaseSkillMode` = `EInputTriggerSkillType::Input_Release`.
The native input dispatcher's handling of this value is unverified. The
simulator treats each `arc` command as an instantaneous input.

## Checks and calculations

With 33% Charge Efficiency and zero starting carry, the modeled gains are 7 / 9 / 10 / 11 / 13 whole energy with carry 98 / 31 / 64 / 97 / 30 hundredths. See [grant timing and reactivation](../../../../crates/content/src/simulation/tests/rishi.rs) at exactly 300 s.
