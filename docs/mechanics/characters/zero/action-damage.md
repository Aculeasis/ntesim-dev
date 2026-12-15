# Zero

`character:1046` · Cosmos · Extra hits and automatic Support

[Damage](#energy-esper-cycle-and-break) · [Timing](#action-delivery) · [Effects](#automatic-support-bounded-executable-model) · [Limits](#unimplemented-execution-paths)

[Client evidence](evidence.md)

## Energy, Esper Cycle and Break

The following totals use the current executable packet multiplicities and
unmodified resources. Break is per hit recipient, with Break efficiency 1.
The ultimate energy values are raw, before recipient efficiencies and carry.

| Action | ATK at talent 8 | Raw Ultimate Energy | Esper Cycle | Raw Break |
| --- | ---: | ---: | ---: | ---: |
| Five Normal inputs, nine packets | 5.786 | 16.900 | 28.101 | 3.401 |
| Appraise and Engrave, four packets per recipient | 5.142 | 8.801 | fills to 100 at admission | 1.800 |
| Extra hit, standard / with A6 | 2.000 / 3.000 | 0 | 0 | 0 |
| Divide by Zero, seven packets | 8.570 | 0, costs 100 | 0 | 1.501 |
| Support, two packets | 3.428 | 7.700 | 0 | 2.500 |
| Critical Riposte | 2.571 | 3.800 | 6.300 | 2.500 |
| Plunge, before height bonus | 1.114 | 3.300 | 5.400 | 0.700 |

Normal hits use the source `HeterochromeAdd` values and the shared per-owner
Cycle ledger, including efficiency, fractional carry, cap and overflow.
`Cau_Female051SkillAddCharge` calls `AddHeterochromeValue` with the 100-point
`Female051_SkillEnergy` row. Zero's 1046 Skill inherits the hybrid-server
activation component from `GA_Female051_Skill`, which requests this carrier
and the A2 energy carrier on activation. Skill fills Zero's own Cycle pool to
100 on admission, including semantic Hotori replay. The fill preserves prior
fractional carry. The packet table also lists 14.599 `HeterochromeAdd` for the
four hits, which the model leaves out because the cast already fills the pool.
Eligible outgoing switches pay 100.

Normal, Skill, Support, Critical Riposte and plunge hit energy use the client's `ChargeAdd` data and
all six Cosmos team relation coefficients of 0.6. The model grants the living
source 1.0 and other living recipients 0.6, each with their own Charge
Efficiency, carry and overflow. Ordinary hit eligibility uses positive
actual HP loss. Each multi-target packet grants this energy once from its first damaging recipient.
A2 energy is a separate self grant.

## Action delivery

Each armed request uses the [primary-first box limit](../../shared/dummy-targets.md#recipient-caps) at scheduling. Actual client ordering is unmeasured.

- Normal uses `DamageRange_Male046_Melee1` through `Melee7` (both second-stage contacts use `Melee2`) and `DamageRange_Female051_Melee9` for the fifth stage. Plunge uses `DamageRange_Female051_Melee1`, Riposte `DamageRange_Female_ExtremEvade`.
- Skill.1–3 each use `DamageRange_Female051_Skill1`. The `PlayerFemaleSkill4New` spawn container uses `DamageRange_Female051_Skill4`. Its sphere radius and event-target flag leave the inherited cap intact. One actor trigger can reach ten dummies. The extra hit still has its own one-per-cast limit.
- Each Burst contact uses its corresponding `DamageRange_Female_UltraSkill1` through `UltraSkill4` box. Both Support requests use `DamageRange_Female_QTE`. For eleven living dummies, seven Burst requests give 70 hits and two Support requests give 20.

### Contacts

- Normal advances through 1/2/3/2/1 packets over five admitted inputs. Another ability and field exit reset the chain. Explicit timings settle stage packets together and reset after an idle gap greater than two seconds. Source timing uses the section windows and separate contact offsets below. `DT_GameplayAbilityTipsData.GA_Female046_Melee` lists one `Melee8` coefficient for stage five. The nine reached rows sum to 28.101 Cycle, consistent with the native `MeleeMale_Heterochrome_Show` tooltip value of 28. The ability map also references a separate `Melee8_1` effect with no damage-table row. Its separate runtime purpose remains unverified.
- Skill swings three times, then its cannon applies Skill4. Each swing and the cannon use their own capped request. The first connected target below Zero's level gets one extra hit. A1 also admits equal-level targets and adds 75% DEF ignore. A6 upgrades the extra hit from 200% to 300% ATK. Explicit requests settle the four contacts at the configured primary impact time. Source timing uses separate direct event coordinates and the cannon actor's spawn request.
- Burst delivers packets 1/2/2/2/2/3/4 to each selected dummy. The explicit model groups by target with the aim first at the configured primary impact time. Source timing orders each packet by its montage event.
- A paid `zero dash[critical=true]` arms one Critical Riposte for the next `zero attack`. `zero jump` enables one `zero plunge[airtime=500ms,height_bonus%=1/2]`. Airtime defines landing, and the declared height bonus multiplies the landing coefficient by `1 + bonus`, up to twice base damage. The two attacks share the Normal talent and the ten-recipient limit. Break settles per target. Energy and Cycle each grant once per cast.
- `char_m_PerfectEvadeAtk` maps `Melee.1` to Riposte at 217,569 µs and AnySkill at 1,026,147 µs. `char_m_skill_airattack_end_Montage` maps `AirAttack.1` to plunge at 66,275 µs and AnySkill at 216,592 µs after authored airtime. The simulator uses these nominal coordinates at rate one and adds the source hitstop projection to the on-field caster's recovery once on positive damage. Other casts, new inputs and field exit clear unused opportunities.
- Canonical Skill and Burst use the 16- and 15-second cooldowns from inherited `GA_Female_051_Skill` and `GA_Female_051_UltraSkill` rows in `CoolDwonCurveTable`. The simulator starts those cooldowns at admission.

### Follow-up inputs

Source rotations and scheduled source replay use the nominal armed 046 montage
coordinates. The timings below use each reached
section's rate-one origin. Native play-rate modifiers and buffered press
arbitration remain unmeasured.

- `BP_JumpSection` connects Normal1–4 at 282772, 482540, 764884 and 750262 µs using the 60-frame convention. The corresponding windows close at 1010043, 1516840, 1761917 and 2510935 µs. After the section window, a Normal restarts through the broad gate. Normal5 restarts at 916762 µs. Skill and Burst use the five AnySkill gates at 998012, 1500388, 1750381, 2497885 and 916762 µs. Jump has separate markers at 281968, 215478, 716334, 634539 and 566360 µs. A Jump during Normal2 can keep the earlier hit and remove the later unissued direct montage request. Dash and direct swap keep the existing completion fallback.
- Armed Skill uses the 1640747 µs Jump and AnySkill gate for established ability inputs. The direct switch opens at 500000 µs by an explicit simulation assumption. The fourth request spawns `DamageActorFemale051Skill4` through `PlayerFemaleSkill4New` at 1131924 µs. After an admitted early switch, the simulator still schedules the cannon at that request with Zero's original cast and clock. The AnySkill notify and short evade-block carrier do not supply a measured swap time. Native initialization and the cannon's lifetime after a switch remain unmeasured.
- Burst uses AnySkill and Jump at 4169685 µs. The inherited 051 pause component releases at `Common.EndAbilitySkill`, 4167317 µs, while the separate `BP_CantChangePlayerNS` prohibits switching until 4169965 µs. The switch still requires the team cooldown. All seven modeled damage requests precede these gates. The 1648919 µs floating actor request is separate from those packets.
- Ordinary front and back Dodge grant Skill at zero. Jump opens at 82544 or 164091 µs and the Burst gate at 383099 or 382701 µs, respectively. In the authored successful Critical Dodge model the current time selects the appropriate PerfectEvade section. It opens Skill at 333716 or 333252 µs, Jump at 82544 or zero, and Burst at 1002075 or 1001267 µs. The `MeleePre` and `Atk` jumps have direction-specific frame, section and delay predicates. Native success timing and the `fDelayTriggerTime` interaction remain unresolved, so the existing Dodge-to-Normal and Dodge-to-Riposte fallback is used. A direct swap after either Dodge keeps its completion policy.
- In the reached `Atk` Riposte section, Skill and Jump open at zero. They can stop the pending 217569 µs `Melee.1` direct request before it is issued. An already due or delivered contact keeps its causal order and grants its ordinary resources. The inherited protection has its own deadline below. The `Melee1` jump and direct swap retain completion because the delay consumer and switch admission have no established earlier binding. Burst still uses AnySkill. A plunge continues to use its authored airtime, the established landing-section input window and the existing per-contact pause; the `AirAttack`/loop entry and landing gates are separate.
- Unqualified Appear and the separate parry and airborne entry routes are outside the current entry implementation. `Appear` and `Appear_Parry` use inherited selector conditions and different `SwitchRole` and follow-up markers. The armed montage observations do not apply to the unarmed or boss-specific ability variants. No modeled charged or held Zero branch consumes those variants.

`BP_TriggerEndAbilityEffect` supplies additional montage markers. Its protected
native consumer leaves the distinction between an end-effect request, ending the
ability and direct switch admission unresolved. Normal, Skill and Burst
contacts continue to use their existing source offsets without a new hitstop
projection. Riposte and plunge apply their existing positive-contact projection
once on the caster. Explicit Normal, Skill and Burst requests use the caller's
timings. Admission commits the ability's cost and cooldown on either route.

## Incoming damage

The [simulator ignores these client immunity windows](../../shared/incoming-damage-harness.md#scope-of-scripted-hits).

The 046 components inherit the 051
`HTGAComponent_AddOrRemoveGE` bindings. These windows exclude their endpoints.

- Evade and declared Critical success use the shared [Dodge windows](../../shared/incoming-damage-harness.md#immunity-and-field-exit). Evade removes any previous `Buff_ExtremeEvade_Property`. Riposte enters the same PerfectEvade ability's `Atk` section. That jump removes detection, and the hit can remove `Buff_ExtemeEvde_AtkProperty`. Neither removes or renews the 800,000 µs property. The distinct `Property_Long` named at ability end is absent from the activation list.
- Armed Skill's `Common.Display` event at 681,949 µs requests the owner-only `Buff_Female046_SkillBeBreak`. Its 0.94 s duration ends at 1,621,949 World µs, before the 1,640,747 µs input gate. As for the cannon, the model assumes the redirected source montage continues after switching. The effect's Skill-finish listener requests a camera effect. Explicit laboratory actions lack a Display coordinate.
- Ultimate and Support add the infinite `Buff_UltraSkill_ImmuneDamage` on activation. The 051 Ultimate and the inherited `GA_QTEBase` component respectively bind removal to `Common.EndAbilitySkill` at 4,167,317 and 1,086,052 µs. An earlier committed replacement or field exit ends that protection. The separate `EndAbilitySkill1` and `BP_TriggerEndAbilityEffect` markers have no established removal binding for this effect.

## Relative combat timer binding

Source runs and their replays release the Ultimate pause at the 4167317 µs event from the inherited 051 binding. Explicit laboratory requests retain the action-completion fallback. See [shared clocks](../../shared/clocks-and-action-timing.md).

## Passives, awakenings and resonance

| Effect | Current combat model |
| --- | --- |
| Appraiser, Breakthrough 2 | Charge reaction heals the active recipient for 50% of a living Zero's base ATK through shared healing settlement. Native eligibility at full energy, exact application cadence and specialized Charge overrides remain open. |
| Anomaly Perception, Breakthrough 4 | All seven Divide by Zero packets gain +25% in the additive damage-bonus zone. The frozen `Buff_Female051_Passive2` applies `Female051_Pas2` to `DamageUpGeneralBase` with Zero's damage and Ultimate tags. |
| A1 Blooming Gaze | Extends the Skill extra hit to equal-level targets and gives the extra hit 75% DEF ignore. Without A1, only lower-level targets qualify. |
| A2 Finding the Calling | Admitted Skill grants Zero 8 base Ultimate Energy, scaled by live Charge Efficiency. The inherited Skill activation component requests the `ChargeExecution` effect, gated by the A2 carrier. The native settlement timing within activation remains unmeasured. |
| A3 Anomalies Record | +50 percentage points of Crit Rate on direct Burst packets. |
| A4 Undecided Factors | Add `min(base ATK × 0.001, 0.25)` to the same additive damage-bonus zone as Anomaly Perception, on direct Burst packets. |
| A5 Theopneustos | Zero gets +10% of base ATK for 20 World seconds on admitted Support. The native carrier listens to the owner's QTE-begin event. |
| A6 Deceptive Liberation | Replaces the usual 200% Skill extra hit with 300%. With A6 alone, the target still needs to be lower-level and the hit uses ordinary DEF. Overlapping native 200% and 300% requests need a combat trace. |
| Resonance 3 Discern | +1 talent level to Normal, Skill and Burst after any three awakening selections. |
| Resonance 6 Zero Display | A qualifying Blossom or Remora switch **into Zero** starts his QTE and gives the living party +12% ATK for 20 World seconds. The grant refreshes without stacking. The [entry check](../../../../crates/content/src/simulation/tests/source_queries.rs) distinguishes the incoming QTE from a switch paid by outgoing Zero and six selections from node six alone. |

The city passive affects gift affinity and is outside combat calculations.
Ordinary awakening effects use selected identities. Resonance depends on
the number of selected nodes. In line with other kits, the simulator treats
the two combat passives as purchased at their native breakthrough thresholds.
The installed `DT_CharacterAbilityConfig` lists the passive requirements.

## Automatic Support (bounded executable model)

Source `.zero.mods.support_atk` returns the remaining World seconds of the native
A5 Support ATK buff on a living Zero; `.zero.support_atk.active` reads the same
half-open interval. Known absent effects, including A0, read zero. Native Support
commitment grants 20 s; field exit preserves its deadline and queries never grant
or refresh it.

The incoming reaction-qualified switch admits Zero's two-packet QTE.
The reached `QTE` section of `char_male_skill_qte_Montage` requests QTE1 at
0.633333 s and QTE2 at 0.883333 s. Source timing projects the ordinary
AnySkill/Jump gate at 1.033333 s and the explicit switch prohibition through
0.950000 s, with separate World switch cooldown. The later
`Common.EndAbilitySkill` request at 1.086052 s targets an inherited cleanup
component for the conditional QTE time actor. That actor's native admission,
clock and impact on the first successful switch remain unmeasured. Explicit
packet requests retain the 0.100 s and 0.350 s delivery and 0.600 s automatic
entry recovery model. Both Cosmos/category-H
packets use the ten-recipient limit above. Each reads live owner/target stats,
retains the entering switch's command and Support origin, and uses the actual
admitted talent coordinate. Explicit laboratory switching preserves its queued
packets. In source timing, both direct contacts precede the switch gate.
Source defeat cancels pending hits.

The 1046 rows give 2.899 + 4.801 = **7.700** raw Ultimate Energy per cast, zero
Cycle and **2.500** Break per target. One energy group per packet grants once from its first positive
recipient, including when target zero is defeated or immune. The shared model
grants the source 1/1 and eligible teammates 3/5, with separate recipient efficiency,
carry, capacity and overflow. Resonance 3 upgrades Normal, Skill and Burst. A5 still grants
10% of Zero's base ATK once on admission before both hits.

The [shareable script](../../../../examples/zero-support-cycles.nte) admits three
continuing entries at 0/15/30 s without resets. At 1000 ATK with no other bonuses, level
1 hits are 753/1247 and level 8 hits 1291/2137; A5's live 1100 ATK gives
1420.1/2350.7 at level 8. Three casts grant Zero 23 with carry 1/10, and a teammate
13 with carry 43/50, independent of two-target fanout. Strict policy preflights
the owner model and every follow-up before any Support resources, cooldowns,
buffs or packets commit.

## Unimplemented execution paths

- The unarmed moveset and fantasy boss Burst have serialized packets. The
  client includes an explicit `UltraSkill_UnArmed_pvp` variant and files the
  fantasy Burst under Fantasy/Decorations. Admission of the generic unarmed
  actions in ordinary combat remains unverified. The unarmed Skill stamina
  request is documented in [client evidence](evidence.md#unarmed-skill-stamina-request).
