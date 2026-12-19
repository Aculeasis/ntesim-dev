# Dotted Horizon — Ethereal Bond

Dotted Horizon (`weapon:fork_exe`) is an S-rank Plasma Arc released in Global 1.5 on December 2, 2026. Its equip group is Plasma, including wearers other than Exe. [Global release notice](https://nte.perfectworld.com/en/article/news/gamenews/20261201/265321.html) · [Global Arc reference](https://nte-db.pages.dev/en/forks/fork_exe/)

## Simulator behavior

The simulator grants a stack after each positive-HP-loss Chaos skill hit by the wearer, including qualifying summon hits. Each recipient is a distinct hit. Connected hits from off-field sources keep their owner. Reaction damage, separate gear damage, and a summon creation event do not use the qualifying skill-hit path. Simultaneous hits settle before their stack callbacks. Each wearer has a separate instance and a shared 20-world-second deadline across its stacks. Hits at cap refresh it. The deadline is exclusive, pauses with the shared world clock, and the wearer's instance ends on defeat. Only the wearer's own summon-tagged damage receives the bonus.

Exe's playable kit naturally qualifies for Ethereal Bond through his own Chaos skill damage. Ordinary Exe hits and Digital Echoes carry the Summon DMG tag alongside their native action classifications, so they can both use active stacks. The [continuing Nova scenario](../../../../examples/exe-nova-continuing.nte) exercises the actual character and Arc together.

## Multiple wearers

Each wearer uses their own refinement, stacks and summon damage bonus, even with four copies in the party. One stack on a T1 wearer gives their summons 2% while one stack on a T5 wearer gives theirs 4%. The release tooltip and stack description both name the wearer. A global effect component and a highest-tier lookup in the client are insufficient evidence for sharing bonuses across wearers.

## Open questions

Same-time ordering, mitigation-to-zero, pauses and defeat remain simulator assumptions pending combat observation. A pre-release listing gives higher CRIT DMG, replaces ATK with summon damage, and describes stacks as affecting all summons on the field. [Release tooltip transcription](https://nte-db.pages.dev/en/forks/fork_exe/) · [Pre-release listing dated November 20](https://mythossian.com/games/neverness-to-everness/arcs/dotted-horizon)

## Refinement scaling

The client English keys `buff_fork_exe_effect` and `Buff_Fork_Exe_Effect_Stack_des` describe permanent wearer CRIT DMG and ATK, plus a stacking bonus to damage from that wearer's summons. `Buff_Fork_Exe_Lv1` through `Lv5` bind `CritDamageBase` and `AtkUp`. The second curve, `buff_Exe_SummonDmgUp`, contributes to ATK despite its name.

See [refinement parameters](../../shared/weapon-refinement-values.md) for the tier values.

## Build notes

[Progression cross-check](https://gachafans.com/nte/weapons/dotted-horizon)

## Client evidence

The wearer gains a stack from the Chaos attack callback. A direct hit event alone cannot grant one. Every supported Nanally Underboss hit carries the required `State.Damage.Summon` tag.

## Checks and calculations

For example, T1 at Lv. 80 adds 76 percentage points of CRIT DMG including the secondary stat. With 1,000 combined base ATK and no other bonuses, T1 contributes 280 ATK. Ten stacks give an eligible T1 summon 20 percentage points in the additive damage bonus zone. T5 gives 40 points at cap.
