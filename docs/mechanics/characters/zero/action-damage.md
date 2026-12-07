# Zero action and damage model

The simulator binds Zero to `character:1046` / `GA_Female046_*`.
The installed Global client was read on November 30, 2026. The selected damage,
energy and Break fields agree with the October 4 frozen 1046 rows.
Some old localization entries under `Female_SkillDes` describe different
passives. The relevant localization for the two implemented passive values is
`Female051_SkillDes`. English and Chinese copies provide a public cross-check
of the descriptions. [English](https://www.kaiden.gg/nte/characters/zero/)
[Chinese](https://www.ntestation.com/%E5%BC%82%E8%83%BD%E8%80%85%C2%B7%E9%9B%B6)

## Energy, Esper Cycle and Break

The following totals use the current executable packet multiplicities and
unmodified resources. Break is per hit recipient, with Break efficiency 1.
The ultimate energy values are raw, before recipient efficiencies and carry.

| Action | ATK at talent 8 | Raw Ultimate Energy | Esper Cycle | Raw Break |
| --- | ---: | ---: | ---: | ---: |
| Five Normal inputs, nine packets | 5.786 | 16.900 | 28.101 | 3.401 |
| Appraise and Engrave, four packets on the aimed dummy | 5.142 | 8.801 | fills to 100 at admission | 1.800 |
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
actual HP loss. A multi-target cannon or Support packet grants this energy
once from the first damaging recipient, as do the Riposte and plunge packets.
A2 energy is a separate self grant.

## Action delivery

- Normal advances through 1/2/3/2/1 packets over five admitted inputs. Another ability and field exit reset the chain. Explicit timings settle stage packets together and reset after an idle gap greater than two seconds. Source timing uses the section windows and separate contact offsets below. `DT_GameplayAbilityTipsData.GA_Female046_Melee` lists one `Melee8` coefficient for stage five. The nine reached rows sum to 28.101 Cycle, consistent with the native `MeleeMale_Heterochrome_Show` tooltip value of 28. The ability map also references a separate `Melee8_1` effect with no damage-table row. Its separate runtime purpose remains unverified.
- Skill swings three times on the aimed dummy, then its cannon applies Skill4 to every living in-range dummy in the simulator. The first connected target below Zero's level gets one extra hit. A1 also admits equal-level targets and adds 75% DEF ignore. A6 upgrades the extra hit from 200% to 300% ATK. Explicit requests settle the four contacts at the configured primary impact time. Source timing uses separate direct event coordinates and the cannon actor's spawn request.
- Burst delivers packets 1/2/2/2/2/3/4 to every living dummy. The explicit model groups by target in ascending index order at the configured primary impact time. Source timing orders each packet by its montage event.
- A paid `zero dash[critical=true]` arms one Critical Riposte for the next `zero attack`. `zero jump` enables one `zero plunge[airtime=500ms,height_bonus%=1/2]`. Airtime defines landing, and the declared height bonus multiplies the landing coefficient by `1 + bonus`, up to twice base damage. The two attacks use Normal talent and hit every living in-range dummy. Break settles per target. Energy and Cycle each grant once per cast.
- `char_m_PerfectEvadeAtk` maps `Melee.1` to Riposte at 217,569 µs and AnySkill at 1,026,147 µs. `char_m_skill_airattack_end_Montage` maps `AirAttack.1` to plunge at 66,275 µs and AnySkill at 216,592 µs after authored airtime. The simulator uses these nominal coordinates at rate one and adds the source hitstop projection to the on-field caster's recovery once on positive damage. Other casts, new inputs and field exit clear unused opportunities.
- Canonical Skill and Burst use the 16- and 15-second cooldowns from inherited `GA_Female_051_Skill` and `GA_Female_051_UltraSkill` rows in `CoolDwonCurveTable`. The simulator starts those cooldowns at admission.

### Follow-up inputs

Source rotations and scheduled source replay use the nominal armed 046 montage
coordinates from the October Global bundles. The November 30 ability exports
retain the same montage references. The timings below use each reached
section's rate-one origin. Native play-rate modifiers and buffered press
arbitration remain unmeasured.

- `BP_JumpSection` connects Normal1–4 at 282772, 482540, 764884 and 750262 µs using the 60-frame convention. The corresponding windows close at 1010043, 1516840, 1761917 and 2510935 µs. After the section window, a Normal restarts through the broad gate. Normal5 restarts at 916762 µs. Skill and Burst use the five AnySkill gates at 998012, 1500388, 1750381, 2497885 and 916762 µs. Jump has separate markers at 281968, 215478, 716334, 634539 and 566360 µs. A Jump during Normal2 can keep the earlier hit and remove the later unissued direct montage request. Dash and direct swap keep the existing completion fallback.
- Armed Skill uses the 1640747 µs Jump and AnySkill gate for established ability inputs. The direct switch opens at 500000 µs by an explicit simulation assumption. The fourth request spawns `DamageActorFemale051Skill4` through `PlayerFemaleSkill4New` at 1131924 µs. After an admitted early switch, the simulator still schedules the cannon at that request with Zero's original cast and clock. The AnySkill notify and short evade-block carrier do not supply a measured swap time. Native initialization and the cannon's lifetime after a switch remain unmeasured.
- Burst uses AnySkill and Jump at 4169685 µs. The inherited 051 pause component releases at `Common.EndAbilitySkill`, 4167317 µs, while the separate `BP_CantChangePlayerNS` prohibits switching until 4169965 µs. The switch still requires the team cooldown. All seven modeled damage requests precede these gates. The 1648919 µs floating actor request is separate from those packets.
- Ordinary front and back Dodge grant Skill at zero. Jump opens at 82544 or 164091 µs and the Burst gate at 383099 or 382701 µs, respectively. In the authored successful Critical Dodge model the current time selects the appropriate PerfectEvade section. It opens Skill at 333716 or 333252 µs, Jump at 82544 or zero, and Burst at 1002075 or 1001267 µs. The `MeleePre` and `Atk` jumps have direction-specific frame, section and delay predicates. Native success timing and the `fDelayTriggerTime` interaction remain unresolved, so the existing Dodge-to-Normal and Dodge-to-Riposte fallback is used. A direct swap after either Dodge keeps its completion policy.
- In the reached `Atk` Riposte section, Skill and Jump open at zero. They can stop the pending 217569 µs `Melee.1` direct request before it is issued. An already due or delivered contact keeps its causal order and grants its ordinary resources. The inherited evade protection is a separate effect request. Its exact defense window stays outside this input model. The `Melee1` jump and direct swap retain completion because the delay consumer and switch admission have no established earlier binding. Burst still uses AnySkill. A plunge continues to use its authored airtime, the established landing-section input window and the existing per-contact pause; the `AirAttack`/loop entry and landing gates are separate.
- Unqualified Appear and the separate parry and airborne entry routes are outside the current entry implementation. `Appear` and `Appear_Parry` use inherited selector conditions and different `SwitchRole` and follow-up markers. The armed montage observations do not apply to the unarmed or boss-specific ability variants. No modeled charged or held Zero branch consumes those variants.

`BP_TriggerEndAbilityEffect` supplies additional montage markers. Its protected
native consumer leaves the distinction between an end-effect request, ending the
ability and direct switch admission unresolved. Normal, Skill and Burst
contacts continue to use their existing source offsets without a new hitstop
projection. Riposte and plunge apply their existing positive-contact projection
once on the caster. Explicit Normal, Skill and Burst requests use the caller's
timings. Admission commits the ability's cost and cooldown on either route.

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
| Resonance 6 Zero Display | When Zero triggers a Cosmos Esper Cycle, the team gains +12% ATK for 20 World seconds. The client carrier listens to Zero's own QTE-begin event. The simulator uses that event on a qualifying incoming Blossom or Remora switch. The buff refreshes without stacking. |

The city passive affects gift affinity and is outside combat calculations.
Ordinary awakening effects use selected identities. Resonance depends on
the number of selected nodes. In line with other kits, the simulator treats
the two combat passives as purchased at their native breakthrough thresholds.
The installed `DT_CharacterAbilityConfig` lists the passive requirements.

## Automatic Support (bounded executable model)

Source `.zero.mods.support_atk` returns the remaining World seconds of the native
A5 Support ATK buff on a living Zero; `.zero.support_atk.active` reads the same
half-open interval. Known absent effects, including A0, read zero. Native Support
commitment grants 20s; field exit preserves its deadline and queries never grant
or refresh it. The public names bind the existing managed effect explicitly,
without exposing raw buff IDs. [Rust source checks](../../../../crates/content/src/simulation/tests/source_managed_modifiers.rs)
exercise two continuing automatic entries, off-field observation, the last
microsecond, exact expiry, unknown names and native replay.

The incoming reaction-qualified switch admits Zero's two-packet QTE.
The reached `QTE` section of `char_male_skill_qte_Montage` requests QTE1 at
0.633333s and QTE2 at 0.883333s. Source timing projects the ordinary
AnySkill/Jump gate at 1.033333s and the explicit switch prohibition through
0.950000s, with separate World switch cooldown. The later
`Common.EndAbilitySkill` request at 1.086052s targets an inherited cleanup
component for the conditional QTE time actor. That actor's native admission,
clock and impact on the first successful switch remain unmeasured. Explicit
packet requests retain the 0.100s and 0.350s delivery and 0.600s automatic
entry recovery model. Both uncapped Cosmos/category-H
packets hit every living stationary dummy. Each reads live owner/target stats,
retains the entering switch's command and Support origin, and uses the actual
admitted talent coordinate. Explicit laboratory switching preserves its queued
packets. In source timing, both direct contacts precede the switch gate.
Source defeat cancels pending hits. Native recipient caps remain unmeasured.

The 1046 rows give 2.899 + 4.801 = **7.700** raw Ultimate Energy per cast, zero
Cycle and **2.500** Break per target. One energy group per packet grants once from its first positive
recipient, including when target zero is defeated or immune. The shared model
grants the source 1/1 and living teammates 3/5, with separate recipient efficiency,
carry, capacity and overflow. Resonance 3 upgrades Normal, Skill and Burst. A5 still grants
10% of Zero's base ATK once on admission before both hits.

The [shareable script](../../../../examples/zero-support-cycles.nte) admits three
continuing entries at 0/15/30s without resets. Rust independently checks purchased
levels 1/8/10, selected awakening boundaries, both recipients and command parents,
same-character no-op, qualified re-entry, exact owner defeat, off-field continuation
and implicit-input recovery rejection. At 1000 ATK with no other bonuses, level
1 hits are 753/1247 and level 8 hits 1291/2137; A5's live 1100 ATK gives
1420.1/2350.7 at level 8. Three casts grant Zero 23 with carry 1/10, and a teammate
13 with carry 43/50, independent of two-target fanout. Strict policy preflights
the owner model and every follow-up before any Support resources, cooldowns,
buffs or packets commit. Native/WASM/actual Worker compare the shared script,
including all five weapon refinements and A5/unequal purchased talents, through
complete reports, aggregation and replay.

## Native packet inventory

| Ability ID | Gameplay Effect Class | Cat | Base Ratio (Lv 1/8/9) | ChargeAdd | Hetero | Unbalance | Description / Inferred Role |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| `GA_Female046_Melee` | `GE_Player_Female046_Melee1_Damage` | A | 0.230 / 0.394 / 0.426 | 1.151 | 1.914 | 0.232 | Normal 1 |
| `GA_Female046_Melee` | `GE_Player_Female046_Melee2_Damage` | A | 0.259 / 0.444 / 0.479 | 1.297 | 2.157 | 0.261 | Normal 2 hit 1 |
| `GA_Female046_Melee` | `GE_Player_Female046_Melee2_1_Damage` | A | 0.224 / 0.384 / 0.415 | 1.122 | 1.865 | 0.226 | Normal 2 hit 2 |
| `GA_Female046_Melee` | `GE_Player_Female046_Melee3_Damage` | A | 0.379 / 0.650 / 0.702 | 1.900 | 3.158 | 0.382 | Normal 3 hit 1 |
| `GA_Female046_Melee` | `GE_Player_Female046_Melee4_Damage` | A | 0.064 / 0.110 / 0.118 | 0.319 | 0.530 | 0.064 | Normal 3 hit 2 |
| `GA_Female046_Melee` | `GE_Player_Female046_Melee5_Damage` | A | 0.385 / 0.660 / 0.713 | 1.927 | 3.205 | 0.388 | Normal 3 hit 3 |
| `GA_Female046_Melee` | `GE_Player_Female046_Melee6_Damage` | A | 0.154 / 0.264 / 0.285 | 0.771 | 1.282 | 0.155 | Normal 4 hit 1 |
| `GA_Female046_Melee` | `GE_Player_Female046_Melee7_Damage` | A | 0.997 / 1.709 / 1.845 | 4.993 | 8.303 | 1.005 | Normal 4 hit 2 |
| `GA_Female046_Melee` | `GE_Player_Female046_Melee8_Damage` | A | 0.683 / 1.171 / 1.264 | 3.420 | 5.687 | 0.688 | Normal 5 hit |
| `GA_Female046_Melee` | `GE_Player_Female046_AirAttack_Damage` | X | 0.650 / 1.114 / 1.203 | 3.300 | 5.400 | 0.700 | Aerial attack plunge |
| `GA_Female046_ExtremEvadeAtk` | `GE_Player_Female046_PerfectEvadeAttack_Damage` | Z | 1.500 / 2.571 / 2.776 | 3.800 | 6.300 | 2.500 | Perfect Evade counter |
| `GA_Female046_QTE` | `GE_Player_Female046_QTE1_Damage` | H | 0.753 / 1.291 / 1.394 | 2.899 | 0.000 | 0.941 | QTE hit 1 |
| `GA_Female046_QTE` | `GE_Player_Female046_QTE2_Damage` | H | 1.247 / 2.137 / 2.308 | 4.801 | 0.000 | 1.559 | QTE hit 2 |
| `GA_Female046_Skill` | `GE_Player_Female046_Skill1_Damage` | E | 0.200 / 0.343 / 0.370 | 0.587 | 0.973 | 0.120 | Skill: Appraise hit 1 |
| `GA_Female046_Skill` | `GE_Player_Female046_Skill2_Damage` | E | 0.200 / 0.343 / 0.370 | 0.587 | 0.973 | 0.120 | Skill: Appraise hit 2 |
| `GA_Female046_Skill` | `GE_Player_Female046_Skill3_Damage` | E | 1.256 / 2.153 / 2.325 | 3.683 | 6.110 | 0.753 | Skill: Engrave strike 1 |
| `GA_Female046_Skill` | `GE_Player_Female046_Skill4_Damage` | E | 1.344 / 2.303 / 2.488 | 3.944 | 6.543 | 0.807 | Skill: Engrave finisher |
| `GA_Female046_Skill` | `GE_Player_Female046_Skill_Kill_Damage_lv1` | E | 2.000 / 2.000 / 2.000 | 0.000 | 0.000 | 0.000 | Skill extra damage (level/marker predicate, tier 1) |
| `GA_Female046_Skill` | `GE_Player_Female046_Skill_Kill_Damage_lv2` | E | 3.000 / 3.000 / 3.000 | 0.000 | 0.000 | 0.000 | Skill extra damage (level/marker predicate, tier 2 / A6) |
| `GA_Female046_UltraSkill` | `GE_Player_Female046_UltraSkill1_Damage` | Q | 1.327 / 2.274 / 2.456 | 0.000 | 0.000 | 0.398 | Burst: Divide by Zero opening hit |
| `GA_Female046_UltraSkill` | `GE_Player_Female046_UltraSkill2_Damage` | Q | 0.053 / 0.091 / 0.098 | 0.000 | 0.000 | 0.016 | Burst: Divide by Zero multi-ticks (x4) |
| `GA_Female046_UltraSkill` | `GE_Player_Female046_UltraSkill3_Damage` | Q | 1.775 / 3.042 / 3.285 | 0.000 | 0.000 | 0.533 | Burst: Divide by Zero collapse hit |
| `GA_Female046_UltraSkill` | `GE_Player_Female046_UltraSkill4_Damage` | Q | 1.686 / 2.890 / 3.121 | 0.000 | 0.000 | 0.506 | Burst: Divide by Zero finale blast |
| `GA_Female046_UltraSkill_Fantasy` | `GE_Player_Female046_UltraSkill1_boss034_fantasy_Damage` | Q | 12.000 / 12.000 / 12.000 | 0.000 | 0.000 | 1.500 | Fantasy Boss special burst execution |
| `GA_Female046_Melee_UnArmed` | `GE_Player_Female046_unarmed_Melee1_Damage` | A | 0.226 / 0.226 / 0.226 | 1.130 | 1.883 | 0.228 | Unarmed stance basic 1 |
| `GA_Female046_Melee_UnArmed` | `GE_Player_Female046_unarmed_Melee2_Damage` | A | 0.272 / 0.272 / 0.272 | 1.362 | 2.270 | 0.274 | Unarmed stance basic 2 |
| `GA_Female046_Melee_UnArmed` | `GE_Player_Female046_unarmed_Melee3_Damage` | A | 0.323 / 0.323 / 0.323 | 1.614 | 2.691 | 0.325 | Unarmed stance basic 3 |
| `GA_Female046_Melee_UnArmed` | `GE_Player_Female046_unarmed_Melee4_Damage` | A | 0.159 / 0.159 / 0.159 | 0.794 | 1.323 | 0.160 | Unarmed stance basic 4 hit 1 |
| `GA_Female046_Melee_UnArmed` | `GE_Player_Female046_unarmed_Melee4_1_Damage` | A | 0.133 / 0.133 / 0.133 | 0.665 | 1.109 | 0.134 | Unarmed stance basic 4 hit 2 |
| `GA_Female046_Melee_UnArmed` | `GE_Player_Female046_unarmed_Melee4_2_Damage` | A | 0.591 / 0.591 / 0.591 | 2.959 | 4.931 | 0.596 | Unarmed stance basic 4 finisher |
| `GA_Female046_Melee_UnArmed` | `GE_Player_Female046_unarmed_Melee5_Damage` | A | 1.174 / 1.174 / 1.174 | 5.876 | 9.794 | 1.183 | Unarmed stance basic 5 |
| `GA_Female046_UltraSkill_UnArmed` | `GE_Player_Female046_unarmed_UltraSkill1_Damage` | Q | 1.000 / 1.000 / 1.000 | 0.000 | 0.000 | 0.500 | Unarmed burst hit 1 |
| `GA_Female046_UltraSkill_UnArmed` | `GE_Player_Female046_unarmed_UltraSkill2_Damage` | Q | 1.000 / 1.000 / 1.000 | 0.000 | 0.000 | 0.500 | Unarmed burst hit 2 |
| `GA_Female046_UltraSkill_UnArmed` | `GE_Player_Female046_unarmed_UltraSkill3_Damage` | Q | 1.000 / 1.000 / 1.000 | 0.000 | 0.000 | 0.500 | Unarmed burst hit 3 |

### Extra-Skill level predicates and A4 consumer

The installed client requests both `GE_Player_Female046_Skill_Kill_Damage_lv1` and `...lv2` from Skill.1, Skill.2, Skill.3 and the Skill.4 cannon actor. Each GE's `/2/Properties/ApplicationRequirements` selects `Con_FemaleSkill_LV1` / `LV2`; the names **Kill** do not imply an HP threshold or require a target death.

On valid attacker/target ASCs, `Con_FemaleSkill_LV1:CanApplyGameplayEffectContent` (`#/2`, statements 197..1067) requires `Buff_Player_Female051_SkillDamageTrigger`. With Level1 present and Level6 absent it compares **attacker level >= target level**; otherwise it uses **attacker level > target level**. `Con_FemaleSkill_LV2` requires Level6 and the same trigger marker; its Level1 branch uses >= and the other branch uses >. Consequently equal-level A1+A6 can admit only the second predicate, while lower-level targets can make both predicates true at A6. Do not infer two settled extra hits: `Buff_Player_Female051_SkillDamageTrigger#/1` requests `Buff_Female051_Skill_BuffDelete` on SKILL_AFTER_DAMAGE and removes itself on SKILL_FINISH, so native effect-list/callback ordering and marker consumption still govern multiplicity. The normal Skill activates the trigger marker through its inherited activation component at every awakening count. Both child effects gate their `DefIgnore` modifier through `Con_FemaleSkill_LV1_1`, which checks for the A1 carrier. The simulator consumes its marker on the first eligible damaging hit and picks the 300% effect when A6 is selected. Native order and multiplicity when both requests pass remain open.

`Buff_Female051_Level4#/1/Properties/CustomApplicationModifierInfos` places **Female_DamUp_LV4** on additive **DamageUpGeneralBase**. That calculator (`#/2`, statements 739..1094) reads owner GetAtkBase and computes `min(base ATK * Female051_LV4_1 * Female051_LV4_2, Female051_LV4_3)`, with saved rows **1, 0.001, 0.25**. This establishes the source stat/zone and cap for the reached consumer; no final-ATK multiplier or independent bonus zone is justified. At base ATK 100/250/1000 its successful magnitude is 0.10/0.25/0.25. Modifier eligibility/capture and historical 1009-versus-1046 description variants must remain explicit.

### Unarmed Skill stamina request

The expansion's `GA_Female046_Skill_UnArmed#/5/Properties/EffectContainerMap` maps **Event.Montage.Player.Common.Display** to owner-targeted `Buff_Female046_SkillEnergyCost`. That effect (`#/2/Properties/Executions`) names **StrengthExecution** with a Source/snapshot additive SkillCoefficient custom magnitude from `Calc_Female_Unarmed_EngergyCost`. The warning-free calculator (`#/2`) returns explicit **-35** on a successful OwnerActor player cast; it does not inspect target level, MaxHP or Ultimate Energy. The source is thus a stamina mutation request, not a 35 Ultimate Energy cost or an energy grant implied by the asset name. Native affordability, efficiency, settlement frequency/refund and natural unarmed form admission remain open. No cost is inferred for other unarmed actions.

### Charge healing basis and avatar lookup

Initial `GE_Reaction_GuangLingXiang_1009#/2/Properties/Executions` names **CustomReplyHealthExecution**, supplying Source/snapshot additive SkillCoefficient from `Cau_GuangLingXiang1_Female`. Its warning-free `#/2` helper casts **OwnerActor** to player, validates its player state, and reads `Reaction_GuangLingXiang1_Recover_1051=0.5` at coordinate 0. It first looks up the configured **Female="1051"** party character; if valid it returns **that character's GetAtkBase * 0.5**. Only if that lookup is invalid does it attempt **male="1046"** and use that base ATK. It does not select the maximum party ATK, use the recipient's ATK, or read the copied Female_Pas_2 handles/Adler tag container into the result. A valid chosen base ATK 1000 supplies **500**, even if final ATK is 1500.

The carrier declares HasDuration scalar **1**, period **2**, AggregateByTarget, limit 1 and NeverRefresh. Those values do not prove two-second repeated healing or a single heal without the native immediate-execution/caller context. The selected 1046 reaction row legitimately names the 1009 asset; the variant lookup and delivery/recipient/zero-energy callback policies remain explicit.

### Damage-trigger caller joins

The [shared actor-table investigation](../../shared/action-timing.md#damage-trigger-actor-configuration-recovered-october-18) joins the saved ability/projectile subobject to its **DamageTriggerActorDataTable** row and its actual effect container. Below, tuple order is **(DelaySpawnTime, DelayTriggerTime, Period, duration, MaxTriggerCount, TriggerOnSpawn)**. These are serialized scheduler inputs, not measured hit times/counts. source ordinals below refer to the saved original bundle objects. Control/support effects are discussed separately from the damage projection.

| Caller subobject / event suffix | DamageTriggerConfigID | Configuration tuple | Selected damage effect class(es) |
| --- | --- | --- | --- |
| GA_Female046_Melee#/7; projectile/spawn entry | PlayerFemaleMelee9 | (0.0, 0.0, 0.15, 1.35, 7, true) | GE_Player_Female_Melee9_Damage |
| GA_Female046_Melee#/8; projectile/spawn entry | PlayerFemale051Melee3 | (0.0, 0.0, 0.12, 0.35, 2, true) | GE_Player_Female051_Melee3_Damage |
| GA_Female046_Skill#/5; Skill.4 | PlayerFemaleSkill4New | (0.0, 0.0, 0.0, 2.5, 1, true) | GE_Player_Female046_Skill4_Damage, GE_Player_Female046_Skill_Kill_Damage_lv1, GE_Player_Female046_Skill_Kill_Damage_lv2 |
| GA_Female046_Melee_UnArmed#/7; projectile/spawn entry | PlayerFemaleMelee9 | (0.0, 0.0, 0.15, 1.35, 7, true) | GE_Player_Female_Melee9_Damage |
| GA_Female046_Melee_UnArmed#/8; projectile/spawn entry | PlayerFemale051Melee3 | (0.0, 0.0, 0.12, 0.35, 2, true) | GE_Player_Female051_Melee3_Damage |
| GA_Female046_Skill_UnArmed#/6; projectile/spawn entry | PlayerFemaleSkill4New | (0.0, 0.0, 0.0, 2.5, 1, true) | GE_Player_Female051_Skill4_Damage, GE_Player_Female051_Skill_Kill_Damage_lv1, GE_Player_Female051_Skill_Kill_Damage_lv2 |

The armed/unarmed Melee actors explicitly select shared Female_Melee9_Damage and Female051_Melee3_Damage, not newly invented Female046 versions. Their event-map tag could not be joined through SpawnActorMaps in this projection, so the actor container is located without claiming a specific natural Normal input. Armed Skill.4 uses Female046_Skill4_Damage and Female046 kill classes; the unarmed actor instead selects **Female051_Skill4_Damage** and Female051_Skill_Kill_Damage_lv1/lv2. The unarmed event tag has not been joined through this map. Native kill/level conditions remain necessary; these are not three guaranteed simultaneous packets.

### Female/male cue candidates

The corrected external-cue selection reads **12 female/male-folder candidates**, all warning-free, rather than treating the earlier folder whitelist as full-roster coverage. The actual carrier join is **Buff_Female046_PrisonAbility#/2 → GameplayCue.Display.Male.prison → Male_PrisonAbility#/6**. Its OnWhile **#/3 → graph#/1:498** caches **GetOwner as player** and requests **SwitchAnimationMode(1,0.2,false)**. Tick **#/4 → 197** repeats that request only if the current animation-mode byte differs from 1; OnRemove **#/2 → 661 → 10** resolves GetOwner again and requests mode0 with the same 0.2 argument. The numeric animation-mode values and blending input do not establish armed/unarmed ability arbitration, weapon loss or a damage clock. The Female_PrisonAbility name alone is not a substitute for this Male-tag join.

The other candidates supply material/camera/animation and SetCustomTimeDilation requests, without a located Cosmos Cycle/R6 team-ATK producer. In particular their Female Skill1/SkillBoss/slomo tags are not admitted as this current 1046 kit merely by sharing a folder or name. Continue source-bound ability/carrier dependencies and the R6 event producer; do not convert cosmetic curves into action durations. Sources: `cue-zero-functions.txt` and `cue-supplemental-joins.json`.

## Unimplemented execution paths

- The unarmed moveset and fantasy boss Burst have serialized packets. The
  client includes an explicit `UltraSkill_UnArmed_pvp` variant and files the
  fantasy Burst under Fantasy/Decorations. Admission of the generic unarmed
  actions in ordinary combat remains unverified. The unarmed Skill stamina
  request is documented above.
- The native source provides area descriptions and range handlers. The
  simulator uses its all-in-range stationary dummies for the confirmed
  area packets. Native target caps and the target policy of Normal and the
  first three Skill hits remain unresolved.

## Verification and provenance

- [Consumed packet rows](../../../../crates/data/src/native_damage/female046.rs)
  and [owner parameters](../../../../crates/content/src/characters/zero/parameters.rs)
  retain the exact scalars. The read-only installed-client export is cached
  under `cache/acquisition/zero-current/`. The October client bundle has the
  decoded modifier bindings for both Burst damage bonuses and the A2 and A5 carriers.
- [Continuing rotation tests](../../../../crates/content/src/simulation/tests/ordinary_hit_energy/zero_continuation.rs),
  [Skill and first-hit tests](../../../../crates/content/src/simulation/tests/zero_first_hit.rs)
  and [Burst tests](../../../../crates/content/src/simulation/tests/zero_burst.rs)
  exercise the executable model. Earlier [energy](../../../../reviews/q10-energy-ledger/zero-continuing-energy.json)
  and [Normal](../../../../reviews/q10-game-action-binding/zero-normal-chain.json)
  receipts preserve their original scenarios and assumptions.

## Relative combat timer binding

Source runs and their replays release the Ultimate pause at the 4167317 µs event from the inherited 051 binding. Explicit laboratory requests retain the action-completion fallback. See [shared clocks](../../shared/clocks-and-action-timing.md).
