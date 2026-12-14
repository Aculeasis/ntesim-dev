# Far Side of the Moon

`weapon:fork_prism` is an Orange, Group Two Arc. Its exclusive pairing with
Akane Rin affects the Arc's appearance. Combat eligibility follows Group Two.

## Simulator behavior

Category-A packets that cause positive HP loss grant one Redirect Skill
stack in `ProcCallback`, up to four. The owner shares one 300 ms acquisition
gate across all targets. Each qualified hit refreshes the shared five-second
deadline, including at cap. Admitted Redirect Skills refresh a 15-second
Basic Attack window before same-time hits. Lakshana damage gains its
refinement bonus during overlap of both effects, regardless of category.
Switching preserves both effects and the gate. World-time pauses extend
live deadlines, and expiry precedes equal-time hits.

Rust models the published behavior with native categories E and A as proxies
for the Skill and Melee tags. The shared stack deadline, its refresh at cap,
world-time clocks, positive HP loss gate and equal-time ordering are model
assumptions. At T1, a Lakshana Basic Attack with both effects active adds
28% and 16% to the same damage bonus zone. With no other modifiers, its
damage is 1.44 times the unbuffed packet.

## Open questions

The exports leave the cue logic and the initial application of `Effect_LakshanaUp` unresolved.

## Refinement scaling

Each Gravitide row in `DT_ForkUpgradeStarDataTable` binds the wearer-local
`Buff_Fork_Prism_Lv1` through `Lv5` and selects four percent curves and a
15-second duration from `CT_ForkBuff`.

| Rank | Crit Rate | Redirect Skill at cap | Redirect Skill per stack | Basic Attack | Lakshana |
| --- | ---: | ---: | ---: | ---: | ---: |
| T1 | 16% | 28% | 7% | 28% | 16% |
| T2 | 20% | 35% | 8.75% | 35% | 20% |
| T3 | 24% | 42% | 10.5% | 42% | 24% |
| T4 | 28% | 49% | 12.25% | 49% | 28% |
| T5 | 32% | 56% | 14% | 56% | 32% |

The curves appear in tooltip order as `buff_Prism_CritUp`,
`buff_Prism_DamageUp1`, `buff_Prism_DamageUp2`, `buff_Prism_LakshanaUp` and
`buff_Prism_DamageUp2_CD`. Rust gets each Redirect Skill stack by dividing
`DamageUp1` by four. The raw `buff_Prism_DamageUp1_CD` curve has a constant
five-second value and sits outside the tooltip's five parameters.

## Base stats and scaling

Level 1 starts at 37 Base ATK and 19.2% Crit DMG. Each breakthrough stage
is shown at its level cap.

| Breakthrough | Level cap | Level ATK | Breakthrough ATK | Total Base ATK | Crit DMG |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 20 | 128 | 0 | 128 | 19.2% |
| 1 | 30 | 176 | 26 | 202 | 24% |
| 2 | 40 | 224 | 51 | 275 | 28.8% |
| 3 | 50 | 272 | 77 | 349 | 33.6% |
| 4 | 60 | 320 | 102 | 422 | 38.4% |
| 5 | 70 | 368 | 128 | 496 | 43.2% |
| 6 | 80 | 416 | 154 | 570 | 48% |

`DT_ForkItemData` binds `upgrade_pack_Fork_rank5_1` and
`Breakthrough_pack_fork_prism`. `DT_ForkUpgradeData` and
`DT_ForkBreakthroughData` select the level `AtkBase` and breakthrough
`AtkBase` and `CritDamageBase` modifiers in `DT_ForkModifyData`. The
80 level coefficients and all seven breakthrough rows agree with Rust.
A wearer with 600 native Base ATK reaches 1,170 Base ATK and gains
48 percentage points of Crit DMG at level 80 with breakthrough 6.

## Client evidence

The PC 1.4 English locale describes a permanent Redirect Skill bonus and
15 seconds of Basic Attack and Lakshana bonuses after a Redirect Skill. In
the serialized assets, every level buff adds `CritBase`, applies
`Buff_Fork_Prism_Effect_DamageUp1` to the wearer on `BUFF_EVENT_BEGIN` and
applies `Effect_DamageUp2` on `BUFF_EVENT_E_SKILL_BEGIN`. `DamageUp1` inherits
infinite duration from `Buff_Fork_Sub_Base` despite its five-second duration
magnitude. `DamageUp2` explicitly uses a 15-second timed policy. Each
carrier has a target-aggregated stack limit of one. Their additive
`DamageUpGeneralBase` modifiers check `State.Damage.Skill` and
`State.Damage.Melee` respectively.

The level buffs declare `GameplayCue.Common.Fork.Prism` and remove all three
carriers on finish. `Effect_LakshanaUp` modifies `DamageUpLakshanaBase`. The frozen assets establish the refinement magnitudes and
15-second cast event, while the published Gravitide descriptions establish
the four-stack hit effect and the requirement for both effects to gain the
Lakshana bonus. [Prydwen Arc catalog](https://www.prydwen.gg/neverness-to-everness/arcs) and [GachaFans Arc entry](https://gachafans.com/nte/weapons/far-side-of-the-moon)

## Checks and calculations

The [Daffodil and Mint script](../../../../examples/prism-gravitide-cycles.nte)
checks exact damage, Crit Rate, wearer ownership, energy and replay across
all five ranks. Daffodil casts at 0 and 17 seconds with zero and two stacks
respectively. The first 15-second window survives a switch and expires
before the Basic Attack hit on its boundary. `far_side_moon.rs` checks the
Lakshana bonus on synthetic packet delivery and both triggers in Akane
Rin's native action sequence.
