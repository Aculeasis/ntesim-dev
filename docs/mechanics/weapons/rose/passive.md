# The Last Rose — Bohemian Rose

`weapon:fork_Rose` is an S-rank Liquid Arc (Orange, Group Two).
`DT_ForkItemData` binds it to `upgrade_pack_Fork_rank5_1` and
`Breakthrough_pack_fork_Rose`. The Lacrimosa (`1004`) exclusive entry
changes the weapon skin. Combat equip legality follows the weapon group.

## Simulator behavior

`weapons.rose_v1` adds the passive ATK ratio to the wearer's base-ATK-scaled
ATK sum and Chaos Thorn to the additive CRIT DMG zone. The model grants ten
stacks at successful Redirect admission, including the Sleep In recast.
Ordinary admission approximates the native finish event. Connected positive
wearer DoT grants one stack after settlement, so the triggering hit uses the
prior stacks. The wearer shares one 300 ms World-clock cooldown across
recipients. Each eligible grant refreshes the 3-second World-clock window.
Switching preserves stacks, clocks and pending Nightmare packets.

`weapons.rose_break_extension_v1` adds 3 s to an already Broken living dummy's
recovery once per Break generation. Its status deadline moves together with
the recovery event; the previous recovery becomes stale. A fresh generation
can extend again. The explicit dummy Break profile owns capacity and recovery;
no enemy catalog, geometry or automatic target stats are involved.

## Open questions

Native callback order, the scope of the pause exception and the outcome when Broken ends during the cue delay remain unverified.

## Refinement scaling

The Bohemian Rose tooltip grants permanent ATK and one Chaos Thorn stack on
wearer DoT, at most once per 0.3 seconds. Each stack adds CRIT DMG. New grants
refresh the shared duration, capped at ten stacks. The tooltip also grants
ten stacks immediately on Redirect Skill and extends Broken on damage from the
wearer, once per Break Effect. The five `upgradestar_pack_fork_Rose` rows in
`DT_ForkUpgradeStarDataTable` bind these `CT_ForkBuff` parameters.

| Rank | ATK (`buff_Rose_AtkUp`) | CRIT DMG per stack (`buff_Rose_CritDamageUp`) | Thorn duration (`buff_Rose_CD`) | Broken extension (`buff_Rose_UnbalTime`) |
| --- | ---: | ---: | ---: | ---: |
| T1 | 14% | 6% | 3 s | 3 s |
| T2 | 17.5% | 7.5% | 3 s | 3 s |
| T3 | 21% | 9% | 3 s | 3 s |
| T4 | 24.5% | 10.5% | 3 s | 3 s |
| T5 | 28% | 12% | 3 s | 3 s |

## Base stats and scaling

`DT_ForkUpgradeData` and `DT_ForkBreakthroughData` each select one
`DT_ForkModifyData` pack. Level 1 starts at 37 base ATK and 9.60% CRIT Rate.
The table gives the stats at each breakthrough cap.

| Stage | Level cap | Level ATK | Breakthrough ATK | Total base ATK | CRIT Rate (`CritBase`) |
| --- | ---: | ---: | ---: | ---: | ---: |
| 0 | 20 | 128 | 0 | 128 | 9.60% |
| 1 | 30 | 176 | 26 | 202 | 12.00% |
| 2 | 40 | 224 | 51 | 275 | 14.40% |
| 3 | 50 | 272 | 77 | 349 | 16.80% |
| 4 | 60 | 320 | 102 | 422 | 19.20% |
| 5 | 70 | 368 | 128 | 496 | 21.60% |
| 6 | 80 | 416 | 154 | 570 | 24.00% |

The Arc adds its base ATK to the wearer's base ATK and `CritBase` to the
wearer's CRIT Rate. A wearer with 600 character base ATK reaches 1,170
combined base ATK with the maxed Arc. [NTE DB item and tooltip](https://nte-db.pages.dev/en/forks/fork_Rose/)

## Client evidence

`Buff_Fork_Rose_Lv1` through `Lv5` inherit
infinite duration from `Buff_Fork_Base` and add `AtkUp`. The ATK and CRIT DMG
calculation classes look up the wearer's rank effect and read the matching
`CT_ForkBuff` curve. `Buff_Fork_Rose_Effect` adds `CritDamageBase` for 3
seconds, aggregates by source and caps at ten stacks.

Each rank effect grants ten stacks of the child on
`BUFF_EVENT_SKILL_REALFINISH`. It also grants ten on `BUFF_EVENT_E_SKILL_BEGIN`
when `Con_Fork_Rose_LacrimosaE` finds `Buff_Lacrimosa004_MarkExtraE` on the
wearer. This marks Lacrimosa's earned breakthrough-4 Sleep In recast. The
rank effect removes the child on `BUFF_EVENT_FINISH`.

The October expansion export contains the single-stack 0.3-second
`Buff_Fork_Rose_CD`, tagged `State.Common.IgnoreTimePause`.
`Buff_Fork_Rose_Unbal` grants `State.Property.PauseUnbal` for 3 seconds
with one stack per source and no duration refresh. `Buff_Fork_Rose_CantUnbal`
is another single-stack source-aggregated effect on the same 3-second curve.

`GC_Buff_Fork_Rose` listens for `OnCharacterAttacked` and checks that the
instigator is the wearer. Its DoT branch checks the damage effect's
`State.Damage.Dot` tag and the absence of `Buff_Fork_Rose_CD`, then applies
one Thorn and the cooldown to the wearer. A separate branch checks the
recipient's `GetBalancedState` against enum value 1, applies
`Buff_Fork_Rose_CantUnbal`, calls `HTDelay(0.1)` and requests
`Buff_Fork_Rose_Unbal`. The latter carries `Event.Common.OnlyServer`.
The cue alone does not establish when recovery actually pauses or how
repeat requests are suppressed. The simulator retains the tooltip's one
extension per Break and applies it on contact. For example, a hit 50 ms
before recovery moves that deadline by 3 s even though the delayed request
would fall 50 ms beyond the original deadline.

## Checks and calculations

The [continuing script](../../../../examples/bohemian-rose-break-cycles.nte)
uses legal A0 Lacrimosa and Mint, two native Skill applications and two
anonymous dummies. Both 14-tick Nightmare trains continue off field. Each
recipient's two-second Broken window extends once to five seconds, then
recovers, independently in both cycles. Nothing resets between casts.

Independent Rust checks set compiled and base ATK to 1,000 with no other
bonuses. T1–T5 live ATK becomes **1140/1175/1210/1245/1280**. Five Nightmare
stacks at Normal talent 1 give `0.06 × 5 × ATK` or
**342/352.5/363/373.5/384** noncritical damage. Ten Thorn stacks add
**60/75/90/105/120** percentage points of CRIT DMG.
The complete decay train checks counts `5,5,4,4,4,3,3,3,2,2,2,1,1,1`
separately for both targets and both applications, then final Thorn expiry.
The Nightmare and Break clocks use the documented simulator hypotheses.
