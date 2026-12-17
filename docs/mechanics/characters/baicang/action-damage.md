# Baicang

`character:1023` · Incantation · Power Words and domain

[Damage](#damage-and-gauges) · [Timing](#actions-and-timing) · [Effects](#power-words-and-domain) · [Limits](#verification-limits)

Native owner `character:1023`, Incantation. Values come from the installed client's `DT_SkillDamageData`, `DT_CangEffectFigure`, `1023AwakenEffect`, cost and cooldown tables, and the bound ability, montage and actor assets. [Consumed damage rows](../../../../crates/data/src/native_damage/cang.rs)

## Damage and gauges

Coefficients multiply live ATK and are shown at talent level 1. Normal talent covers Normals, holds, plunge, Riposte, Skia and Fadia. Derived Skills share the Skill talent. Words and domain ticks use Burst talent. Support has its own talent.

| Packet | Count | ATK | Energy | Cycle | Break |
| --- | ---: | ---: | ---: | ---: | ---: |
| Normal 1 | 1 | .475 | 2.257 | 3.771 | .449 |
| Normal 2 | 1 | .423 | 2.009 | 3.356 | .400 |
| Normal 3 | 1 | 1.190 | 5.656 | 9.448 | 1.125 |
| Normal 4 | 3 | .251 | 1.193 | 1.993 | .237 |
| Normal 5 | 1 | .863 | 4.099 | 6.846 | .815 |
| Formless or Unrestrained, direct | 1 | .660 | 3 | 5 | .600 |
| Formless or Unrestrained, explosion | 3 | .220 | 0 | 0 | 0 |
| Plunge | 1 | .418 × (1 + height bonus) | 1.9 | 3.2 | .400 |
| Critical Riposte | 1 | 1.440 | 3.6 | 6 | 2.500 |
| Support | 1 | 2 | 5 | 0 | 2.500 |
| Default Skill | 1 | 1.2 | 3.4 | 5.6 | .700 |
| Silenced Thought, missile | 3 | 1 | .837 | 1.4 | .175 |
| Silenced Thought, explosion | 1 | 1.2 | .837 | 1.4 | .175 |
| Such Crime | 1 | 2.8 | 3.4 | 5.6 | .700 |
| Burst expansion | 1 | 4 | 0 | 0 | 2.500 |
| Domain | 6, or 8 with A5 | .4 | 0 | 0 | 0 |
| Silence | 1 | 3 | 0 | 0 | 0 |
| Objurgate | 1 | 2 | 0 | 0 | 0 |
| Bless, initial / missiles | 1 / 2 | .3 / .15 | 0 | 0 | 0 |
| Skia assist | 3 | .675 | 2.3 | 3.8 | .500 |
| Fadia assist | 1 | .930 | 3.1 | 5.2 | .600 |

A complete Normal chain gives **17.600 Energy, 29.400 Cycle and 3.500 Break**. Silenced Thought gives **3.348 Energy, 5.600 Cycle and .700 Break**. A packet grants Energy and Cycle once on positive HP loss across any eligible recipients. The owner gets the raw Energy amount and each eligible teammate gets 60%, scaled by each recipient's own Charge Efficiency. Cycle belongs to the owner. Break applies per eligible dummy. [Energy](../../shared/energy-and-gauges.md), [Cycle and Break](../../shared/cycles-and-break.md)

[Primary-first caps](../../shared/dummy-targets.md#recipient-caps) are 12 for Normal, hold, plunge, Riposte, Support and Skia/Fadia attacks and 20 for default Skill, Such Crime, Objurgate and Burst expansion. Silenced Thought and Silence/Bless damage stay with their locked or marked target. Objurgate is ground-bound AoE and survives its original target's defeat. At activation it gives the original living mark priority. The periodic domain uses all eligible dummies.

The packet table labels plunge and Riposte `X` and `Z` and binds Such Crime's damage row to `GA_Cang_SkillA`. Such Crime still runs the SkillB section of the shared Skill. The damage effects' `InheritableAssetTags.CombinedTags` give plunge both `State.Damage.Branch.AirAttack` and `State.Damage.Melee`. Domain ticks carry both `State.Damage.UltraSkill` and `State.Damage.Dot`.

## Actions and timing

Offsets are seconds of montage progress except where an actor or World-time delay is specified. The causal clock applies successful-contact pauses once per packet group. Normal 1/2 lose .0297 s each. Normal 3 loses .0603 s starting .04 s after contact. Each Normal 4 and Normal 5 hit loses .0297 s starting .033 s after contact. Their damage effects specify `HitPauseData.DelayTime` and `AttackDilationTime` of .033 s each at rate .1. Normal 5 can therefore Jump at .381923 s before its pause begins at .364066 + .033 = .397066 s. Formless loses .07 s per distinct contact time, Riposte .297 s, and Support .21 s. Released actors and projectiles continue on their own clocks. [Owner clock](../../../../crates/content/src/characters/baicang/clock.rs)

| Action | Hit or producer | Base recovery |
| --- | --- | ---: |
| Normal 1–3 | .184377 / .199754 / .166255 | .894024 / .810577 / 1.158387 |
| Normal 4 | .133698, .416531, .649926 | 1.498441 |
| Normal 5 | .364066 | .790579 |
| Formless | Release + .416667 direct and actor emission, then .25 s to three explosions | Release + 1.341224 |
| Unrestrained | Release + .251127 direct, actors at .150174/.167079/.183235 plus .45 s | Release + 1.329568 |
| Default Skill | .018070 emission plus .65 s | .961682 |
| Silenced Thought | .216575/.216581/.216684 missiles, first application plus .3 s to explosion | .974591 |
| Such Crime | .016652 emission plus .65 s | .971565 |
| Burst | 2.664744 domain, 2.665367 expansion | 2.871112 |
| Critical Riposte | Hit and Bless request at .166667 | .844373 |
| Support | 1.000358 | 1.356945 |
| Plunge | Authored landing delay plus .049876 | Landing + .198548 |
| Skia assist | .378030 emission plus .2/.28/.36 s | .399466 |
| Fadia assist | .633912 after autonomous admission | No input lock |

- The five Normal stages reset on other actions, field exit or a gap greater than two seconds after recovery. The separate Bless counter survives those transitions. Normal 1–3 admit Skill at progress .349194/.349490/.417695.
- `attack[hold=0.2]` selects Formless after Normal 1/2 or Unrestrained after Normal 3. After an admitted dodge, movement intent selects the vertical route. The model adds the authored hold duration before release. Dodge costs 15 stamina and has a .9 s cooldown. Its .35 s immunity is [client-only](../../shared/incoming-damage-harness.md#scope-of-scripted-hits). A declared Critical Dodge arms one Riposte. `plunge` requires an authored landing delay and height bonus in [0, 1].
- A hold branch selects Such Crime. A dodge selects Silenced Thought. The latest qualifying route wins and the derived choice expires two seconds after recovery or reset. Jump and interruption can reset a live choice only. All three Skill forms use a 14 s cooldown. Explicit Jump uses the selected action gate. An interruption drops unreleased deliveries. Before a Skill producer emits, interruption starts the 3 s cancel cooldown. Spawned attacks and committed costs survive.
- Qualified Support spends 100 of the outgoing actor's Cycle. The Skia entry and ordinary Support share entry selection. A qualifying ordinary Support takes precedence over Skia's special attack. Lacrimosa's jump can accompany Support.

### Follow-up inputs and direct switches

The three independent `Cang_SkillA` events `Skill.2`, `Skill.4` and `Skill.5` have `LinkValue` .21657524, .21658088 and .21668372 s. Rounding each montage coordinate to microseconds places the final two requests 6 and 109 µs after the first. The `Cang_QTE` animation and inherited `GA_QTEBase` configuration bind Support's switch limit.

The following values are montage seconds before causal pause. The owner tracker projects pauses once they have a cause. Buffered input is modeled as an admitted press at the eligible gate. Native queue acceptance before that gate and callback order within a client frame remain unmeasured.

| Outgoing section | Jump | Skill | Grounded Normal continuation |
| --- | ---: | ---: | --- |
| `Melee1` / `Melee2` | .223008 / .217669 | .349194 / .349490 | Completion fallback |
| `Melee3` / `Melee4` | .188398 / .148623 | .417695 / completion | `Melee4` at .517241 / `Melee5` at .968230 |
| `Melee5` | .381923 | Completion | Restart at completion |
| `Branch1` / `Branch2` | Release + .436294 / .300989 | Completion | `Melee3` at release + .636202 / `Melee4` at release + .770505 |
| `Skill` / `SkillA` / `SkillB` | .249464 / .247532 / .247532 | Completion and cooldown | Completion |
| `FrontEvade` / `PerfectEvadeFront` | .082544 | 0 / .333141 | Completion |
| `Atk` after Critical Dodge | 0 | 0 | Completion |
| `AirAttackEnd` | Landing + .082917 | Completion | Completion |
| `QTE` / `AppearAtk` for Skia entry | 1.356945 / .399466 | Completion | Completion |
| `Default` Burst | 2.871112 | 2.871112 | Completion |

Grounded continuation uses the reached `BP_JumpSection` and its frame predicate. The two hold branches can enter the listed next Normal only while that section window is open. The first two Normals and Riposte also serialize `fDelayTriggerTime`, whose interaction with the frame predicate remains unresolved. The grounded gates apply to taps. Held attack entry retains the current completion rule because the hold checks use independent native release predicates. The movement marker does not bind a Dodge input. Back Dodge and an exact transition from Critical Dodge into Riposte remain outside these earlier gates. The Fadia assist acts autonomously and grants no input lock. Lacrimosa's entry effect affects the authored plunge profile and supplies no independent action deadline.

An early Normal 4 Jump removes only its later unreleased melee hit requests. The first hit and its already-scheduled delay to hit pause survive. An immediate Skill or Jump out of Riposte removes the unreleased hit and prevents Bless. Branch actors and Skill projectiles already emitted before their legal Jump continue with their own travel and owner. Forced interruption keeps its separate cooldown and producer policy.

`GA_Cang_UltraSkill` ends its `Default` switch limit at 2.866837 s, between cinematic release and the 2.871112 s general input gate. `GA_Cang_QTE` inherits the QTE switch lock and releases it at 1.189169 s, or 1.399169 s with a connected hit. Shared switch cooldown, incoming Support eligibility and ability readiness apply separately. Domain and Word timers continue after the switch. Skill, SkillA and SkillB provisionally use the Jump openings listed above on their reached clocks. Their original requests continue after a switch. Other direct switches use ordinary completion.

## Relative combat timer binding

`Cang_UltralSkill` fires `Common.EndAbilitySkill` at 2.854959 montage seconds. The simulator uses that marker as the global cinematic release. Active effects and their own clocks continue. [Shared clocks](../../shared/clocks-and-action-timing.md)

## Power Words and domain

- Every third connected Normal or hold input creates one Bless. Multi-hit or multi-target delivery counts once per input. Critical Riposte creates one Bless on the first connected target. In `Cang_PerfectEvadeAtk`, the zero-time `Melee.2` event applies `Buff_ExtremeEvade_Property_Long` to the owner. The `GA_Cang_PerfectEvade.EffectContainerMap` entry for `Melee.1` at .166667 s pairs the damage with `Buff_CangSkill_WordC`, which requests `Buff_Cang_SpawnWordMelee`. Both versions of `GA_Cang_Melee6_des` specify the hit trigger. Connected Silenced Thought, Support and the two damaging ETD-4 assists create Silence. Such Crime creates Objurgate. [Word implementation](../../../../crates/content/src/characters/baicang/words.rs)
- A new Word costs 3% of current HP, or 1.5% at or below half Max HP. The HP checks include both the 1 HP floor and the half-HP boundary, which the tooltip leaves ambiguous. Round nearest with ties upward and leave at least 1 HP. The owner's shared store holds three Words, or four with A3. Each expires after 15 s and a full store replaces the oldest.
- Burst spends 120 Energy and starts a 20 s cooldown. At its domain marker, stored Words activate in creation order. New Words during the domain activate immediately. The three Word actors start their own delays on field entry. Damage, healing and A1 callbacks use [World time](../../shared/clocks-and-action-timing.md) from activation, including when a cinematic or Hotori replay triggers the Word. Silence damages at +1.4 s, Objurgate at +1.2 s, and Bless at +1 s with two additional missiles at +1.3 s. Bless heals 5% of the owner's live Max HP once. Activated Words survive field expiry and switching. Owner defeat cancels their pending damage and healing.
- Domain ticks run every two World seconds from field start through its 12 s or 16 s endpoint. The last tick is included. Domain-dependent buffs expire at that endpoint. The periodic packet uses fixed 50% crit. Words and expansion use live crit.
- With the domain active, eligible damage can execute a surviving target strictly below 10% HP, or 5% for an authored Boss. At base, Baicang must own the damage and be active. R6 extends eligibility to party damage. The execute deals remaining HP as noncritical true damage.
- Once per domain, a lethal hit after shields leaves Baicang at 1 HP. The client also grants three seconds of immunity. Scripted follow-up damage still applies in the simulator. The field ends at the earlier of its existing deadline and the fatal hit plus three seconds. The simulator repays the recorded residual damage in ten installments, one each World second after field end. The debt survives switching and later fields and can defeat Baicang.

## Passives, Awakening and Resonance

Breakthrough controls B2 and B4. A1–A6 follow the selected effects. R3 and R6 depend on the number selected.

| Unlock | Combat effect |
| --- | --- |
| B2 Moderate Mischief | A new Word refreshes the aim target's existing Scorch for 15 s, preserving its source, snapshot and tick phase. Ordinary Scorch stays at cap 1. Zankou's extension can reach cap 3. |
| B4 Moderate Working | Adds 20% of base ATK to Baicang. Enables the three ETD-4 routes below. |
| A1 | Each triggered Silence adds 30 percentage points to the next Skill's damage bonus, up to four stored stacks. Each triggered Objurgate subtracts 4 s from the live Skill cooldown or banks one of four credits for the next Skill. Silence grants its stack at +1 s and Objurgate settles at +1.2 s after activation. |
| A2 | Each new Word adds 6% of base ATK for 10 s. Four independent timers are allowed, with the oldest replaced at cap. |
| A3 | The Word store holds four. |
| A4 | Each activated Word heals an additional 5% live Max HP at its first damage deadline. Bless heals 10% total. |
| A5 | Domain duration is 16 s and admits eight periodic hits. |
| A6 | Adds 30 percentage points of Baicang's CRIT Rate while the domain is active. |
| R3 | Adds one Normal, Skill and Burst talent level. |
| R6 | The living party gains 20% of base ATK and execute permission inside the domain. The stationary model places the party within the field. |

Skia's live state 38 enables a three-pulse entry with an independent 30 s cooldown. A living active Fadia at or below 20% Max HP enables an off-field attack and one heal of `2.7 × Baicang's live ATK` after the Word settles, on a separate 30 s cooldown. Lacrimosa's ordinary Evade exit can leave a 1.5 s entry tag. A qualifying Baicang switch then grants a .2 s jump effect with 1.2 movement multiplier. A later plunge uses its own authored landing profile.

## Verification limits

- The client gives montage coordinates, three Normal 4 event requests and three Silenced Thought projectile spawns. Exact in-game wall time, projectile travel, hitstop composition and the delayed explosion's observed delivery still require a combat trace. The simulated grouping gives 29.4 and 5.6 Cycle, consistent with the displayed 29 and 6.
- The Scorch cue rereads the current attack target. Its reapplication level, snapshot, phase and the interaction with Adler when the Word target differs remain simulator choices. The periodic domain's recipient cap is unconfirmed.
- Shared Word retention, oldest replacement and the per-input Normal counter use the selected model. The A4 heal is tied to `BP_CangSkillWordBase.ReceiveEndPlay` for destruction. The simulator uses the first damage deadline of an activated Word. Exact destruction time and eligibility on replacement or expiry remain unverified.
- Fadia's heal projectile emits at .633227 s, with travel and heal settlement unmeasured. The simulator settles the heal after the connected attack and Word. The damage asset configures .067 s of hit pause at rate .1 after .04 s. This pause remains outside the autonomous route because its interaction with field control is unverified. Readiness polling is unmeasured. The tooltip says below 20%. `GC_Cang_WorldPas_Fadia.Trigger Condition` checks non-increasing HP and uses `LessEqual_DoubleDouble` at statement 234, so 20% qualifies.
- Execute uses the authored Boss flag and default thresholds. The engine's encounter-specific threshold overrides and native fatal-debt settlement have no verified scenario inputs.
