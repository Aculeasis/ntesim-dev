# Dotted Horizon — Ethereal Bond

Dotted Horizon (`weapon:fork_exe`) is an S-rank Plasma Arc released in Global 1.5 on December 2, 2026. Its equip group is Plasma, including wearers other than Exe. [Global release notice](https://nte.perfectworld.com/en/article/news/gamenews/20261201/265321.html) · [Global Arc reference](https://nte-db.pages.dev/en/forks/fork_exe/)

## Simulator behavior

The simulator grants a stack after each positive-HP-loss Chaos skill hit by the wearer, including qualifying summon hits. Each recipient is a distinct hit. Connected hits from off-field sources keep their owner. Reaction damage, separate gear damage, and a summon creation event do not use the qualifying skill-hit path. Simultaneous hits settle before their stack callbacks. Each wearer has a separate instance and a shared 20-world-second deadline across its stacks. Hits at cap refresh it. The deadline is exclusive, pauses with the shared world clock, and the wearer's instance ends on defeat. Only the wearer's own summon-tagged damage receives the bonus.

Exe's playable kit naturally qualifies for Ethereal Bond through his own Chaos skill damage. Ordinary Exe hits and Digital Echoes carry the Summon DMG tag alongside their native action classifications, so they can both use active stacks. The [continuing Nova scenario](../../../../examples/exe-nova-continuing.nte) exercises the actual character and Arc together.

## Open questions

Same-time ordering, mitigation-to-zero, pauses, defeat, and multiple-copy behavior are simulator assumptions pending combat observation. The recovered `Cau_Fork_Exe_StackDmgUp` calculator references a team scan and a maximum operation, so live recipient scope remains unconfirmed. The simulator follows the release tooltip and stack description, both of which name the wearer. A pre-release listing gives higher CRIT DMG, replaces ATK with summon damage, and describes stacks as affecting all summons on the field. [Release tooltip transcription](https://nte-db.pages.dev/en/forks/fork_exe/) · [Pre-release listing dated November 20](https://mythossian.com/games/neverness-to-everness/arcs/dotted-horizon)

## Refinement scaling

The client English keys `buff_fork_exe_effect` and `Buff_Fork_Exe_Effect_Stack_des` describe permanent wearer CRIT DMG and ATK, plus a stacking bonus to damage from that wearer's summons. `Buff_Fork_Exe_Lv1` through `Lv5` bind `CritDamageBase` and `AtkUp`. The second curve retains its native `SummonDmgUp` name while contributing to ATK. `DT_ForkUpgradeStarDataTable` orders the following four `CT_ForkBuff` curves. The listed values evaluate the native linear keys at the five legal integer refinements.

| Refinement | `buff_Exe_CritDamageUp` | `buff_Exe_SummonDmgUp` (ATK) | `buff_Exe_StackDmgUp` | `buff_Exe_Stack_Dur` |
| --- | ---: | ---: | ---: | ---: |
| T1 | 28% | 28% | 2% | 20 s |
| T2 | 31% | 35% | 2.5% | 20 s |
| T3 | 34% | 42% | 3% | 20 s |
| T4 | 37% | 49% | 3.5% | 20 s |
| T5 | 40% | 56% | 4% | 20 s |

## Base stats and scaling

The December 2 Global client's `DT_ForkBreakthroughData` binds `Breakthrough_pack_fork_exe` to `fork_exe_rank5_stage0` through `stage6`. The stage caps are 20/30/40/50/60/70/80. The `DT_ForkModifyData` stage rows add 0/26/51/77/102/128/154 base ATK and 19.2/24/28.8/33.6/38.4/43.2/48% `CritDamageBase`. The `DT_ForkUpgradeData` rows for `upgrade_pack_Fork_rank5_1` select level modifiers from 37 ATK at Lv. 1 to 416 ATK at Lv. 80. The Arc contributes 37 base ATK and 19.2 percentage points of CRIT DMG at Lv. 1, and 570 base ATK and 48 percentage points of CRIT DMG at Lv. 80 and stage 6, before the passive. [Progression cross-check](https://gachafans.com/nte/weapons/dotted-horizon)

## Client evidence

The release localization attributes the Chaos damage trigger and summon recipients to the wearer, with a ten-stack limit and a duration refresh. All five `Buff_Fork_Exe_Lv*` assets reference the stack effect from a self `BUFF_EVENT_SKILL_HITTARGET` entry. The stack asset references `Cau_Fork_Exe_Stack_Dur`, `State.Damage.Summon`, and `DamageUpGeneralBase`. All 15 supported Nanally Underboss damage effects carry the summon tag in the current client.

## Checks and calculations

For example, T1 at Lv. 80 adds 76 percentage points of CRIT DMG including the secondary stat. With 1,000 combined base ATK and no other bonuses, T1 contributes 280 ATK. Ten stacks give an eligible T1 summon 20 percentage points in the additive damage bonus zone. T5 gives 40 points at cap.
