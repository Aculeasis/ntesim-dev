# Hotori action and damage model

Hotori's own attacks deal Cosmos damage and scale with live ATK. The table gives level 8 coefficient totals against one eligible target. Cycle and packet energy are credited once per connected damage packet. Break settles on each eligible target's gauge. [Energy, replay and progression](time-stop-resource-and-cooldown.md)

| Action | Packets | ATK coefficient | Raw ChargeAdd | Esper Cycle | Break |
| --- | ---: | ---: | ---: | ---: | ---: |
| Five ordinary Normal stages | 1 / 4 / 5 / 3 / 2 | 6.121 | 22.299 | 37.203 | 4.499 |
| Present Replay | 7 | 5.146 | 7.101 | 11.802 | 1.400 |
| World's Tide opening | 10 | 13.704 | 0 | 0 | 1.499 |
| Five Katana stages | 1 / 2 / 4 / 4 / 2 | 9.426 | 0 | 0 | 0 |
| Katana finisher | 1 | 5.141, or 10.283 at B4 | 0 | 0 | 0 |
| Plunge in either form | 1 | 0.823 × (1 + height bonus) | 3.0 | 5.0 | 0.6 |
| Support Skill | 1 | 3.428 | 9.5 | 0 | 2.5 |

The Global client export of `DT_SkillDamageData` supplies the packet values. Normal, Skill, Support and plunge share their raw ChargeAdd with eligible living allies at 0.6 times each ally's Charge Efficiency. Hotori gains no Energy from hit packets. The game-side caller eligibility for ally sharing remains inferred. [Typed damage data](../../../../crates/data/src/native_damage/jin.rs)

## Action timing and targeting

- **Normal** uses five stage inputs, looping after stage five. The October `Jin_Melee_001..004` sections bind consecutive Normal input at 298451, 1048201, 765060 and 1130530 µs. Stage five retains ordinary completion. Field exit, another admitted ability or an idle gap greater than 2 seconds resets the chain. Multihit stages use coincident impacts while their native actor-spawn timing remains unresolved.
- **Present Replay** hits at 0.181953, 0.337641, 0.410283, 0.483224, 0.585734, 0.670257 and 0.955666 seconds from input. The first six hits use 0.686 ATK each at level 8 and the last uses 1.030. Full recovery is 1.408661 seconds. [Skill schedule](../../../../crates/content/src/characters/hotori/skill.rs)
- **World's Tide** delivers opening hits from 2.316080 to 4.002235 seconds. The five-stage Katana chain then uses source count markers and queued attack windows. After ten markers, the next legal Normal input selects the finisher. The finisher ends Time Stop on its hit. Each cast keeps its finite animation recovery. [Katana schedule](../../../../crates/content/src/characters/hotori/katana.rs)
- A held attack during Time Stop uses the same next Katana step with the declared hold as a minimum interval before the next input. Plunge selects the airborne packet for the form at admission. Its hit occurs 32.851 ms after the authored landing, using the Normal talent and the declared height bonus. Recovery after landing is modeled as 340.649 ms normally and 343.912 ms in Time Stop. Plunge preserves the Katana count and adds no stack.
- Present Replay, World's Tide and Katana attacks hit all eligible stationary dummies under the shared all-in-range model. Replayed actions use their original owner's recipient rules.

## Relative combat timer binding

World's Tide pauses relative combat time from commitment through cinematic setup and active Time Stop. The finisher hit, expiry, defeat or forced cancellation ends the pause. The [shared clock matrix](../../shared/clocks-and-action-timing.md) defines which timers, effects and deployed objects advance.

## Unmodeled actions

Outside Time Stop, the held Normal wave and time-control branch have no public Hotori binding. Frozen Snow Ritual is an out-of-combat action. The authored dummy model has no incoming time-control debuff to cleanse or ignore.
