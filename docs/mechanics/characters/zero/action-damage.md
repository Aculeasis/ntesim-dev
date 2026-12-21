# Zero

`character:1046` · Cosmos · Extra hits and automatic Support

[Damage](#energy-esper-cycle-and-break) · [Timing](#action-delivery) · [Effects](#automatic-support-bounded-executable-model) · [Limits](#unimplemented-execution-paths)

[Client evidence](evidence.md)

Use [`gender=female`](../../../NTE_DSL.md#initial-parameters) on `zero char`
for the armed 051 avatar. Omission and `gender=male` select 046. Both occupy
the same Zero slot for the whole fight and share progression, commands,
passives and awakenings. Native effect IDs identify the selected avatar even
when coefficients match.

## Energy, Esper Cycle and Break

The [046](../../../../crates/data/src/native_damage/female046.rs) and [051](../../../../crates/data/src/native_damage/female051.rs) packet rows
hold coefficients and raw gauges. Break settles per hit recipient. Divide by
Zero spends 100 Ultimate Energy and its hits grant Break only. Support grants
Energy and Break; the Skill's extra hit gives none of the three gauges.

Normal hits use the source `HeterochromeAdd` values and the shared per-owner
Cycle ledger, including efficiency, fractional carry, cap and overflow.
`Cau_Female051SkillAddCharge` calls `AddHeterochromeValue` with the 100-point
`Female051_SkillEnergy` row. Zero's 1046 Skill inherits the hybrid-server
activation component from `GA_Female051_Skill`, which requests this carrier
and the A2 energy carrier on activation. Skill fills Zero's own Cycle pool to
100 on admission, including semantic Hotori replay. The fill preserves prior
fractional carry. The model leaves out the [native Cycle values for the four
hits](evidence.md#skill-cycle-values-in-the-client) because the cast already
fills the pool.
Eligible outgoing switches pay 100.

Normal, Skill, Support, Critical Riposte and plunge hit energy use the client's `ChargeAdd` data and
all six Cosmos team relation coefficients of 0.6. The model grants the living
source 1.0 and other living recipients 0.6, each with their own Charge
Efficiency, carry and overflow. Ordinary hit eligibility uses positive
actual HP loss. Each multi-target packet grants this energy once from its first damaging recipient.
A2 energy is a separate self grant.

## Action delivery

Each armed request uses the [primary-first box limit](../../shared/dummy-targets.md#recipient-caps) at scheduling. Actual client ordering is unmeasured.

- Female Normal uses the numbered `DamageRange_Female051_Melee` boxes. Male Normal uses `DamageRange_Male046_Melee1` through `Melee7` (both second-stage contacts use `Melee2`) and `DamageRange_Female051_Melee9` for the fifth stage. Plunge uses `DamageRange_Female051_Melee1`, Riposte `DamageRange_Female_ExtremEvade`.
- Skill.1–3 each use `DamageRange_Female051_Skill1`. The `PlayerFemaleSkill4New` spawn container uses `DamageRange_Female051_Skill4`. Its sphere radius and event-target flag leave the inherited cap intact. One actor trigger can reach ten dummies. The extra hit still has its own one-per-cast limit.
- Each Burst contact uses its corresponding `DamageRange_Female_UltraSkill1` through `UltraSkill4` box. Both Support requests use `DamageRange_Female_QTE`. For eleven living dummies, seven Burst requests give 70 hits and two Support requests give 20.

### Contacts

- Male Normal advances through 1/2/3/2/1 packets and female through 1/3/2/3/1 over five admitted inputs. Another ability and field exit reset the chain. Explicit timings settle stage packets together and reset after an idle gap greater than two seconds. Source timing uses the section windows and separate contact offsets below. `DT_GameplayAbilityTipsData.GA_Female046_Melee` lists one `Melee8` coefficient for stage five. The nine reached rows sum to 28.101 Cycle, consistent with the native `MeleeMale_Heterochrome_Show` tooltip value of 28. The ability map also references a separate `Melee8_1` effect with no damage-table row. Its separate runtime purpose remains unverified.
- Female Normal 2 requests Melee2, then spawns Melee3. The [actor and tooltip](evidence.md#armed-normal-and-awakening-bindings) support an immediate hit and another 120 ms later. The second can land after Normal 3 starts. The model assumes both hits grant ordinary resources and the actor survives the transition. Live persistence and first-tick timing remain uncertain.
- Skill swings three times, then its cannon applies Skill4. Each swing and the cannon use their own capped request. The first connected target below Zero's level gets one extra hit. A1 also admits equal-level targets and adds 75% DEF ignore. A6 upgrades the extra hit from 200% to 300% ATK. Explicit requests settle the four contacts at the configured primary impact time. Source timing uses separate direct event coordinates and the cannon actor's spawn request.
- Burst delivers packets 1/2/2/2/2/3/4 to each selected dummy. The explicit model groups by target with the aim first at the configured primary impact time. Source timing orders each packet by its montage event.
- A paid `zero dash[critical=true]` arms one Critical Riposte for the next `zero attack`. `zero jump` enables one `zero plunge[airtime=500ms,height_bonus%=1/2]`. Airtime defines landing, and the declared height bonus multiplies the landing coefficient by `1 + bonus`, up to twice base damage. The two attacks share the Normal talent and the ten-recipient limit. Break settles per target. Energy and Cycle each grant once per cast.
- Riposte requests `Melee.1` at 217,569 µs for male and 199,513 µs for female. Both open AnySkill at 1,026,147 µs. The landing sections request `AirAttack.1` at 66,275 µs after authored airtime. AnySkill opens at 216,592 µs for male and 183,741 µs for female. The simulator uses these nominal coordinates at rate one and adds the source hitstop projection to the on-field caster's recovery once on positive damage. Other casts, new inputs and field exit clear unused opportunities.
- Canonical Skill and Burst use the 16- and 15-second cooldowns from inherited `GA_Female_051_Skill` and `GA_Female_051_UltraSkill` rows in `CoolDwonCurveTable`. The simulator starts those cooldowns at admission.

### Follow-up inputs

Source rotations and scheduled source replay use the [armed montage
profiles](../../../../crates/content/src/characters/zero/profile.rs) and [input gates](../../../../crates/content/src/characters/zero/timing.rs) at rate
one for each reached section. Native play-rate modifiers and buffered press
arbitration remain unmeasured.

- `BP_JumpSection` connects Normals 1–4 using the 60-frame convention. After the section window closes, a fresh Normal restarts through the broad gate. Normal 5 also uses that gate to restart. Skill and Burst use AnySkill and Jump has separate markers. A Jump during Normal 2 cancels any unissued second request, including both female Melee3 ticks before spawn. At or after spawn, both ticks remain scheduled. Rounding each projected gate to microseconds gives earliest Normal 1 to fresh Normal 1 intervals of 3,197,220 µs for male and 2,795,863 µs for female. Dash and direct swap keep the completion fallback.
- Male Skill opens Jump and AnySkill together. Female Skill opens Jump before AnySkill. Direct switching follows the [shared Skill switch rule](../../shared/action-timing.md#redirect-skill-swaps). The fourth request spawns `DamageActorFemale051Skill4` through `PlayerFemaleSkill4New` at 1,131,924 µs for male and 1,100,000 µs for female. After an admitted early switch, the simulator still schedules the cannon at that request with Zero's original cast and clock. The AnySkill notify and short evade-block carrier do not supply a measured swap time. Native initialization and the cannon's lifetime after a switch remain unmeasured.
- Burst uses AnySkill and Jump at 4169685 µs. The inherited 051 pause component releases at `Common.EndAbilitySkill`, 4,167,317 µs for male and 4,161,654 µs for female, while the separate `BP_CantChangePlayerNS` prohibits switching until 4169965 µs. The switch still requires the team cooldown. All seven modeled damage requests precede these gates. The 1648919 µs floating actor request is separate from those packets.
- Ordinary Dodge allows Skill immediately, with distinct front and back Jump and Burst gates. An authored successful Critical Dodge uses its corresponding `PerfectEvade` section. It has a separate Skill gate; the back section allows Jump immediately. The `MeleePre` and `Atk` jumps have direction-specific frame, section and delay predicates. Native success timing and the `fDelayTriggerTime` interaction remain unresolved, so Dodge-to-Normal and Dodge-to-Riposte retain their completion fallback. A direct swap after either Dodge also uses completion.
- In the reached `Atk` Riposte section, Skill and Jump open at zero. They can stop the pending `Melee.1` direct request before it is issued. An already due or delivered contact keeps its causal order and grants its ordinary resources. The inherited protection has its own deadline below. The armed [Riposte follow-up](../../shared/action-timing.md#grounded-normal-after-riposte) opens Normal 1 for male Zero and Normal 2 for female Zero. Direct swap retains completion because its earlier admission remains unresolved. Burst still uses AnySkill. A plunge continues to use its authored airtime, the established landing-section input window and the existing per-contact pause; the `AirAttack`/loop entry and landing gates are separate.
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
- Male Skill's `Common.Display` event at 681,949 µs requests the owner-only `Buff_Female046_SkillBeBreak`. Its 0.94 s duration ends at 1,621,949 World µs, before the 1,640,747 µs input gate. As for the cannon, the model assumes the redirected source montage continues after switching. The effect's Skill-finish listener requests a camera effect. Explicit laboratory actions lack a Display coordinate.
- Ultimate and Support add the infinite `Buff_UltraSkill_ImmuneDamage` on activation. The Ultimate and inherited `GA_QTEBase` components bind removal to `Common.EndAbilitySkill` at the avatar’s Burst release above and at 1,086,052 µs for Support. An earlier committed replacement or field exit ends that protection. The separate `EndAbilitySkill1` and `BP_TriggerEndAbilityEffect` markers have no established removal binding for this effect.

## Relative combat timer binding

Source runs and their replays release the Ultimate pause at the selected avatar’s `Common.EndAbilitySkill` event. Explicit laboratory requests retain the action-completion fallback. See [shared clocks](../../shared/clocks-and-action-timing.md).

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
| Resonance 6 Zero Display | A qualifying Blossom or Remora switch **into Zero** starts Zero’s QTE and gives the living party +12% ATK for 20 World seconds. The grant refreshes without stacking. The [entry check](../../../../crates/content/src/simulation/tests/source_queries.rs) distinguishes the incoming QTE from a switch paid by outgoing Zero and six selections from node six alone. |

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
The reached sections of `char_male_skill_qte_Montage` and `char_female_skill_qte_Montage` request QTE1 at
0.633333 s and QTE2 at 0.883333 s. Source timing projects the ordinary
AnySkill/Jump gate at 1.033333 s and the explicit switch prohibition through
0.950000 s. The later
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

Male Support gives 2.899 + 4.801 raw Ultimate Energy and female gives
2.970 + 4.130. Both give zero Cycle and **2.500** Break per target. The split
is 0.941 + 1.559 for male and 1.046 + 1.454 for female, which can change
when a target breaks. One energy group per packet grants once from its first positive
recipient, including when target zero is defeated or immune. The shared model
grants the source 1/1 and eligible teammates 3/5, with separate recipient efficiency,
carry, capacity and overflow. Resonance 3 upgrades Normal, Skill and Burst. A5 still grants
10% of Zero's base ATK once on admission before both hits.

The [shareable script](../../../../examples/zero-support-cycles.nte) admits three
continuing male entries at 0/15/30 s without resets. At 1000 ATK with no other bonuses, level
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
