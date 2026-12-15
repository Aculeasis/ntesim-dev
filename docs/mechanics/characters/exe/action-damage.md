# Exe

`character:1074` · Chaos · Frames, Echoes and Rating

[Damage](#hit-coefficients) · [Timing](#montage-and-trigger-actor-evidence) · [Effects](#selected-combat-model) · [Costs and resources](#resource-table-bindings)

Exe (`character:1074`) is an S-rank Chaos character with Plasma Arc compatibility. Global 1.5 introduced Exe on December 2. [Release notice](https://nte.perfectworld.com/en/article/news/gamenews/20261201/265321.html) · [Global 1.5 kit](https://nte-db.pages.dev/en/characters/1074/) · [Plasma and skill cross-check](https://www.icy-veins.com/neverness-to-everness/exe-profile-skills)

## Selected combat model

- Each Echo costs 10 Frames. Insufficient Frames skip only that spawn and leave the remainder intact. Deployed Echoes can hit all living dummies in range. Exe's defeat stops pending production.
- Spell damage and Echoes grant resources once per settled positive native packet group. Frame gain samples the current Rating, and credited rating points settle after that gain. For unresolved decay dispatch the simulation applies continuous tier-based decay on the shared World clock. Teammate Nova is observed after the ordinary Cycle point grant and raises scores below SS to its threshold. At the three-awakening milestone, Rating cannot decrease and the existing Charge Efficiency multiplier is increased by 0.25. At the six-awakening milestone, the top tier changes to Omega and positive score grants are multiplied by 1.5.
- The authored interruption pressure model uses one normalized unit of ordinary pressure capacity and two in Shader Compile, with a 1.5 multiplier at the six-awakening milestone. Pressure is accounted per active action. An explicit interrupt without pressure is an assumed interruption. The capacity values are model assumptions because the recovered armor asset bindings do not establish numeric runtime thresholds for ordinary incoming hits.
- At the first branch marker during Shader Compile, lock the living non-Boss dummy with the lowest current HP. At six awakenings, Boss dummies strictly below 5% also enter this selection. Ties follow declaration order. The selected non-Boss is marked only if it is strictly below 15% HP. The next branch event settles ordinary damage against the locked target and finishes a marked target's remaining HP if Shader Compile still applies, extending its World deadline by two seconds. The absolute HP comparison, mixed Boss ordering, mark sample and tie rules are bounded dummy-model choices. [Release skill description](https://nte-db.pages.dev/en/characters/1074/)
- The current data identifies the Blackbird Skill Assist packet, Haniel's Harmony Ensemble packet and Iroi's AI lamb Skill and Support packets as Summon DMG. Burst Overclock counts the Blackbird bird controller generation, the Hootie source and the compatible Iroi regression source independently, in addition to the already confirmed Nanally Underboss incarnation. Non-summon variants retain their ordinary classification. Dotted Horizon observes native positive Chaos skill hits after settlement and uses its existing per-wearer World stack window.

The [continuing Nova example](../../../../examples/exe-nova-continuing.nte) uses Blackbird for Esper Cycle setup and Haniel for Hootie. It equips Dotted Horizon and Diabolos, then evaluates two paid Mesh Collisions with continuing energy, cooldowns and seeded critical draws. Each Burst schedules 3 + 3 + 4 + 3 = 13 UltraSkill1 contacts and six UltraSkill2 contacts. Across two casts against one living dummy this gives 26 and 12 contacts respectively and costs 240 energy, before independent Echo damage and energy grants. [Party role and rotation cross-check](https://www.icy-veins.com/neverness-to-everness/exe-teams) · [Rotation reference](https://gachafans.com/nte/guides/exe-build-and-teams)

### Echo deployment

Mesh Collision opens Shader Compile for 15 World seconds at the 2.192948 s marker. Each [spawn marker](../../../../crates/content/src/characters/exe/combat.rs) checks the live permission, remaining cast allowance and available Frames. A cancelled action loses pending markers. Spawned Echoes keep their own clocks and Basic Attack scaling. Exe's own attacks carry Summon DMG alongside their original classification.

| Action | Ordinary limit | With Shader Compile |
| --- | ---: | ---: |
| Data Exfiltration | 5 | 10 |
| Remote Control or Critical Riposte | 1 | 3 |
| Mesh Collision | 10 | 10 |

An Echo attacks once after 0.3 s of autonomous activity. The model uses the trigger table's 1.5 s duration for object lifetime. `DamageTrigger_Exe_Clone1.InitialLifeSpan` also supplies 0.8 s, inherited by the other clones. Which timer controls native EndPlay and the A5 shockwave remains unresolved. With Burst Overclock unlocked, a damaging Echo attack cuts one second from the Redirect cooldown when at least two seconds remain. The [event handlers](../../../../crates/content/src/characters/exe/events.rs) preserve each Echo's initiating source.

The `DamageRange_Exe_*` boxes inherit `MaxCount = 10` from `BP_PlayerType_DamageBoxBase`. The conversion from trace results to distinct recipients is unresolved. The model can exceed ten targets on area hits. Network Penetration retains its single locked victim. `LockRange_Exe_BranchKill` uses current health and a `Buff_Exe_BranchMark` condition. `GC_Exe_BranchCheck.BossHealthPercentThreshold` is 0.05. The ordinary 15% threshold comes from the skill description. The 0.5 s period on `Buff_Exe_BranchCheck` leaves the exact mark sample uncertain.

### Awakenings

| Selection | Combat effect |
| --- | --- |
| A1 | At SS or above, Exe's Chaos attacks gain 20 percentage points of damage bonus. |
| A2 | Live ATK rises by 10%, 12%, 15%, 20%, 30% or 50% at B, A, S, SS, SSS or Omega respectively. |
| A3 | At 0.200112 s of Redirect progress, living dummies lose 15 percentage points of Chaos RES for 12 World seconds. Control immunity prevents the pull only. |
| A4 | Eligible summons gain 10 percentage points of damage bonus. Exe's Echoes gain another 30. |
| A5 | An Echo expiring during Shader Compile emits a Chaos shockwave using Basic Attack talent and the Echo's source. |
| A6 | Each credited Frame heals Exe for 2% of ATK. Each 10-Frame Echo spend grants 100 base Rating before the resonance multiplier. |
| Three selections | Add one level each to Basic Attack, Redirect and Ultimate. The Rating floor and Charge Efficiency effects above also apply. |
| Six selections | Unlock Omega, the Boss execute and the Rating and interruption multipliers above. |

[Combat checks](../../../../crates/content/src/simulation/tests/exe.rs) cover cancellation on both sides of spawn, two continuing Nova cycles, score changes and strict execute thresholds. At exactly 15% for an ordinary target or 5% for an eligible Boss, the mark fails.

## Progression and costs

`DT_CharacterAbilityConfig[1074]` orders `GA_Exe_Melee`, `GA_Exe_Skill`, `GA_Exe_UltraSkill` and `GA_Exe_QTE` at native indices 1–4. Talent improvements from visible levels 2–10 require breakthrough stages 2/3/3/4/4/5/5/6/6. Extra Score unlocks at stage 2, Burst Overclock at stage 4, and the Quantization Algorithm trait has no such milestone. `1074AwakenEffect` applies +1 talent at the three-awakening milestone to Basic Attack, Redirect and Ultimate.

The two `PassiveAbilityList[1]` entries use `LevelsCostItems.RequireTupoLevel`. Passives and Echo talent purchases share the [effective breakthrough stage](../../../../crates/data/src/skill_levels.rs). For a request without a cap, level 31 already implies stage 2 and level 51 implies stage 4. An explicit cap still selects its own stage.

| Coordinate | HP | ATK | DEF | Ultimate capacity |
| --- | ---: | ---: | ---: | ---: |
| Lv. 1, stage 0 | 1,260 | 85 | 73 | 120 |
| Lv. 80 level gain | 7,963 | 336 | 461 |  |
| Stage 6 bonus | 6,048 | 255 | 350 |  |
| Lv. 80, stage 6 | 15,271 | 676 | 884 | 120 |

These are sums of the `Exe_base`, `Exe_lv_80` and `Exe_stage_6` rows in `DT_PlayerPackData` and `DT_PlayerModifyPackData`. The latter two terms are independent additive contributions. `DT_GameplayAbilityCostData[GA_Exe_UltraSkill]` sets the actual Ultimate cost to 120 and `CoolDwonCurveTable` sets 15 seconds for Redirect and 20 seconds for Ultimate. The Redirect montage requests the cooldown at 0.050195 seconds of action progress. The console trait is +8 percentage points CRIT Rate per Type III module, authored with `add stats`. [Console cross-check](https://www.prydwen.gg/neverness-to-everness/characters/exe)

## Hit coefficients

`DT_SkillDamageData` supplies 13 coordinates for each Exe damage effect. The table shows selected ratios as percentages of ATK and the exact native per-packet Break contributions. Check energy and Cycle separately against each row because a hit count and its scaling ratio do not determine `ChargeAdd` or `HeterochromeAdd`.

| Effect suffix | Lv. 1 | Lv. 10 | Break |
| --- | ---: | ---: | ---: |
| Melee1 | 40.6% | 81.2% | 0.35 |
| Melee2 | 34.6% | 69.2% | 0.299 |
| Melee3 | 26.4% | 52.8% | 0.228 |
| Melee4 / Melee4_1 / Melee4_2 | 18.6% / 25.7% / 26.6% | 37.2% / 51.4% / 53.2% | 0.161 / 0.222 / 0.230 |
| Melee5 | 9.9% | 19.8% | 0.085 |
| AirAttack / Branch | 53.6% / 78% | 107.1% / 155.9% | 0.5 / 0.7 |
| PerfectEvadeAttack | 61.1% | 122.1% | 1.25 |
| Skill / Skill1 | 36.5% / 60.5% | 73% / 120.9% | 0.113 / 0.187 |
| UltraSkill1 / UltraSkill2 | 22.4% / 48.5% | 44.8% / 97% | 0.096 / 0.208 |
| QTE / QTE1 | 20% / 200% | 40% / 399.8% | 0.25 / 2.5 |
| CloneAtk / CloneBoom | 77.6% / 12.9% | 155.1% / 25.8% | 0 / 0 |

The QTE has two candidate effect rows. The QTE montage dispatches `Event.Montage.Player.QTE.2` at about 0.900 seconds. The reached `GA_Exe_QTE` spawn container for `Exe_QTE1` is the large hit identified in the release tooltip and includes `GE_Player_Exe_Melee4_Float`. The dummy records the launch result or control immunity at the hit without adding target movement. The presence of the small QTE effect and its trigger actor alone does not establish a second reached event. Echo and A5 shockwave scale from Basic Attack regardless of which action creates the Echo.

## Resource table bindings

`DT_ExeEffectFigure` gives 100 maximum Frames, a raw spend of −10 per Echo, and Rating thresholds 0/100/300/500/3000/5000 for B/A/S/SS/SSS/Omega. `DT_ExeEffectFigure_RankMult` gives Frame multipliers 1/1.2/1.5/1.8/2/3. The Frame and Score tables address the individual `GE_Player_Exe_*_Damage` rows. For example, Melee1 configures 0.4 Frame and 5 Rating, a CloneAtk hit configures 3 Frames and 50 Rating, and CloneBoom configures zero Frames and 10 Rating. Ordinary Critical Dodge, Parry Attack and team cycle reaction score values are 100, 200 and 200. The shared team notification covers pair reactions admitted by switches and direct character producers. The score row gives no separate dispatch evidence for Charge or Discord. The incoming hit row gives −50 with a one-second interval. The rate table's 5/10/30/100/300/200 values and general decay inputs need their reached timer binding before they establish effective rates.

`player_074_exe.ExeLogicObj_0` binds `ExeFrameMaps` and `ExeQualityScoreMaps` by damage effect. `ExeQualityScoreDecayPerSecond` selects `DT_ExeEffectFigure_ScoreDecay.Exe_ScoreDecay` despite the separate scalar row of 10. The curve selection supports the tier values. Continuous settlement between events remains an assumption.

QTE's single large hit grants 11 Frames and 300 Score once across all targets. The hotfix notice mentions chance, but the curves specify amounts and give no separate probability.

The updated English and Chinese `GA_Exe_Passive_1_des` still specify that any teammate's Nova raises Rating below SS to SS. The order relative to the ordinary reaction grant remains a modeling assumption. With three awakenings preventing decay and zero initial resources, Nova gives max(200, 500) = 500 Rating. Remote Control then grants 11 × 1.8 = 19.8 Frames and raises Rating to 500 + 300 = 800.

Burst Overclock grants 2.5 percentage points of damage bonus to Exe per qualifying allied summon stack. Each allied summon can contribute twice, with four stacks total for the battle under the release description. The distinction between an Exe damage packet classified as Summon DMG and an individually spawned Echo matters for passives, awakenings and equipment. [Passive and trait descriptions](https://www.icy-veins.com/neverness-to-everness/exe-profile-skills)

## Montage and trigger actor evidence

`GA_Exe_Melee` selects `Exe_Melee_001` through `Exe_Melee_005`, `Exe_Branch`, and the separate airborne startup and landing sections. `BP_JumpSection` attaches next-normal sections, `BP_CanBreakSkill` attaches cancel families, and `BP_TriggerEndAbilityEffect` supplies a separate end marker. The times below are montage seconds before any hitlag or projection into the simulation clock. The next-normal column is a notify span start. Input buffer time and actual section change are distinct.

| Outgoing action | Next grounded section window starts | Jump | Move | General ability cancel | End marker |
| --- | ---: | ---: | ---: | ---: | ---: |
| Normal 1 | 0.083387 | 0.316969 | 0.550017 | 0.783467 | 0.550022 |
| Normal 2 | 0.316617 | 0.550995 | 0.900128 | 1.116888 | 0.749988 |
| Normal 3 | 0.200002 | 0.617300 | 0.750046 | 1.100025 | 1.666503 |
| Normal 4 | 1.050001 | 1.200656 | 1.601257 | 2.850235 | 1.601257 |
| Normal 5 |  | 0.521466 | 1.000383 | 0.618516 | 1.000417 |
| Network Penetration |  | 0.517183 | 0.666912 | 0.666912 | 1.338051 |
| Zero-Latency Response | 0.366790 | 0 | 0.844373 | 0.844373 | 0.833445 |
| Vertical Breach landing |  | 0.233998 | 0.450320 | 0.333563 | 0.450258 |
| Data Exfiltration |  | 1.250056 | 1.702463 | 1.500846 | 1.702829 |
| Mesh Collision |  | 5.000688 | 5.000688 | 5.000688 | 5.000707 |
| Remote Control |  | 1.400119 | 1.400119 | 1.400119 | 1.400061 |

Normal 3 dispatches `Melee.3` at 0.39995277, 0.45003235 and 0.5168108 s in `Exe_Melee_003`. These give 399,953, 450,032 and 516,811 µs after rounding. `Exe_Branch` requests `Exe.Clone8` at 0.19995812 s. Its `GA_Exe_Melee` spawn container uses `ExeCanSpawnCloneEx`, which checks Shader Compile and at least 10 Frames. At rate one the Echo attacks at 0.499958 s, before `Branch.1` at 0.515942 s.

Zero-Latency Response has separate zero-progress Jump and Redirect windows. Its transition to Melee1 uses the 0.366790-second section gate and the serialized 0.01-second delay. Its damage effect has a 0.066666-second attacker dilation setting at rate 0.001. The current model uses rate-one action progress until the hit-pause and transition projection are bound.

### Incoming damage

The [simulator ignores these client immunity windows](../../shared/incoming-damage-harness.md#scope-of-scripted-hits).

`GA_Exe_Evade` and `GA_Exe_PerfectEvade` use the shared [Dodge windows](../../shared/incoming-damage-harness.md#immunity-and-field-exit). Neither ability removes the timed property on exit, so cancelling Riposte can leave Critical Dodge protection active.

The opening `Melee.2` of `Exe_PerfectEvadeAtk` grants the separate one-second `Buff_ExtremeEvade_Property_Long`. Its ability removes it at `Common.EndAbilitySkill` after 0.824434 s of Riposte progress. Redirect, Mesh Collision and Remote Control activate `Buff_UltraSkill_ImmuneDamage` with infinite duration. Their `HTGAComponent_AddOrRemoveGE` instances bind removal to the same event at 1.700572, 5.000707 and 1.400243 s respectively. Remote Control inherits this component from `GA_QTEBase`. Its `EndAbilitySkill1` at 1.300088 s has a different tag. Protection ends at the removal event or earlier ability exit. A continuing Redirect retains its own progress across a switch. Scripted damage and interruption pressure remain independent of these windows.

### Follow-up and trigger timing

The `Atk` montage of `GA_Exe_PerfectEvade` spawns `Exe_PerfectEvadeAtk` from `Melee.1` at 0.166667 seconds. The spawned source requests two contacts after 0.100 and 0.200 autonomous seconds with the originating Exe and talent. Under rate-one progress the contacts occur at 0.266667 and 0.366667 seconds. Jump, Redirect or a modeled interruption can cancel a pending spawn. Once spawned, the trigger resolves independently in the current model while Exe is alive. The same montage can request the ordinary Clone2 at 0.217244 seconds or two Shader-only Clone7 spawns at 0.016758 and 0.417004 seconds. A change to Melee1 at the modeled section transition skips the late Clone7 marker.

Both directional Critical Dodge routes carry a 0.033 s transition delay into `Atk`. `Buff_ExtremeEvade` also grants `Buff_ExtremeEvade_Detection` on begin. The `Melee1` and `MeleePre` custom transitions into `Atk` check that effect, which lasts 1.1 World seconds. Entering `Atk` removes it through `GA_Exe_PerfectEvade.JumpSectionRemoveGEMap`. The simulator starts the one-shot window at the authored Critical Dodge. Direction-specific follow-ups, native buffering and alternate appearance paths remain unbound.

Remote Control has an explicit initial switch lock until 1.189169 seconds. The inherited `GA_QTEBase.StartLimitChangePlayer` also names the QTE section. Mesh Collision's switch lock ends at 4.660960 seconds and its pause component releases on `Common.EndAbilitySkill` at 5.000707. Release therefore constrains a switch beyond the end of the montage switch lock. The team switch cooldown and incoming QTE qualification apply separately.

The Data Exfiltration montage and the reached Skill parent settings supply no explicit early switch opening. The release recording shows Redirect already on cooldown around 7:17.61 and Blackbird active around 7:18.31. This establishes that an early switch occurs in that rotation. The observed 0.70-second interval leaves the first legal press unresolved. The second series has separate `Skill.2` montage requests from 0.833412 to 0.933521 seconds. Their fate across a switch before those markers remains unresolved, including whether the outgoing montage continues to dispatch them. Source timing provisionally borrows the 1.250056-second Jump opening on the Skill clock and retains the original cast's scheduled work. Full recovery uses 1.702829 seconds. [Release recording](https://www.youtube.com/watch?v=IRFK2-iQ_MY&t=437s) · [Follow-up input policy](../../shared/action-timing.md#follow-up-inputs)

`GA_Exe_UltraSkill` binds five trigger actors under one damage spawn at 3.000402 seconds: the first four use UltraSkill1, with trigger counts 3/3/4/3, and the fifth uses UltraSkill2 with a count of 6. Their configured initial delays are 0.15/0.5/0.9/1.8/2.6 seconds with periods 0.1/0.1/0.15/0.1/0.1 seconds. An interruption before the spawn can cancel the five trains. A later interruption leaves the committed trains to resolve on their timer.

For each numbered `Exe_CloneAtk1..9` configuration, `DamageTriggerActorDataTable` gives `TriggerOnSpawn=true`, first trigger delay 0.3 seconds, one trigger, no periodic interval, and duration 1.5 seconds. Trigger actor classes bind the matching clone montage and carry the A5 boom effect. The ability montages emit numbered clone events; Exe's ability containers gate the spawns through `ExeCanSpawnClone` or `ExeCanSpawnCloneEx`. An Echo is a short-lived source with one configured attack, and the number of Echoes in a rotation comes from the eligible spawn markers and credited spends.

Normals 3 and 4 each have two distinct Shader-only Echo markers. In Normal 5, Clone7 at 0.099790 seconds uses the ordinary spawn condition and Clone8 at 0.516437 seconds requires Shader Compile. Redirect commits its cooldown at the 0.050195-second montage marker. An interruption before that marker cancels the cooldown event.

The five grounded Normal sections have exclusive hold position bounds (0.2, 1.0), (0.55, 1.0), (0.7, 1.5), (1.3, 2.0) and (0.6, 1.2) seconds, respectively, in their `JumpSection_HoldTriggerCheck` entries. The simulator opens each at the next representable microsecond. The 0.05 s minimum hold is provisional. The serialized `TriggerCheckDuration` belongs to the separate `Play` to `Branch` custom check. Sequential taps use the next-section window with a conservative transition point at or just after the last scheduled direct hit. The general ability and movement notify coordinates in the table are inputs to the modeled follow-ups. Native movement versus dodge eligibility, queued press behavior and earlier direct switches after the Normals, Network Penetration, Zero-Latency Response and Vertical Breach remain unresolved. Their direct switches use the outgoing action's completion. The rate-one model uses the listed end markers for recovery.
