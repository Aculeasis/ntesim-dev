# Raging Flames — passive

`DT_ForkItemData` identifies `weapon:fork_wushoutieyu` as an orange
Group Three Arc with an empty `ExclusiveCharacterIDArray`. The list’s native semantics remain unverified.

## Base stats and scaling

The upgrade levels bind `Fork_rank5_5` and the breakthrough stages bind
`fork_wushoutieyu_rank5` in `DT_ForkModifyData`. Level 1 at stage 0 gives
43 base ATK and 9.60% CRIT DMG.

| Stage | Level cap | Upgrade ATK | Breakthrough ATK | Total base ATK | CRIT DMG (`CritDamageBase`) |
|---|---:|---:|---:|---:|---:|
| 0 | 20 | 148 | 0 | 148 | 9.60% |
| 1 | 30 | 204 | 30 | 234 | 12.00% |
| 2 | 40 | 259 | 61 | 320 | 14.40% |
| 3 | 50 | 315 | 92 | 407 | 16.80% |
| 4 | 60 | 370 | 123 | 493 | 19.20% |
| 5 | 70 | 426 | 154 | 580 | 21.60% |
| 6 | 80 | 481 | 185 | 666 | 24.00% |

With 600 character base ATK, the maxed Arc brings combined base ATK to 1,266
and adds 24 percentage points to CRIT DMG.

## Refinement scaling

**Passive Name**: Headless Rider

> Increases Lakshana DMG by <lv>{3}</>. Increases the wearer's Redirect Skill and Ultimate DMG by <lv>{0}</> for <lv>{1}</>s after casting Ultimate. Increases the wearer’s Redirect Skill DMG by <lv>{2}</> per cast while active, up to 2 stacks.

Parameters across refinement ranks T1 to T5 from `DT_ForkUpgradeStarDataTable` and `CT_ForkBuff`:

| Rank | buff_wushoutieyu_Up | buff_wushoutieyu_CD | buff_wushoutieyu_Up2 | buff_wushoutieyu_UpLakshana |
|---|---|---|---|---|
| T1 | 10.00% | 10 s | 5.00% | 15.00% |
| T2 | 12.50% | 10 s | 6.00% | 17.50% |
| T3 | 15.00% | 10 s | 7.00% | 20.00% |
| T4 | 17.50% | 10 s | 8.00% | 22.50% |
| T5 | 20.00% | 10 s | 9.00% | 25.00% |

## Activation and trigger mechanics

In the PC 1.4.0 build 566459 export, `Buff_Fork_wushoutieyu_Lv1..5` adds
`DamageUpLakshanaBase` and applies `Buff_Fork_wushoutieyu_Effect` to the
wearer on `BUFF_EVENT_Q_SKILL_BEGIN`. This ten-second effect has a one-stack
limit per source and `NeverRefresh` duration policy. It adds
`DamageUpGeneralBase` under the `State.Damage.Skill` and
`State.Damage.UltraSkill` requirements. Its
`BUFF_EVENT_SKILL_REALFINISH` handler adds the two-stack Skill-only effect
`Buff_Fork_wushoutieyu_Effect_AtkUp`, which the main effect removes when it
ends. The three calculation assets select the respective damage curve by the
wearer's installed rank buff.

Rust adds all three bonuses in the ordinary damage zone. An admitted wearer
Ultimate opens the window before same-time hits. Another Ultimate during the
window preserves its original expiry and Skill stacks. Switching preserves the
window, and exact expiry removes both effects before same-time damage. The
simulator adds a Skill stack at successful Redirect Skill admission as a
fallback for wearers without a wired native finish event. Native finish
timing and ordering still need owner bindings.

Delivered packet eligibility uses Skill and Ultimate tags where bound and
native E/Q categories as a fallback. Linko's charged Branch asset
`GE_Player_Radio072_Branch_Damage` supplies `State.Damage.Skill` despite
category A. The A4 field pulse carries `State.Damage.Skill.LinkoBreakMark` and
`State.Damage.UltraSkill`. The current model treats it as an Ultimate packet
while the effect of overlapping tag requirements remains unverified.

The [continuing shared script](../../../../examples/raging-flames-redirect-cycles.nte)
funds two Bursts from zero with Hathor's Normal chains and retains 200 spent
energy. Two actual zero-hold taps per period grant Power; its pool carries into
the next period. The selected hybrid Burst binds its post-recovery Emergency
window and snapshots Power 4 then 6, giving 60% then 90% of base ATK. Two completed
Cyclone inputs each start their first stage (seven contacts), costing one Power
each and building the first and second weapon stacks.

Twenty-eight native Skill contacts check the endpoint refinements, wearer
scope and the additive zone. With 1,000 base/static ATK and authored 25%
general damage, each level-one Cyclone contact uses 1,600 ATK in the first
period and 1,900 in the second. Its exact damage is
`ATK * 0.429 * (1.25 + Lakshana + window + n * stack)` with one or two active
stacks. A passive-free control uses the same ATK snapshots and timestamps.
Hathor's Normal packets receive only the permanent Lakshana bonus. Mint
receives no weapon bonus. Power grants 8, spends 4 and retains 4. Both windows
expire off field. Projection tests check all five ranks and their units.
Runtime tests cover the stack cap, exact expiry, an in-window Ultimate,
delayed delivery, a rejected Nanally recast and Linko's charged Branch.
