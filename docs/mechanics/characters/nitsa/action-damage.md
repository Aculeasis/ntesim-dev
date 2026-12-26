# Nitsa

Nitsa (1078) is a Psyche character who equips Solid Arcs, including [e8=Q#](../../weapons/e8-q/passive.md). The installed Win64 release has a timed visibility rule in `DT_Character[1078]`. The overseas opening on December 22, 2026 had passed at extraction. The playable pack, player logic, ability grants and localized instructions agree on the kit. See [character growth](../../../../crates/data/src/constants/character/values.rs) and [damage and conditional coefficients](../../../../crates/data/src/native_damage/nitsa.rs).

## Build and spend

In the [A0 rotation with Daffodil](../../../../examples/nitsa-continuing.nte), use Sow Fear, five Lockdown inputs and a second Sow Fear. Four Skill hits give 7 + 7 + 8 + 8 Scattered Thoughts. Lockdown gives 4 + 6 + 8 + 12 + 10 and removes 11.75 seconds from the running 16-second cooldown. That gives exactly 100 Thoughts. The two maps on `player_078_Nitsa.NitsaLogicObj` are keyed by damage effect. Count each damaging contact once across recipients. A missed contact can cost both charge and an earlier second Skill. Gambit gives 8 and removes 2.15 seconds. Pressure Play gives 2 with no reduction.

At 100, Skill consumes all Thoughts and enters Hyperempathy even during Sow Fear's cooldown. The next three Skill presses select successive Dread Manifest attacks. Each earns one Condensed Emotion, capped at three. Leaving the field or finishing the sequence closes access to Dread Manifest. Remaining Emotion survives the switch and keeps Hyperempathy active until spent. The infinite Skill grant and `Nitsa_SuperState_des` support allowing pauses between presses. We credit Emotion on cast. An interrupted attack that grants nothing in play would change that boundary.

[Hotori playback](../hotori/time-stop-resource-and-cooldown.md) repeats the recorded attack and its grants. Replaying entry preserves newly built Thoughts. Neither entry nor a replayed Dread Manifest changes which Skill Nitsa can press next.

An explicit [combat exit](../../../NTE_DSL.md#dummy-events-and-interruptions) ends Hyperempathy and clears unspent Emotion. This follows `Buff_Nitsa_CheckLeaveBattle` applying ClearBlue and removing ChangeState. Entering combat again repeats the selected A1 and three-awakening grants, using the existing caps. An ordinary switch keeps Emotion and gives no combat-entry grants.

- **On field**, hold Normal with Emotion to use Checkmate. The model uses a provisional 150 ms threshold from the Skill family. The branch has no separate measured threshold. Its input is Normal and its damage uses the Skill talent. At the start, one, two and three stacks unlock cumulative ATK, CRIT DMG and Mental bonuses for 20 seconds. At the end, convert all committed Emotion to Renewed Resolve.
- **Off field**, each other character's Redirect Skill or Support spends one Emotion. Fractured Psyche gains a stacking Psyche bonus before dealing area Skill damage and grants one Reforged Self afterward. The original Chinese `GA_Nitsa_Melee4_des` and short description explicitly require the background state. A Support on departure qualifies. Hotori playback supplies another cast. Extra hits of the same cast do not spend again. The player logic's background interval is zero.
- **On return**, Daffodil's Support and Skill have spent two stacks. Hold Normal to convert the last one. Unraveled Alter Ego snapshots two Reforged Self and one Renewed Resolve. The first count adds Psyche damage and ignores 4% Psyche RES per stack across Psyche hits. The second adds Mental damage with its own 4% Mental RES ignore per stack. The finisher attempts three seconds of Suppress subject to immunity. Both stores clear at completion. Each holds five with a 60-second World deadline. We assume a grant refreshes the whole store. Staggered individual expiry would distinguish independent timers.

## Timing

Use the [montage profile](../../../../crates/content/src/characters/nitsa/timing/profile.rs) for packet times, hit pauses, chain windows and [follow-up gates](../../../../crates/content/src/characters/nitsa/timing/inputs.rs). These are projections from ability events, montage notifies and trigger actors. No live frame capture was used.

- Lockdown advances through the selected Melee sections. A queued Normal can also continue at the exact recovery boundary. After recovery, a late Normal starts from the first attack. Pressure Play uses the authored flight time, then the landing section.
- Critical Dodge opens Gambit, which can jump to Lockdown 2. Front Dodge uses Nitsa's Atk window despite a cross-character class reference. Back Dodge ends before its window closes. We treat Gambit as a transition within Dodge. Interrupting Dodge closes the opportunity and releases recovery while retaining the stamina cost and cooldown. A delayed Normal after either opportunity starts Lockdown 1.
- Sow Fear allows early departure with the Redirect still running. Its cooldown starts at the 212,925 µs marker. A same-owner cancellation drops future montage work. Switch, movement, Jump and other attacks use separate release events. Where a gate is absent, use ability completion. Final Piece uses the QTE switch lock through 819,408 µs of montage progress.
- The entry grant selects `GA_Nitsa_Super_Skill_Into` with two Skill.2 hits and one Skill.3 hit. The following grant selects the combined `GA_Nitsa_Super_Skill`. The first attack spawns a delayed hit at 505,549 µs plus 420 ms. That hit can outlive the transition to attack two. The second has five contacts. The third spawns one Mental hit at 666,230 µs plus 400 ms. Despite the English wording suggesting an additional hit, the selected section and `DamageTriggerActorDataTable` provide no separate Psyche trigger there.
- Checkmate commits Emotion at Skill.5 (2,018,164 µs of montage progress), which checks the A3 target and applies A5 healing and DEF. The game pause ends before Skill.6 converts the stacks at 2,192,327 µs. For an interruption or early switch we assume that ending the action before Skill.5 preserves Emotion and ending it afterward completes conversion once.
- The Ultimate clears enhancements at UltraSkill.3 (5,736,050 µs of progress) and releases the cinematic at Common.EndAbilitySkill. An earlier interruption drops the cast's snapshot and preserves both stores with their existing deadlines. Hit pauses extend real time. See [shared clock rules](../../shared/action-timing.md).
- Damage boxes inherit 10 targets. Final Piece and the Ultimate specify 12. Fractured Psyche's lock range inherits 99 from `BP_PlayerType_LockBoxBase`. The stationary model omits pulls and movement. A scripted interruption represents an already successful interruption.

## Psyche cycles

At breakthrough 2 a Support-triggered Nova or Stain grants the active character and Nitsa a 30-second Psyche and Mental bonus of 10% each, capped at two stacks. Each deals two Mental Skill hits at 600% of their own ATK against the triggering target. The two effect bindings are assumed to apply even if Nitsa fills both roles. We use immediate delivery and another tick at 100 ms from the 150 ms periodic effects. The Chinese and English passive descriptions and the shared trigger setting support one 18-second cooldown across both reactions. The shorter target field alone would allow an extra pair between 12 and 18 seconds.

[Shared Nova settlement](../../shared/cycles-and-break.md#nova) is independent of that cooldown. Nitsa contributes 12% of eligible applied HP loss capped at 800 times her base ATK. At breakthrough 4 entering Hyperempathy grants 7.5% ATK for 30 seconds. With a Chaos teammate, the last entry hit applies Nova per target. This direct application does not grant the Support bonuses.

## Awakenings

| Selection | Combat effect |
| --- | --- |
| 1 | Start with 100 Thoughts. Checkmate lowers Mental RES per committed Emotion and Fractured Psyche lowers Psyche RES once per cast. Each reduction is 4% for 25 seconds, up to three stacks. The effect order applies the reduction before the corresponding damage. |
| 2 | Gain 12% CRIT Rate. |
| 3 | Add the per-stack damage curves for both spending paths. Exactly one target hit also earns a separate Mental hit for Checkmate or Psyche hit for Fractured Psyche. Use the separately rounded curves in `DT_NitsaEffectFigure`. |
| 4 | Each credited enhancement stack gives 4% damage for 30 seconds, up to five. Overflow earns nothing. |
| 5 | Each Emotion spent restores 300% of base ATK as HP and gives 10% DEF for 20 seconds, up to three stacks. Overflow in the destination store still consumes Emotion. |
| 6 | Entering Hyperempathy also grants 20% ATK for 30 seconds. |
| Any three | Start with three of each Ultimate enhancement. Lockdown, Sow Fear and Ultimate gain one talent level. The Ultimate and both additions use the 40% increase curves. |
| All six | Sow Fear and Final Piece grant Renewed Resolve. Allied Support and Ultimate casts grant Reforged Self independently of spending Emotion. Casting Ultimate grants 10% CRIT DMG per enhancement stack for 30 seconds, capped at five. |
