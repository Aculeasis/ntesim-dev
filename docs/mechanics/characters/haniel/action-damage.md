# Haniel

`character:1020` · Psyche · Hootie and Paranormal Ace

[Damage](#damage-and-resources) · [Timing](#action-timing-and-targeting) · [Effects](#hootie-and-paranormal-ace) · [Limits](#model-limits)

Native character `1020`. The simulator models Haniel's ordinary action clock,
charged Cannon, secondary actions and both passive effects.
[Example rotations](../../../../examples/haniel-continuing-energy.nte)
include [Hootie and Ace](../../../../examples/haniel-ace-ensemble.nte).

## Damage and resources

All packets deal Psyche damage using Haniel's live ATK and the effective
talent of the owning action, including damage triggered by an ally. The
[typed packet rows](../../../../crates/data/src/native_damage/haniel.rs)
retain all 13 talent levels from `DT_SkillDamageData`. The table shows
per-packet values. A connected packet grants Energy and Esper Cycle once.
Break applies separately to each connected target with a Break gauge.

| Packet | Count and category | Level 8 × ATK | Energy | Cycle | Break |
| --- | --- | ---: | ---: | ---: | ---: |
| Normal 1 | 1 Basic | 0.718 | 2.625 | 4.369 | 0.529 |
| Normal 2 | 2 Basic | 0.192 | 0.701 | 1.166 | 0.141 |
| Normal 3 | 1 Basic | 0.997 | 3.648 | 6.072 | 0.735 |
| Normal 4 | 4 Basic | 0.267 | 0.979 | 1.629 | 0.197 |
| Normal 5 | 1 Basic | 0.905 | 3.311 | 5.510 | 0.667 |
| Paranormal Cannon | 1 Basic per primary or ricochet | 0.617 | 0.880 | 1.460 | 0.180 |
| Plunge | 1 Plunge | 1.405 | 2.1 | 3.4 | 0.4 |
| Ace Sweep | 1 Critical Riposte | 1.803 | 2.6 | 4.4 | 2.5 |
| Easter Egg Time | 1 Support | 3.428 | 5.9 | 0 | 2.5 |
| Skill startup | 2 Skill | 1.714 | 1.8 | 3 | 0.35 |
| Ensemble | 1 Skill per trigger | 0.343 | 0 | 0 | 0 |
| Burst impact | 1 Ultimate | 5.141 | 0 | 0 | 2.5 |
| Symphony | 1 Ultimate per Ensemble during Ace | 0.514 | 0 | 0 | 0 |
| Enhanced Hootie | 1 Ultimate per consumed token | 0.514 | 0 | 0 | 0 |

Ultimate capacity and Burst cost are both 120. Esper Cycle is a separate
0–100 pool. Energy uses the shared full source grant and 60% grant to each
eligible ally, with recipient efficiency and fractional carry. Cycle accrues to the
source. See [energy and gauges](../../shared/energy-and-gauges.md).

## Action timing and targeting

The October player `Haniel_melee_001..004` and `Haniel_Appear_Melee` sections connect the next Normal at 305512, 601404, 416374 and 613063 µs or 416667 µs after entry. Apply reached pause. Terminal restart uses completion, and the earlier Normal gates affect caster admission only. Cannon and autonomous Hootie deliveries retain their existing lifetimes. This evidence leaves the native timing of externally interrupted cannon charge unresolved.

The model uses the same section window for the live `.haniel.normal` query and the actual press. The exported `EndLink.LinkValue` closes the four windows at 894491, 620063, 1116806 and 699438 µs, and the entry window at 894491 µs. The model treats that end as exclusive. For Normal2 a delayed press can still select Normal3 at 620062 µs. At 620063 µs admission rejects the press on recovery grounds. The next opportunity is the ordinary 722267 µs boundary. These coordinates assume rate-one playback.

Haniel uses the [default box limit](../../shared/dummy-targets.md#recipient-caps). This covers Normals, Plunge, both Skill contacts, Ensemble, Burst, Symphony and each Cannon ricochet. `Branch` limits the Cannon primary and Ace Sweep to one target. `QTE` allows 12. Enhanced Hootie follows its consuming hit. Aimed boxes use primary-first order and autonomous boxes use declaration order. Normal 4 can land 40 hits for `4 × 0.979 = 3.916` Energy before efficiency.

Times are seconds from input or authored Plunge landing. Recovery excludes connected-hit pauses.

| Action | Hit or state change | Base recovery | Special input gate |
| --- | --- | ---: | --- |
| Normal 1 | 0.179633 | 0.887510 | Jump 0.208125 |
| Normal 2 | 0.227892, 0.430246 | 0.722267 | Jump 0.522308 |
| Normal 3 | 0.119031 | 0.417606 | Jump 0.439603 |
| Normal 4 | 0.332637, 0.373916, 0.412088, 0.455757 | 0.655768 | Jump 0.758749 |
| Normal 5 | 0.608633 | 0.950032 | Jump 0.831093 |
| Entry Normal 1 | 0.179633 | 0.896381 | Jump 0.208125 |
| Skill | 0.345126, 0.719512 | 1.309354 | Jump 1.229058 |
| Burst | Ace at 2.869166, damage at 3.843514 | 4.240809 |  |
| Plunge | 0.065670 after landing | 0.175616 after landing |  |
| Ace Sweep | 0.400000 | 0.957007 | Skill or Jump from montage start |
| QTE | 0.708202 | 1.177904 |  |
| Front Dodge |  | 0.370901 | Skill from montage start, Jump 0.119728 |
| Back Dodge |  | 0.384428 | Skill from montage start, Jump 0.169636 |
| Front Critical Dodge |  | 0.836769 | Skill 0.333611, Jump 0.094234, Riposte 0.250000 |
| Back Critical Dodge |  | 1.005710 | Skill 0.494283, Jump from montage start, Riposte 0.500000 |

A connected Ace Sweep, QTE or Cannon leg adds 0.297 s, 0.210 s or 0.020 s
respectively to finite action progress, once per packet.

The saved October 18 player export and the current Haniel export bind
`GA_Haniel020_PerfectEvade` to `PerfectEvadeFront` or `PerfectEvadeBack`.
The manifest identifies packages but has no client build ID.
Their `BP_JumpSection` windows name `Atk` on that
ability. The simulator projects their 15 and 30 frame thresholds at 60 fps
and treats the ends at 0.992028 and 0.999802 s as exclusive. The client also
serializes a 0.033 s transition delay. Its relationship to the buffered
press and the first frame of `Atk` remains unresolved. The simulated
Riposte starts on the admitted tap. The ordinary `GA_Haniel_Evade` selects
`Haniel_evadeforward` and `Haniel_evadeback`. The current Global montages
in `020_haniel_1/animation/Skill` supply the ordinary `BP_CanBreakSkill`
Skill, Jump and AnySkill openings above. Normal and Burst use AnySkill.
The front `MeleePre` and back `Melee1` jump sections leave the native
section selection and delay unresolved. The front Critical Dodge's
`Falling` gate does not establish the initiation timing of an authored Plunge.

`char_Haniel_skill_perfectattack_Montage` has a Jump/Skill notify at the
start in addition to the later 0.514085 s Move/Skill/Jump notify. The model
uses the nominal rate-one coordinate for the first window. The asset
serializes a 0.000100 s notify trigger offset. Native tick quantization
at montage start is unresolved. Before the
`Branch.1` projectile request at 0.400000 s, those voluntary inputs can
cancel the pending shot. The simulator resolves projectile travel at
emission, so a connected shot that already settled retains Haniel's
attribution and resources. The start event that grants evade protection
is separate from voluntary cancellation.

Direct swap uses completion fallbacks after the five grounded Normals,
entry Normal, both Dodge directions and outcomes, Riposte, Plunge and both
Cannon releases. Source timing provisionally uses Skill's Jump opening at
1229058 µs on the modeled caster clock. The separate `BP_CantChangePlayerNS` ranges on Burst
and QTE end at 4.037446 and 1.112165 montage seconds. Burst
`StartLimitChangePlayer` and the inherited QTE start lock also apply.
The Burst cinematic releases at 4.237614 s. The direct switch keeps the
4.240809 s Burst and 1.177904 s QTE completion fallbacks while the full
native restriction release rule remains unresolved. A connected QTE
projects both its lock and completion through the same 0.210 s action
pause. Forced interruption removes the interrupted montage's switch
restriction, and the shared World switch cooldown is checked separately.
Skill and Burst retain their committed cooldown rules. Hootie, Ace, and
already launched Cannon lineage follow their own lifetimes off field.

- A Basic input inside its modeled section window or at ordinary recovery
  advances the five-stage chain. It loops after stage five. Idle, another
  action or field exit resets it. An admitted interrupt or cancel removes
  unissued contacts and notifies.
- Skill cooldown starts 0.684620 s into the cast and lasts 20 s, or 16 s
  with A6. An interruption before that marker starts a 3 s cooldown.
  Burst pays its cost and starts its 20 s cooldown at commitment.
- Both `GA_Haniel_Evade` transitions require `Buff_ExtremeEvade`. At unit cost, a [paid Critical Dodge](../../shared/energy-and-gauges.md#account-stamina) takes stamina from 20 to 5 and back to 20. Success arms
  one tap Basic replacement for its direction's section window. Another
  admitted action, forced interruption or field exit clears it. An
  authored successful parry during a paid Dodge arms the modeled response
  after 0.02 s and uses ordinary recovery when no Critical Dodge window
  applies.
- Plunge requires authored descent time and a height fraction `h` in
  `[0, 1]`. Its coefficient is multiplied by `1 + h`.
  `GE_Player_Haniel_Airattack_Damage` carries both
  `State.Damage.Branch.AirAttack` and `State.Damage.Melee`. Gear checking
  the latter applies even though the packet retains category X. A qualifying
  reaction switch into Haniel spends the outgoing actor's 100 Cycle and
  selects one QTE.

### Incoming damage

The [simulator ignores these client immunity windows](../../shared/incoming-damage-harness.md#scope-of-scripted-hits).

- `GA_Haniel_Evade` and `GA_Haniel020_PerfectEvade` use the [shared Dodge windows](../../shared/incoming-damage-harness.md#immunity-and-field-exit). Neither removes protection on ability exit, so Jump and Skill preserve the deadline.
- Ace Sweep grants `Buff_ExtremeEvade_Property_Long` on `Melee.2` at entry until cancellation, recovery or 1 s. `Atk` lacks `Common.EndAbilitySkill` and `BP_TriggerEndAbilityEffect` at 0.625986 s has no confirmed removal binding. A miss ends protection at 0.957007 s. A hit takes 1.254007 s, so protection expires first.
- QTE inherits `GA_QTEBase` immunity. Burst uses `Buff_FemaleUltraSkill_ImmunDam`. Interruption or `Common.EndAbilitySkill` ends protection at or before 1.165357 and 4.237614 montage seconds respectively. QTE contact delays removal to `1.165357 + 0.210 = 1.375357 s`. Burst's earlier `EndAbilitySkill1` has a different tag.

### Paranormal Cannon

A stationary hold on Normal 1 of at least 0.2 s preserves the Normal 1 hit
and enters charge. A full shot fires at 1.061263 s and has 1.211743 s base
recovery. During Ace, release at charge progress strictly between 0.4 s and
0.5 s can shorten the shot. An earlier release waits until 0.400001 s of
charge progress. Fire and base recovery follow that gate by 0.044596 s and
0.195077 s. The Jump gate is 1.220839 s from input for a full shot and
0.204172 s from the release gate for a shortened shot. The shortened
`End` section establishes a new action-clock origin at release.

The primary hits the first living dummy. Cannon reads Plot Armor at firing
as its ricochet limit and keeps all stacks. Each ricochet takes the first
living dummy other than the previous anchor, then deals one area hit. It
stops when no eligible anchor remains.

## Relative combat timer binding

Burst commitment opens a cinematic pause. The model releases it at
4.237614 montage seconds on `Common.EndAbilitySkill` in
`char_Haniel_skill_ultraskill_Montage`. Cancellation or defeat clips the
pause. Hootie and Ace follow their own lifetimes. See [shared clock rules](../../shared/clocks-and-action-timing.md).

## Hootie and Paranormal Ace

- Skill creates one Hootie after the second startup hit, with a fallback
  spawn on a miss. The summon lasts 8 s, or 12 s with A2. Recasting
  refreshes its lifetime and aura while keeping Harmony progress and its
  grant cooldown. Expiry clears both Harmony values.
- Positive direct hits by the current living active actor grant one Harmony
  stack, at most once per 0.5 s across all recipients. Four stacks trigger
  one Ensemble and reset Harmony to zero. Direct hits include replacement
  attacks such as Lilith's Normals and Cyclone. Gear, reactions, autonomous
  field pulses, periodic Rose Pact damage and Haniel's own summon and
  follow-up packets do not feed it.
- Burst grants 10 s of Paranormal Ace and pauses Hootie's remaining
  lifetime. Each Ensemble during Ace also triggers Symphony and replaces
  one nonstacking 3 s token. The next positive active direct hit on a
  surviving target spends it and adds one Haniel-owned packet. The token
  follows the active actor and can outlast Ace. A4 applies when Haniel
  both triggers Ensemble and lands the consuming hit.
- Hootie and Ace give separate additive flat ATK auras to the team. Each
  snapshots Haniel's weapon-inclusive base ATK times
  `(9 + effective talent level) / 100`, using Skill for Hootie and Burst
  for Ace. Hootie, Ace, the token and Plot Armor persist off field and
  clear on Haniel's defeat or combat exit.

## Passives and awakenings

The [shared automatic purchase rule](../../shared/character-progression.md#character-passives)
applies at the required breakthrough stages.

### It's Friendship! (B2)

When the last Nova expires naturally on a living target, each ally gains
flat ATK equal to 8% of Haniel's weapon-inclusive base ATK captured at
combat entry. The target loses half the accepted gain. The cumulative
gain per ally is capped at 16% of Haniel's captured base ATK across all
targets, and each target can lose up to 20% of its initial ATK. The model
reduces the grant proportionally at the target cap. A reached extraction
requires explicit dummy `original_atk`. Zero yields no drain. The ledger
persists through Haniel's defeat and rolls back on her combat exit.

### It's Bond! (B4)

Ensemble grants one Plot Armor stack, or two during Ace. Symphony grants
none. Plot Armor caps at four, or six with A1, and persists after Hootie
expires. Scripts may preload it with `start_plot`. Live counters are
`.haniel.res.plot` and `.haniel.res.harmony`.

| Effect | Implemented behavior |
| --- | --- |
| A1 | Raises the Plot Armor and Cannon ricochet caps to six. |
| A2 | Extends Hootie by 4 s. |
| A3 | Gives Haniel +20 percentage points of Crit Rate during Ace. |
| A4 | Adds 100 percentage points of damage bonus to the qualifying Enhanced Hootie packet. |
| A5 | Gives Haniel +30 percentage points of Psyche DMG bonus during Ace. |
| A6 | Subtracts 4 s from the full Skill cooldown. |
| R3 | Adds one talent level to Normal, Skill and Burst, including their derivatives. Support talent is separate. |
| R6 | Gives the team +12 percentage points of Crit DMG during Ace. |

A1–A6 follow the selected effect IDs. R3 and R6 depend on the count of
selected effects.

In the current Global `GE_Player_Haniel_UltraSkill_Extra_Damage`,
`CustomApplicationModifierInfos[0]` requires `Con_Haniel_Lv4` and adds
`DT_HanielEffectFigure.Haniel_Level4_Up` (1.0) to `DamageUpGeneralBase`.
With only A5's 30% Psyche bonus and A4, a level 8 Enhanced Hootie uses
0.514 × (1 + 0.30 + 1) = 1.1822 × ATK before other zones. The English
and Chinese `GA_Haniel_star4_des` describe the owner conditions.

## Model limits

- The simulation uses exported montage markers, zero flight time and
  all-in-range stationary dummies. Native travel, ricochet target choice
  and effective hitstop or cancel timing remain unverified. Move and
  approach inputs have no Haniel-specific source lowering.
- Harmony's positive direct-hit filter and the token's consumption order
  are simulator rules. The Ace cue emits `UltraSkill_Extra_Damage`.
  The carrier also names a conditional `Skill1_Damage` effect. No
  additional hit is modeled because separate delivery is unconfirmed.
- Friendship uses the native 8%/50% ratios and 16%/20% caps. The native
  behavior at the target cap and the exact callback order at Nova end
  remain unverified. Parry admission likewise depends on an authored
  outcome during Dodge.
