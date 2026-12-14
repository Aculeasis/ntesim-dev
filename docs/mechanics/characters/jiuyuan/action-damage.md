# Jiuyuan

`character:1055` · Anima · Rose Pact and follow-up damage

[Damage](#actions-and-resources) · [Timing](#relative-combat-timer-binding) · [Effects](#rose-pact) · [Limits](#limits)

The public combat model for Jiuyuan (`character:1055`) uses
[native packet rows](../../../../crates/data/src/native_damage/kuhara.rs) for
talent coefficients and raw resource values.

## Actions and resources

| Action | Direct packets and recipients | Raw Ultimate energy | Esper Cycle | Break per target |
| --- | --- | ---: | ---: | ---: |
| Normal chain | Five stages with 1, 2, 3, 4 and 1 packets against the selected dummy | 16.299 | 27.100 | 3.302 |
| Aim | One aimed shot | 1 | 1.7 | 0.2 |
| Skill | One opener, four projectiles and one slam. The slam selects up to 10 living dummies. | 7.100 | 11.802 | 1.400 |
| Burst | One opener, three shots, seven rapid hits and one slam. The slam selects up to 30 living dummies. | 0 | 0 | 1.500 |
| Qualified Support (QTE) | One packet across living in-range dummies | 4.9 | 0 | 2.5 |

Totals assume all listed packets connect with an eligible target. Skill and
Burst select living dummies at cast admission, starting with the primary
target and then ascending target index. Their earlier stages have no target
cap. Ordinary energy and Cycle use positive HP loss on the primary target.
QTE counts as one resource-granting packet across all targets it hits. Ordinary energy applies
each living recipient's Charge Efficiency and carry, with a 1× share for
Jiuyuan and 0.6× for each eligible ally. Cycle belongs to the attacker. Burst
spends 100 Ultimate energy.

Normal advances one stage per admitted input and loops after stage five.
Another ability, field exit, interruption, or a gap greater than two seconds
between Normal inputs resets the chain. Aim uses a separate packet.

**Rose Pact Bullets** are an integer stock of 0–6 per Jiuyuan. They start at
zero unless set by `start_bullets`, persist through swaps and clear on defeat.
Normal stages three and five each grant one at their montage markers
(0.816364 s and 0.349995 s from the stage start). Skill grants four at 1.383303 s.
A qualified QTE grants two once on its first positive hit.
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
and its World cooldown deadline is 16.149968 s from admission, including the
cooldown notify delay. The `AnySkill` gate opens at montage progress
1.4499224 s. The zero-flight dummy projection adds 16.666 ms per connected
projectile emission timestamp and 154.166 ms for a connected slam. Simultaneous
projectiles and multiple victims share one pause at each timestamp. Only later
montage requests and recovery move. The general recovery gate is 1.449923 s
with no connected pause and 1.654087 s with all four pause causes reached.
The Jump and Move windows open at 1.466143 s and 1.800006 s of montage
progress. The Skill section sets `StartLimitChangePlayer` without a confirmed
matching release interval. Direct switch retains its 1.654087 s simulator
fallback with all four pauses. Jump opens after ordinary recovery on the same
clock, so it supplies no earlier switch deadline. The modeled projectile train
has already been issued at that boundary and attached Pacts continue on their own clocks.

Burst starts a 15 s cooldown at admission and lands its first hit at 2.5 s.
`GA_Kuhara_UltraSkill` plays `Kuhara_UltraSkill`. Its
`Common.EndAbilitySkill` event releases the cinematic at 5.599441 s and
`BP_CantChangePlayerNS` releases the separate direct switch restriction at
5.599719 s. General input recovery opens at 5.600104 s. The final slam
and its scheduled Pact settlement can both settle before the direct swap
gate. The shared World switch cooldown and incoming Support qualification
also apply.

`GA_Kuhara_QTE` inherits the start switch restriction from `GA_QTEBase`.
`Kuhara_QTE` ends that restriction at 1.032863 s, before its 1.083514 s
general gate. The existing model projects both through the single
240 ms connected pause. The contact and its two-bullet grant have already
settled if that pause occurs. A plain Appear, a parry Appear and a falling
entry have distinct montage paths. Ordinary entry has no Jiuyuan action
carrier in the simulation. See the
[shared clock rules](../../shared/clocks-and-action-timing.md).

## Rose Pact

Normal's fifth stage, Skill contact and the second Blossom passive can plant
a Seed. Each source–target pair has its own Pact. A live Seed or Bud keeps its
clock and damage ledger on reapplication. A damage-immune living target can
receive a Pact from a valid Normal or Skill contact.

- **Natural expiry.** Seed lasts five world seconds and Bud another 25. Both
  tick once per world second, starting one second after planting and including
  the phase endpoints. A complete natural Pact deals 30 ticks and then one
  `BudEnd` settlement.
- **Burst settlement.** At 0.999811 s Burst converts existing Seeds to Buds and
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

Ticks and settlements use Jiuyuan's live ATK and Normal talent with
Attachment damage classification. The fixed Blossom follow-up also counts
as Attachment damage. [Reality Refuge](../../weapons/butterfly/passive.md)
uses that classification.

## Passives, awakenings and resonance

| Unlock | Combat model |
| --- | --- |
| Breakthrough 2 | A living Jiuyuan adds one original Vita Bud to each Blossom activation, bringing the activation to two and the party cap to six. |
| Breakthrough 4 | A positive original or copied Pistil hit on a surviving target plants Jiuyuan's Seed or deals a separate 15% ATK Attachment hit if she already owns a Pact there. The follow-up preserves the Pact. |
| A1 | Adds 5% of base ATK per living target bound by her Pact, up to 15%. The bonus applies to her damage against any target. |
| A2 | Doubles periodic Pact coefficients. Each Burst settlement heals living party members for 5% of the HP lost to that Pact's ticks and Pistil follow-ups so far, before healing modifiers. |
| A3 | Adds four raw Break to each recipient of a Burst settlement. |
| A4 | Multiplies active settlement damage by 1.5 and expands each consumed Pact's settlement to up to 30 living dummies. Burst refunds and A2 healing are calculated once per consumed Pact. |
| A5 | Adds 8% damage against a target bearing Rose Pact, in the ordinary damage bonus zone. |
| A6 | Unimplemented. The client defines a 200% ATK hit on a bound enemy's skill start with a five-second cooldown per source and target. Authored dummy attacks lack a distinct skill-start event. |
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
