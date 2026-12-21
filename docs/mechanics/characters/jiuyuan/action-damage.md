# Jiuyuan

`character:1055` · Anima · Rose Pact and follow-up damage

[Damage](#actions-and-resources) · [Timing](#relative-combat-timer-binding) · [Effects](#rose-pact) · [Limits](#limits)

The public combat model for Jiuyuan (`character:1055`) uses
[native packet rows](../../../../crates/data/src/native_damage/kuhara.rs) for
talent coefficients and raw resource values.

## Actions and resources

| Action | Direct packets and recipients |
| --- | --- |
| Normal chain | Five stages with 1, 2, 3, 4 and 1 packets. The last three hits of stage four each reach up to 10 living dummies. Other hits use the selected dummy. |
| Aim | One aimed shot |
| Skill | One opener, four projectiles and one slam, each reaching up to 10 living dummies |
| Burst | One opener, three shots and seven rapid hits against up to 10 living dummies. The slam reaches up to 30. |
| Qualified Support (QTE) | One packet across up to 10 living dummies |

Area requests
select living dummies at cast admission, starting with the primary target
and then ascending target index. Ordinary energy and Cycle use positive HP loss on the primary target.
QTE counts as one resource-granting packet across all targets it hits. Ordinary energy applies
each living recipient's Charge Efficiency and carry, with a 1× share for
Jiuyuan and 0.6× for each eligible ally. Cycle belongs to the attacker. Burst
spends 100 Ultimate energy.

Damage boxes use the default [ten-target limit](../../shared/dummy-targets.md#recipient-caps) unless overridden.

- `GA_Kuhara_Melee` maps `Melee.4_1` through `4_3` to boxes after the separate opening projectile.
- `Actor_Kuhara_SkillGather` uses `DamageRange_Kuhara_Skill1` at spawn. Four explosions use `DamageRange_Kuhara_Skill2`. `BulletActor_KuharaSkill6` sets `OverlapDamageMaxCount = 10`. `BulletActor_KuharaQTE` uses `DamageRange_Kuhara_QTE`.
- `UltraSkill4` and A4 `BudBoomAOE` each override the limit to 30. Against 11 survivors, Burst deals `11 × 10 + 11 = 121` direct hits.

`UseEventDataTarget` leaves projectile overlap eligibility uncertain. The model treats Normal projectiles as single-target and Skill and QTE explosions as area hits. All recipients share one hitstop per emission.

Normal advances one stage per admitted input and loops after stage five.
Another ability, field exit, interruption, or a gap greater than two seconds
between Normal inputs resets the chain. Aim uses a separate packet.

**Rose Pact Bullets** are an integer stock of 0–6 per Jiuyuan. They start at
zero unless set by `start_bullets`, persist through swaps and clear on defeat.
Normal stages three and five each grant one at their montage markers
(0.816364 s and 0.349995 s from the stage start). Skill grants four at 1.383303 s.
A qualified QTE grants two once on its first positive hit.
The English and Chinese descriptions tie the grant to a hit. The montage
also sends `QTE.2` at 0.666354 s to apply the two-stack owner buff before
the projectile request at 0.683165 s. The grant on a miss remains uncertain.
The low-level powered branch requires a nonempty stock and spends it at
admission, then delivers one shot per bullet at 0.25 s intervals against the
selected target.

## Relative combat timer binding

The installed Global PC exports in `jiuyuan-current` agree with the retained
October 18 records on the consumed timing markers. The exact installed hotfix
is unknown. `GA_Kuhara_Melee` selects `Kuhara_Melee_Pre` for the
distance-based opening and `Kuhara_Melee_001..005` for the grounded
chain. The public source path uses separate montage offsets for all eleven
hits and both bullet awards. The corresponding `BP_JumpSection` windows
and their frame delays project the next Normal at 0.299995, 0.533335,
0.866669 and 0.899952 s for the first four stages. Stage five restarts at
its 0.666935 s general input gate. These coordinates exclude hitstop.
Positive hits on the last two packets of stage four and on stage five add
33.333, 33.333 and 66.666 ms respectively to markers after their pause onset.
A fully connected chain reaches the stage-five hit at 2.999979 s and can start the
next chain at 3.400218 s. Skill and Burst use the stage's `AnySkill` gate.
The modeled Normal-to-Dash transition uses the movement gate. Voluntary
cancellation and forced interruption remove unissued Normal packets and
bullet grants. Delivered damage, ammo and established Pacts persist.
The montage data leave direct swap after each Normal on its existing
completion fallback. Explicitly timed research requests retain caller-supplied
timing.

`GA_Kuhara_Skill` plays `Kuhara_Skill`. Its opener lands at 0.166614 s
and its 16 s World cooldown starts at 0.149968 s of montage progress.
The `AnySkill` gate opens at 1.4499224 s of montage progress. The zero-flight dummy projection adds 16.666 ms per connected
projectile emission timestamp and 154.166 ms for a connected slam. Simultaneous
projectiles and multiple victims share one pause at each timestamp. Only later
montage requests and recovery move. The general recovery gate is 1.449923 s
with no connected pause and 1.654087 s with all four pause causes reached.
The Jump and Move windows open at 1.466143 s and 1.800006 s of montage
progress. `GA_Kuhara_Skill` sets `StartBlockMovementSections`
for Skill. Its inheritance chain leaves the switch restriction and release
interval unconfirmed. Direct switching follows the [shared Skill switch rule](../../shared/action-timing.md#redirect-skill-swaps). Pending shots continue and attached Pacts retain their own clocks.

Burst starts a 15 s cooldown at admission and lands its first hit at 2.5 s.
`GA_Kuhara_UltraSkill` plays `Kuhara_UltraSkill`. Its
`Common.EndAbilitySkill` event releases the cinematic at 5.599441 s and
`BP_CantChangePlayerNS` releases the separate direct switch restriction at
5.599719 s. General input recovery opens at 5.600104 s. The final slam
and its scheduled Pact settlement can both settle before the direct swap
gate.

`GA_Kuhara_QTE` inherits the start switch restriction from `GA_QTEBase`.
`Kuhara_QTE` ends that restriction at 1.032863 s, before its 1.083514 s
general gate. The existing model projects both through the single
240 ms connected pause. The contact and its two-bullet grant have already
settled if that pause occurs. A plain Appear, a parry Appear and a falling
entry have distinct montage paths. Ordinary entry has no Jiuyuan action
carrier in the simulation. See the
[shared clock rules](../../shared/clocks-and-action-timing.md).

## Incoming damage

The [simulator ignores these client immunity windows](../../shared/incoming-damage-harness.md#scope-of-scripted-hits).

`GA_Kuhara_Evade` and `GA_Kuhara_PerfectEvade` use the shared [Dodge windows](../../shared/incoming-damage-harness.md#immunity-and-field-exit), which can outlast the action. The model skips `PerfectEvadeAtk`, where `Melee.2` would grant `Buff_ExtremeEvade_Property_Long` until `Common.EndAbilitySkill` at 0.416257 s.

QTE inherits `GA_QTEBase` immunity. Like `GA_Kuhara_UltraSkill`, it grants `Buff_UltraSkill_ImmuneDamage` from admission until replacement, field exit or `Common.EndAbilitySkill`. `EndAbilitySkill1` has no effect. Damage resumes at 5.599441 s for Burst and 1.100126 s for QTE, or `1.100126 + 0.3 × (1 − 0.2) = 1.340126 s` for a connected QTE.

## Rose Pact

Normal's fifth stage, the opening Skill hit and the second Blossom passive can plant
a Seed. Each source–target pair has its own Pact. A live Seed or Bud keeps its
clock and damage ledger on reapplication. A damage-immune living target can
receive a Pact from a valid Normal or Skill contact.

- **Natural expiry.** Seed lasts five world seconds and Bud another 25. Both
  tick once per world second, starting one second after planting and including
  the phase endpoints. A complete natural Pact deals 30 ticks and then one
  `BudEnd` settlement.
- **Burst settlement.** At 0.999811 s Burst converts existing Seeds on its
  first 10 selected targets to Buds (`DamageRange_Kuhara_UltraSkill5`) and
  restarts their periodic cadence. Its final hit at 5.283316 s consumes each
  surviving target's own Bud. Each consumed Pact grants Jiuyuan 40 raw Ultimate
  energy through her Charge Efficiency and queues one `BudBoom` at 0.1 s with
  four times the Normal-talent settlement coefficient.
- **Powered settlement.** A connected low-level powered shot advances its
  target's Seed maturation deadline by two seconds or consumes an existing Bud.
  The settlement uses the base Normal-talent coefficient before Awakening
  modifiers.
- **Lifetime.** Pacts persist while Jiuyuan is off field. Source or target
  defeat ends that Pact without a settlement. A settling Pact keeps its
  attachment for a 0.2 s closing interval. A new Pact can replace it while
  closing, and the old cleanup leaves the new generation intact.

Pact ticks, timeout and Bud Boom use Jiuyuan's live ATK and qualify for the
[Reality Refuge](../../weapons/butterfly/passive.md) Attachment bonus. The
fixed Blossom follow-up receives only the Anima bonus.

**Pistil ownership assumption.** When another character's original or copied
Pistil plants a new Pact, Seed and Bud ticks use Normal level 1. Jiuyuan's
own Pistils, Normal and Skill use her effective Normal level. A2 doubles
either tick coefficient. A live Pact keeps its periodic level on reapplication.
Natural and active settlements always use Jiuyuan's effective Normal level.

`Con_Kuhara_GuangLingReaction` queries `GA_Kuhara_Melee` with the instigator's
item ID and applies Seed through the separately resolved Jiuyuan.
`Con_Kuhara_BudEnd` queries the level again on expiry. The model uses the
Pistil owner as the planting instigator. The native lookup result for an
ally's ID remains unverified.

The fixed follow-up requires an existing attachment. Only Seed, BudEnd and BudBoom carry `State.Damage.Attachment`. `Con_Kuhara_GuangLingReaction` applies `GE_Player_Kuhara_SeedReaction_Damage` with no dynamic tags. Its `InheritableAssetTags.CombinedTags` inherits only `State.Damage` and `Ability.Player.Kuhara` from `GE_Kuhara_DamageBase`. Both languages of `GA_Kuhara_Passive_2_des` and the separate `DT_SkillDamageData` row give 15% Anima damage.

## Passives, awakenings and resonance

| Unlock | Combat model |
| --- | --- |
| Breakthrough 2 | A living Jiuyuan adds one original Vita Bud to each Blossom activation, bringing the activation to two and the party cap to six. The model keeps existing Buds on her defeat. The next activation replaces enough of the oldest originals to fit the current cap. |
| Breakthrough 4 | A positive original or copied Pistil hit on a surviving target plants Jiuyuan's Seed or deals a separate 15% ATK Anima hit if she already owns a Pact there. The follow-up preserves the Pact. |
| A1 | Adds 5% of base ATK per living target bound by her Pact, up to 15%. The bonus applies to her damage against any target. |
| A2 | Doubles periodic Pact coefficients. Each Burst settlement heals living party members for 5% of the HP lost to that Pact's ticks and Pistil follow-ups so far, before healing modifiers. |
| A3 | Adds four raw Break to each recipient of a Burst settlement. |
| A4 | Multiplies active settlement damage by 1.5 and expands each consumed Pact's settlement to up to 30 living dummies. Burst refunds and A2 healing are calculated once per consumed Pact. |
| A5 | Adds 8% damage against a target bearing Rose Pact, in the ordinary damage bonus zone. |
| A6 | Unimplemented. The client defines a 200% ATK hit on a bound enemy's skill start with a five-second cooldown per source and target. Jiuyuan has no observer for the shared [attack-start event](../../shared/incoming-damage-harness.md#explicit-dummy-combat-observations). |
| Resonance 3 | Three selected awakenings add one level to Normal, Skill and Burst. |
| Resonance 6 | Six selected awakenings reduce Anima RES by 10 percentage points on targets carrying Jiuyuan's Pact. Closing one Pact removes its own reduction. |

Awakening effects use the selected effect IDs. Resonance uses the number of
selected awakenings.

## Limits

- Aim entry, firing and exit expose separate assets. The aimed packet uses
  the `Fire_LoopAim` path and its 0.199702 s `AnySkill` marker. The generic
  DSL Aim transition, repeated fire, projectile travel and direct switch
  retain their existing timing. The ordinary directional Evade montages
  select different queued `MeleePre` positions and skill windows. Generic
  Dash retains its existing recovery for follow-ups and switch.
- Jump, plunge and Critical Riposte have no public Jiuyuan action model.
  The section transitions for airborne landing and for front/back
  Perfect Evade remain outside the modeled paths. Full held-fire admission
  and release remain unresolved. The low-level powered packet train
  lacks the selected short/long looping section context and keeps its
  caller timing. The switch lock on the exported BranchCombo montages
  lacks a reached selection binding to that packet train.
- The powered packet has zero `HeterochromeAdd`. The client also contains
  `BranchPower_Heterochrome_Show = 3.5`; its gameplay effect is unresolved.
  Native resource admission when only a secondary target takes damage
  remains open.
- Natural expiry ordering and A2's damage ledger are selected simulator
  rules. The native heal reads `GetHitActorsTotalDamage()`; the exact
  contents and reset behavior of that accumulator remain unverified.
- The model exposes Pact bonuses on the planting hit. The Seed begin event
  applies `Buff_Kuhara_Attachment_DelayAdd`, whose finish after 0.2 s adds
  `Buff_Kuhara_Attachment`. Its cue handles Seed count and Anima resistance,
  and `Con_Kuhara_GuangLingReaction` checks the attachment. Whether the
  simulator should separate Seed and attachment during this interval remains
  open, including the first hit and a Pistil arriving before 0.2 s.

## Sources and checks

- Client configuration comes from `DT_SkillDamageData`, `DT_KuharaEffectFigure`,
  `1055AwakenEffect`, `DT_ReactionExtendDataTable` row 1055 and the
  `Kuhara_Skill` / `Kuhara_UltraSkill` montages.
- Pact bindings use `Buff_Kuhara_Seed` and `Buff_Kuhara_Bud` for ticks
  and expiry, `Con_Kuhara_BudBoom` for consumption,
  `Con_Kuhara_Budboom_Unbal` for Burst context and
  `Calc_Kuhara_BudBoom_Treat` for healing.
- [Pact tests](../../../../crates/content/src/simulation/tests/jiuyuan_pact.rs),
  [Blossom tests](../../../../crates/content/src/simulation/tests/nanally_blossom.rs),
  [Normal timing and bullet tests](../../../../crates/content/src/simulation/tests/source_bullets.rs)
  and the [natural Pact example](../../../../examples/jiuyuan-natural-pact-cycles.nte).
