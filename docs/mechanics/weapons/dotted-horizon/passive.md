# Dotted Horizon — Ethereal Bond

Dotted Horizon (`weapon:fork_exe`) is an S-rank Plasma Arc released in Global 1.5 on December 2, 2026. Its equip group is Plasma, including wearers other than Exe. [Global release notice](https://nte.perfectworld.com/en/article/news/gamenews/20261201/265321.html) · [Global Arc reference](https://nte-db.pages.dev/en/forks/fork_exe/)

## Progression and refinement

The installed December 2 Global client's weapon tables bind `Breakthrough_pack_fork_exe` to `fork_exe_rank5_stage0` through `stage6`. The stage caps are 20/30/40/50/60/70/80. The stage adds 0/26/51/77/102/128/154 base ATK and 19.2/24/28.8/33.6/38.4/43.2/48% `CritDamageBase`. The existing `Fork_rank5_1` level curve supplies 37 ATK at Lv. 1 and 416 ATK at Lv. 80. Lv. 80 at stage 6 therefore contributes exactly 570 base ATK and 48 percentage points of CRIT DMG before the passive. [Progression cross-check](https://gachafans.com/nte/weapons/dotted-horizon)

The client English keys `buff_fork_exe_effect` and `Buff_Fork_Exe_Effect_Stack_des` describe permanent wearer CRIT DMG and ATK, plus a stacking bonus to damage from that wearer's summons. `Buff_Fork_Exe_Lv1` through `Lv5` bind `CritDamageBase` and `AtkUp`. The second curve retains its native `SummonDmgUp` name while contributing to ATK. `DT_ForkUpgradeStarDataTable` orders the following four `CT_ForkBuff` curves. The listed values evaluate the native linear keys at the five legal integer refinements.

| Refinement | `buff_Exe_CritDamageUp` | `buff_Exe_SummonDmgUp` (ATK) | `buff_Exe_StackDmgUp` | `buff_Exe_Stack_Dur` |
|---|---:|---:|---:|---:|
| T1 | 28% | 28% | 2% | 20 s |
| T2 | 31% | 35% | 2.5% | 20 s |
| T3 | 34% | 42% | 3% | 20 s |
| T4 | 37% | 49% | 3.5% | 20 s |
| T5 | 40% | 56% | 4% | 20 s |

For example, T1 at Lv. 80 adds 76 percentage points of CRIT DMG including the secondary stat. With 1,000 combined base ATK and no other bonuses, T1 contributes 280 ATK. Ten stacks give an eligible T1 summon 20 percentage points in the additive damage bonus zone. T5 gives 40 points at cap.

## Stack model

The release localization attributes the trigger and summon recipients to the wearer. The assets bind the stack effect to a wearer skill-hit event, a ten-stack limit, a single duration curve, the `State.Damage.Summon` tag, and `DamageUpGeneralBase`. All 15 supported Nanally Underboss damage effects carry the summon tag in the current client.

The simulator grants a stack after each positive-HP-loss Chaos skill hit by the wearer, including qualifying summon hits. Each recipient is a distinct hit. Connected hits from off-field sources keep their owner. Reaction damage, separate gear damage, and a summon creation event do not use the qualifying skill-hit path. Simultaneous hits settle before their stack callbacks. Each wearer has a separate instance and a shared 20-world-second deadline across its stacks. Hits at cap refresh it. The deadline is exclusive, pauses with the shared world clock, and the wearer's instance ends on defeat. Only the wearer's own summon-tagged damage receives the bonus.

These are source-based simulator boundaries. No instrumented combat observation establishes same-time ordering, mitigation-to-zero, pauses, defeat, or multiple-copy behavior. The recovered stack calculator references a team scan and a maximum operation, which resemble the wider effect in some listings. The current tooltip and stack description both name the wearer, while the static calculator alone does not establish a wider live recipient rule. The selected model follows the current localized contract. [Release tooltip transcription](https://nte-db.pages.dev/en/forks/fork_exe/) · [Different tooltip](https://www.prydwen.gg/neverness-to-everness/arcs)

Exe's playable kit naturally qualifies for Ethereal Bond through his own Chaos skill damage. Ordinary Exe hits and Digital Echoes carry the Summon DMG tag alongside their native action classifications, so they can both use active stacks. The [continuing Nova scenario](../../../../examples/exe-nova-continuing.nte) exercises the actual character and Arc together.
