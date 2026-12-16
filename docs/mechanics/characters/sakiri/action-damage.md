# Sakiri

`character:1003` · Incantation · Impish Trick and automatic Support

[Damage](#damage-packets) · [Timing](#action-timing) · [Effects](#ultimate-control-and-impish-trick-executable-model) · [Limits](#open-questions)

[Client evidence](evidence.md)

## Damage packets

Sakiri's Incantation hits scale with live ATK. The table shows effective talent levels 1, 8 and 9 of 13. Both ground and air Skill hits use category E. [Packet checks](../../../../crates/content/src/simulation/tests/sakiri_actions.rs)

| Suffix after `GE_Player_Sagiri_` | Hits and action / [category](../../shared/native-damage-values.md#damage-categories) | Coefficient 1 / 8 / 9 | Raw energy / Cycle / Break per packet |
| --- | --- | --- | --- |
| `Melee1_Damage` | 1 stage 1 slash / A | .403 / .691 / .746 | 2.014 / 3.353 / .401 |
| `Melee2_Damage` | 1 stage 2 opening cut / A | .138 / .237 / .255 | .690 / 1.148 / .137 |
| `Melee3_Damage` | 1 stage 2 follow-up thrust / A | .757 / 1.297 / 1.401 | 3.785 / 6.302 / .753 |
| `Melee8_Damage` | 1 stage 3 small lead cut / A | .016 / .027 / .030 | .081 / .135 / .016 |
| `Melee4_Damage` | 1 stage 3 heavy sweep / A | .716 / 1.227 / 1.325 | 3.583 / 5.965 / .713 |
| `Melee5_Damage` | 3 stage 4 rapid thrusts / A | .331 / .567 / .613 each | 1.654 / 2.754 / .329 each |
| `Melee6_Damage` | 1 stage 5 lead flourish / A | .035 / .060 / .065 | .176 / .292 / .035 |
| `Melee7_Damage` | 1 stage 5 finisher cleave / A | 1.062 / 1.820 / 1.966 | 5.311 / 8.842 / 1.057 |
| `Skill1_Damage` | 1 ground Devour Whole initial bite / E | 1.678 / 2.876 / 3.106 | 3.902 / 6.546 / .797 |
| `Skill2_Damage` | 1 ground Devour Whole devour strike / E | 2.322 / 3.979 / 4.298 | 5.398 / 9.054 / 1.103 |
| `Skill3_Damage` | 1 air skill opening bite / E | 1.188 / 2.036 / 2.199 | 4.159 / 6.951 / .832 |
| `Skill4_Damage` | 1 air skill midair swallow / E | 1.909 / 3.272 / 3.533 | 6.681 / 11.166 / 1.336 |
| `Skill5_Damage` | 1 air skill slam / E | .903 / 1.548 / 1.671 | 3.161 / 5.283 / .632 |
| `UltraSkill1_Damage` | 5 Feast of Gluttony opening sweeps / Q | 1.200 / 2.057 / 2.221 each | 0.000 / 0.000 / .333 each |
| `UltraSkill2_Damage` | 1 Feast of Gluttony final execution / Q | 3.000 / 5.141 / 5.553 | 0.000 / 0.000 / .833 |
| `UltraSkill_Damage_LV2` | 1 Feast of Gluttony A2 airborne extra hit (`UltraSkill.3`) / Q | .030 / .030 / .030 (scales w/ TargetMass to 6.000) | 0.000 / 0.000 / 0.000 |
| `QTE1_Damage` | 1 Support QTE strike / H | 2.000 / 3.428 / 3.702 | 10.900 / 0.000 / 2.500 |
| `PerfectEvadeAttack_Damage` | 1 Critical Riposte strike / Z | 2.140 / 3.668 / 3.961 | 5.400 / 8.900 / 2.500 |
| `AirAttack1_Damage` | 1 air plunge landing / X | .500 / .857 / .925 | 2.500 / 4.200 / .500 |

**Action packet totals:** Normal 5-input chain (10 packets: 1 + 2 + 2 + 3 + 2) delivers **7.060 ATK / 20.602 raw energy / 34.299 Cycle / 4.099 Break** at Level 8. Modeled ground Skill (`Devour Whole`: Skill1 + Skill2) delivers **6.855 ATK / 9.300 raw energy / 15.600 Cycle / 1.900 Break**. Modeled direct Burst (`Feast of Gluttony`: 5x UltraSkill1 + UltraSkill2) delivers **15.426 ATK / 0 raw energy / 0 Cycle / 2.498 Break** at Level 8. Air/Hold Skill (Skill3 + Skill4 + Skill5) delivers **6.856 ATK / 14.001 raw energy / 23.400 Cycle / 2.800 Break**. Critical Riposte delivers **3.668 ATK / 5.400 raw energy / 8.900 Cycle / 2.500 Break**. Support QTE delivers **3.428 ATK / 10.900 raw energy / 0 Cycle / 2.500 Break**.

## Action timing

The [source input windows](#source-input-windows) cover the ordinary five-stage chain, the `Melee5_1` loop opening, both Skill montages, Burst, Support QTE, and the Riposte follow-ups available in the live DSL.

No local hitlag duration is bound for these direct requests. The [Burst cinematic](#relative-combat-timer-binding) pauses World cooldowns and the relative DPS clock.

- **Ground Skill (`GA_Sagiri_Skill`, Devour Whole):** `Sagiri_Skill_001` requests cooldown at **0.433735 s** and sends its damage events at **0.464215 s** and **1.249656 s**. `AnySkill` opens at **1.666573 s** and the ability-end effect starts at **2.086268 s**. Both sections use the **16.0 s** binding on `GA_Sagiri_Skill`. The separate `GA_Sagiri_Skill2` table row has no established consumer on this input. The executable cooldown commits at action admission and continues off field.
- **Burst (`GA_Sagiri_UltraSkill`, Feast of Gluttony):** Native cooldown **20.0 s** (`CoolDwonCurveTable["GA_Sagiri_UltraSkill"]`) starts at commitment. Commit costs **120 energy** (`Sagiri_base.ChargeMax = 120`, `DT_GameplayAbilityCostData["GA_Sagiri_UltraSkill"].GACost = 120`). Direct hits do not generate ordinary energy or Cycle.
- **Normal Attack chain (`GA_Sagiri_Melee`):** The five consecutive montage sections use the [independent input windows](#source-input-windows). Each live stage follows its own montage requests. An input gap greater than two seconds resets the chain.
- **QTE (`GA_Sagiri_QTE`):** A qualifying Support switch-in uses the **1.249921 s** damage request and an independent direct switch limit. See [source input windows](#source-input-windows).
- **Critical Riposte (`GA_Sagiri_PerfectEvade`, `Atk`):** The damage request is at **0.499897 s** in `Sagiri_PerfectEvadeAtk`. Skill and Normal use separate transitions. See [source input windows](#source-input-windows).

### Source input windows

The Global `GA_Sagiri_Melee` CDO maps `Melee1`–`Melee5` and `Melee5_1` to separate montages. The four ordinary advances open at 0.542377, 0.749342, 0.716605 and 0.707760 seconds under the existing rate-one `BP_JumpSection` start plus `nFrame / 60` convention. The fifth section requests `Melee5_1` from 1.433557 to 1.485424. That opening delivers the ordinary first-stage packet and has its own transition to `Melee2` at 0.549715. A press on a section-window endpoint uses completion and the existing two-second Normal-chain gap rule. Skill and Burst use `AnySkill` for their own presses. A direct switch from an ordinary Normal uses ability completion.

`GA_Sagiri_Skill` defaults to `Skill1`; its configured hold transition selects `Skill2`. The latter's `AnySkill` window starts at 2.082660, with the ability-end effect at 2.501917. The live ground Skill and admitted Skill3 packet variant use those respective next-ability gates. Source timing provisionally uses the ground Jump marker at 1.320486 s and the bound hold/air marker at 2.082660 s on their respective cast clocks. The latter applies to the reached Skill3 packet variant. Hold admission, native buffered presses and live Jump/landing are unresolved.

`GA_Sagiri_UltraSkill` selects `Sagiri_UltralSkill` and limits switching for the default section. `BP_CantChangePlayerNS` ends at 3.516703. The CDO's `HTGAComponent_AbilityGamePaused` consumes `Common.EndAbilitySkill` at 3.533936. That release also gates player inputs, including direct swap, whose montage restriction has already cleared. Same-owner Normal, Skill and Burst presses additionally use the `AnySkill` gate at 3.533663. Completion is 3.627557.

`GA_Sagiri_QTE` inherits the `QTE` start lock from `GA_QTEBase`. Its explicit `BP_CantChangePlayerNS` interval ends at 1.722958. `AnySkill` opens at 1.776119 and the ability-end effect starts at 1.778848. Sakiri remains the source of the Support hit. The shared switch cooldown and incoming Support qualification are checked separately. The QTE presentation, inherited defense carriers and spawn cleanup also receive their own late end-event tags.

The paid Critical Dodge substitution uses the `Atk` section's direct impact and keeps the existing Dodge commitment rules. The reached `GA_Sagiri_PerfectEvade` event map assigns damage to `Melee.1`; the earlier `Melee.2` event does not request that damage. The attack's initial `BreakSkill_Skill` permits immediate Devour Whole and removes that Riposte's unreached direct hit. A settled hit keeps its damage, energy and owner. Its `BP_JumpSection` targets `GA_Sagiri_Melee/Melee4` at 0.678049 under the same frame convention plus the serialized 0.01-second delay. Burst and direct swap use completion at 1.276153. The separate incoming-hit protection carrier and unmodeled Jump permission supply no additional player-input window.

The model projects montage markers at rate one. Native playback rates, hit conditions, local hitstop parameters, and how the client buffers or consumes a held press remain unresolved. Caller-timed research commands retain coincident impacts at their authored delay. The saved Skill floating actor path leaves its early-exit lifetime unresolved. Delivered target statuses and the Burst ally ATK grant have their own World clocks. Directional Dodge follow-ups retain the generic Dodge lock. Entry attack, Eating Mode, branch release, and natural plunge still need separate dispatch and timing evidence.

### Direct contacts

The `GA_Sagiri_*` montage maps and `BP_SendGamePlayEvent.TriggerEventTag` entries identify separate requests. Live source uses each notify's `LinkValue` in seconds from section start at rate one. These are estimates of contact, independent of input admission, switch and completion.

| Montage suffix after `Sagiri_` | Events in order | Request times (s) |
| --- | --- | --- |
| `Melee_001` / loop `Melee_005_1` | Melee.1 | 0.316913 / 0.316134 |
| `Melee_002` | Melee.2, 3 | 0.233636, 0.399254 |
| `Melee_003` | Melee.8, 4 | 0.450400, 0.483333 |
| `Melee_004` | Melee.5, 9, 10 | 0.150000, 0.333333, 0.500000 |
| `Melee_005` | Melee.6, 7 | 0.755060, 0.799300 |
| `Skill_001` | Skill.1, 2 | 0.464215, 1.249656 |
| `Skill_002` | Skill.5, 3, 4 | 0.122752, 0.687779, 1.433755 |
| `UltralSkill` | UltraSkill.3, 1, 1, 1, 1, 2 | 2.583450, 2.716527, 2.850084, 2.983022, 3.116353, 3.283418 |

For example, stage four sends three separate Melee5 requests before its 0.707760 s Normal transition. At 0.4 s only two have landed. The Skill3 packet identifies the second Skill montage at admission even though Skill5 is the first request. Its clock starts at the selected section. `JumpSection_HoldTriggerCheck` declares a 0.2 s threshold and a [0.2, 0.36) s transition interval in Skill1. Natural hold dispatch and any time carried from Skill1 remain unresolved.

### Incoming damage

The [simulator ignores these client immunity windows](../../shared/incoming-damage-harness.md#scope-of-scripted-hits).

- [Paid Dodge](../../shared/energy-and-gauges.md#account-stamina) and declared Critical success use the shared [Dodge windows](../../shared/incoming-damage-harness.md#immunity-and-field-exit) via `GA_Sagiri_Evade` and `GA_Sagiri_PerfectEvade`, independent of the counter.
- At the start of the live Riposte section, `Melee.2` targets the owner with `Buff_ExtremeEvade_Property_Long`. Its one-second lifetime ends before `Common.EndAbilitySkill` at 1.225725 s. The GA also removes this carrier on early termination. Replacing Riposte at 0.678049 s thus ends its protection, while any remaining Critical Dodge protection continues.
- Live Burst adds the infinite `Buff_UltraSkill_ImmuneDamage` at activation. Its AddOrRemoveGE component removes it on `Common.EndAbilitySkill` at 3.533936 s or early termination. The differently named `EndAbilitySkill1` event at 2.382719 s does not release it. Incoming damage at the exact end of a window proceeds normally.
- QTE lists the inherited `GA_QTEBase` grant in `ActivatedRemoveGEs`. The activation order is unknown. The 1.843778 s end event follows the 1.778848 s ability-end effect.

## Relative combat timer binding

The live Burst binds cinematic release to `Common.EndAbilitySkill` in `Sagiri_UltralSkill` at 3.533936 seconds. Explicitly timed research commands use their positive authored action recovery or the shared two-second completion fallback for zero recovery. Successful commitment opens a generation-owned pause. Cancellation or defeat clips its executed interval independently of continuing buffs and fields. Global timer composition is defined in [shared clocks](../../shared/clocks-and-action-timing.md).

## Combat state and effects

**Mixed source facts and checked gameplay rules:** Resources, status effects, passives, and forms are modeled as an integrated state machine:

- **Energy and gauges.** The 120-energy Burst uses Sakiri's entire pool. Positive HP loss grants `ChargeAdd` under [shared hit-energy rules](../../shared/energy-and-gauges.md#energy-recipients-and-packet-eligibility) and `HeterochromeAdd` to Sakiri's own Cycle gauge. A qualifying switch spends 100 Cycle.
- **A1 (Suppress Duration):** Extends Suppress duration on `GA_Sagiri_UltraSkill` from 3 s (`Sagiri_Suppress`) to 6 s (`Sagiri_lv1_Suppress`).
- **A2 (Floating Extra Damage):** `UltraSkill_Damage_LV2` (0.030 base ATK) triggers once at `Event.Montage.Player.UltraSkill.3` when `Con_Sagiri_Lv2` and `Con_Sagiri_Lv2_TargetFloating` pass; `Buff_Sagiri003_Level2` adds `DamageUpGeneralAdd = clamp(TargetMass * 1.0, 0, 199)` (up to 6.000 = 600% ATK). Unmodeled in dummy scenarios lacking `TargetMass`.
- **A3 (Feast Stacks on Defeat):** When an enemy is defeated while Sakiri is active or by her team, grants +6% Skill and Burst DMG (`Sagiri_Lv3_DamUp = 0.06`) per stack for 15.0 s (`Sagiri_Lv3_DamUpDur = 15.0`), stacking up to 10 times (+60% DMG max).
- **Ordinary Burst ATK:** Admitted UltraSkill grants other living teammates flat ATK equal to 30% of source base ATK through `Buff_Sagiri003_QDamUp` for 20 paused-world seconds.
- **A4 (Wishful Reliance):** The same activation independently grants another 30% of source base ATK through `Buff_Sagiri003_Level4_1`, also for 20 seconds. Each carrier excludes Sakiri and refreshes without stacking itself; A4 does not replace the ordinary contribution.
- **A5 (Airborne UltraSkill Reset):** A5 fills Ultimate Energy and clears the Burst cooldown once per cast on an eligible Skill4 Float with an authored airborne interval covering the hit. That interval remains the model’s proxy for successful floating. The press variant requests traction and knockdown only, even against an already airborne target. In the [floating task](evidence.md#a5-floating-effect-callback-and-burst-carriers), the selected event type is Float. `GA_Sagiri_Skill.EffectContainerMap` binds it to Skill.4, and the separate floating actor's `Common.Floating` spawn event occurs only in `Sagiri_Skill_002` at 1.449257 s. The next Burst still requires a legal input window.
- **R6 (Debuff Exploitation, six selected nodes):** Grants +3% DMG (`Sagiri_lvExtra_Damup = 0.03`) per active debuff on the target, up to 4 debuffs (+12% DMG max via `Sagiri_lvExtra_DamupMax = 0.12`). This is separate from A6's Eating Mode recipient count below.
- **R3 (Resonance 3):** Grants +1 talent level to Normal, Skill and UltraSkill under the frozen resonance row; QTE is excluded.

### Live defeat and team-buff bindings

`.sakiri.mods.defeat_bonus` reads the remaining World seconds until the last
unexpired native A3 stack ends; `.sakiri.defeat_bonus.active` uses the same
half-open deadline. Reads do not merge, refresh or remove independent stacks.
`.sakiri.mods.team_atk` and `.sakiri.team_atk.active` read the actual ordinary Burst managed
buff on living ally carriers, not a synthetic timer on Sakiri. No eligible ally
means zero, including a solo party. A4 adds its separate carrier at the same deadline. The callback captures each ATK grant
as a snapshot: source defeat alone preserves it, while no living carrier means
no active queried effect. [Rust source checks](../../../../crates/content/src/simulation/tests/source_managed_modifiers.rs)
cover a real target defeat, two continuing paid Bursts, off-field persistence,
source/recipient defeat, exact expiry and source/native replay. Known absent
effects read zero; unknown names diagnose without creating any buff.

## Recipients

Melee (including the Melee1 box for plunge), Skill and Burst use the [default box cap](../../shared/dummy-targets.md#recipient-caps). Support and Perfect Evade spheres share that limit. Each request selects [aim](../../../NTE_DSL.md#aim-and-switching) first at cast time. Delivery checks survival again. The model does not refill slots lost between cast and contact. Separate requests have separate Energy and Cycle opportunities, each counted once across recipients. Against eleven living dummies, Normal stage four can therefore deal 30 hits and grant 3 × 1.654 = 4.962 raw Energy. Spatial selection and native target ordering remain unresolved.

### Continuing rotations

In the [live energy rotation](../../../../examples/sakiri-continuing-energy.nte), five Normal chains and two ground Skills generate `5 × 20.602 + 2 × 9.300 = 121.610` raw energy. Sakiri reaches the 120 cap, pays 120 for Burst and starts another chain. Four chains would leave her at 101 whole energy. The [Suppression rotation](../../../../examples/sakiri-suppression-cycles.nte) compares control-sensitive damage on two targets.

## Ultimate control and Impish Trick (executable model)

Under `sakiri.suppress_v1` only the first connected Burst packet per cast and target attempts Suppress. The source and target must survive. `combat.control_effects_v1` checks the [resolved `control_immune` flag](../../../NTE_DSL.md#targets) independently of Boss and airborne status. Positive exact damage rounded to zero HP loss still qualifies for control, unlike Energy or Grain.

`Sagiri_Suppress/Sagiri_lv1_Suppress` gives 3 World seconds, or 6 with A1. A successful hit records source, target, command, duration and expiry and applies one timed control. From breakthrough 4 it also applies or refreshes Impish Trick for 20 s per target, independent of Suppress expiry and source field exit.

Skill4 Float applies Impish Trick under the same checks (`SagiriSkill1Float.GEsToApplyOnPlay`). Support's `SagiriQTEFloat` has no demonstrated DEF child. Native Float duration, repeated overlaps, R6 handle classification, server routing, immunity, passive dispatch and state tags remain uncertain. The model uses the control object's duration independently of the fixed six-second marker and leaves native `State.Debuff` classification open.

In the [two-Burst rotation](../../../../examples/sakiri-suppression-cycles.nte), the first hit precedes the debuff. Subtracting 10% of base DEF (1,000) reduces total DEF from 1,500 to 1,400 on the controllable dummy. Subsequent level 80 direct and Break damage scale by `(1080 + 1500)/(1080 + 1400) = 129/124` relative to the immune dummy. [Control boundaries](../../../../crates/content/src/simulation/tests/sakiri_control.rs) include fractional DEF and clamping at zero.

## Automatic Support (bounded executable model)

`sakiri.support_packets_v1` completes the bound `GA_Sagiri_QTE` packet through
the existing engine entry path. Squash's saved public description explicitly
deals one Incantation hit to an area. One native packet reaches up to ten
living stationary dummies in range. Live source uses the 1.249921-second hit
and 1.778848-second completion. The explicit timing mode uses a 0.100-second
hit and 0.600-second recovery. Support admission has no standalone cooldown.
The owner's live stats and the target's live stats apply. Switching preserves
a launched hit, and source defeat cancels pending damage and grants.

Frozen `GE_Player_Sagiri_QTE1_Damage` provides Incantation/category H,
ChargeAdd **10.900**, UnbalValue **2.500** and zero Cycle. The frozen R3 row upgrades only
Normal/Skill/Burst; purchased QTE levels 1/8/10 therefore deal 2.000/3.428/3.998
ATK even with three selected awakening effects. Each packet grants once from
its first positive recipient, including when the primary dummy is immune or
defeated. Source distribution is 1/1 and eligible teammates 3/5; each applies its
own Charge Efficiency, carry, cap and overflow.

The [continuing Bopu script](../../../../examples/bopu-support-cycles.nte)
exercises three funded reaction entries and two targets at all five refinements.
At 1000 ATK the unbuffed level-1 hit is 2000, while Bopu's 18..30% additive
window gives 2360..2600. Three native 10.9 packets give the source 32.7 energy
and each teammate 19.62 across two recipients.

## Ordinary Normal chain

Five admitted Normal inputs deliver ten packets in stages [Melee1], [Melee2,Melee3], [Melee8,Melee4], [Melee5,Melee5,Melee5], [Melee6,Melee7]. Descriptions match these ordered native coefficient decompositions at all nine released talent levels. In particular, Melee8 is the small opening packet of stage three, not an eighth input. Native effective talents include Sakiri resonance_3. The input ledger retains the admission binding; hit receipts identify actual native packets.

### Caller-timed research scenario

Use the [caller-timed chain](../../shared/action-timing.md#caller-timed-normal-chains). See [`sakiri-normal-chain.json`](../../../../reviews/q10-game-action-binding/sakiri-normal-chain.json).

## Modeled input and recipient policies

The `sakiri.skill_animation_profile_v1` and `sakiri.burst_animation_profile_v1` models use the [direct contacts](#direct-contacts) and [input windows](#source-input-windows) above. The `sakiri.aoe_all_in_range_dummy_v1` model uses the [recipient cap](#recipients).

## Action packets and owner effects

- GA_Sagiri_Melee public primary packet is GE_Player_Sagiri_Melee1_Damage. Native coefficients at Normal levels 1/8/9 are 0.403/0.691/0.746; category A/Incantation metadata stays source-bound.
- An explicit `GA_Sagiri_Melee` input may select `GE_Player_Sagiri_AirAttack1_Damage` as one direct packet with Normal coefficients 0.500/0.857/0.925 at levels 1/8/9 and category X. The effective Normal talent coordinate, including resonance_3, supplies the coefficient. This executable input records `sakiri.direct_plunge_packet_v1`, leaves the ordinary chain unchanged, and does not pass through the ordinary-hit energy adapter. Its separate direct-packet energy policy is documented below. Natural jump/plunge legality, cost, recovery and timing remain unresolved.
- GA_Sagiri_Skill admits GE_Player_Sagiri_Skill1_Damage and delivers two native press hits with child packet GE_Player_Sagiri_Skill2_Damage. Native coefficients at Skill levels 1/8/9 are 1.678/2.876/3.106 (hit 1) and 2.322/3.979/4.298 (hit 2); category E/Incantation metadata stays source-bound.
- GA_Sagiri_UltraSkill admits GE_Player_Sagiri_UltraSkill1_Damage and delivers six native hits with four additional GE_Player_Sagiri_UltraSkill1_Damage instances and one GE_Player_Sagiri_UltraSkill2_Damage instance. Native coefficients at Burst levels 1/8/9 are 1.200/2.057/2.221 (five hits) and 3.000/5.141/5.553 (one hit); category Q/Incantation metadata stays source-bound.
- `sakiri.skill_burst_packets_v1` uses the live request times or the coincident caller-authored impact. Both use the all-in-range dummy policy. Eating Mode remains unbound.
- Existing A4 Wishful Reliance grant on Feast of Gluttony (+30% base ATK for 20 s to allies, excluding Sakiri), A5 Sensory Collapse, and A3 kill-stack damage bonuses remain preserved as partial kit models. Frozen Effect5 text says Devour Whole making the target airborne fully restores Feast of Gluttony's Ultimate Energy and immediately resets its cooldown; the qualifying Skill hit tops Sakiri up to capacity with flat restoration, bypassing Charge Efficiency and preserving fractional carry.
- Canonical arbitrary awakening selections: Effect3 defeat stacks, Effect4 Feast team ATK and Effect5 airborne reset use selected identity. Talent resonance_3 and debuff-conditioned resonance_6 damage use count; all existing timing and recipient hypotheses remain. Existing unsupported owner mechanics remain pending.

## Direct AirAttack packet energy

`sakiri.direct_plunge_packet_energy_v1` is a separate tested hypothesis for the exact direct input `GE_Player_Sagiri_AirAttack1_Damage`, whose frozen `DT_SkillDamageData.ChargeAdd` is 2.5. The first positive HP loss among the packet’s recipients triggers the shared hit-energy distribution once. Fatal damage qualifies. A cancelled packet or a packet without any positive HP loss produces no grant. Delivery-time recipient/source attribution and off-field delivery use the tested shared policy. Eligibility, recipient distribution and off-field behavior are explicit assumptions for this direct packet, not evidence of native plunge energy dispatch. The ordinary Normal/Skill energy policy remains separate.

Receipt: [`direct-packet-energy-owners.json`](../../../../reviews/q10-energy-ledger/direct-packet-energy-owners.json).

## Ordinary-hit energy continuation

`sakiri.ordinary_hit_energy_v1` is a bounded model for positive-HP-loss Normal and Skill packets: each packet grants its frozen `ChargeAdd` to the source at 1x and each eligible teammate at 3/5, then recipient efficiency, fractional carry, capacity, and overflow apply. The [caller-timed research case](../../../../crates/content/src/simulation/tests/ordinary_hit_energy/continuing_rotations.rs) specifies a 100-energy Burst and a 6 s Skill cooldown. Live scripts use 120 energy and 16 s. The research case starts at zero, performs four five-input Normal chains and two Skills, pays for Burst, then performs one continuation chain. Normal inputs occur every 800 ms, Skills at 16 s and 22 s, Burst at 23.2 s and the continuation at 25.2..28.4 s within a 35 s horizon.

The independent frozen-table oracle has 60 damage packets (50 Normal, 4 Skill, 6 Burst) and 54 energy packets (50 Normal plus 4 Skill; Burst ChargeAdd is zero). Four Normal chains contribute 82.408 ChargeAdd and two Skills contribute 18.600, so the source reaches 101.008 before Burst: 101 gross energy, no overflow at the compiled 120-capacity, then 100 spent. The continuation contributes 20.602, leaving 21 energy and 61/100 carry. Each other recipient receives 72 energy and 483/500 carry across the full rotation. With 1000 ATK, level-8 coefficients, and a 0.5 defense multiplier, the independent damage total is 32,218. See [`sakiri-continuing-energy.json`](../../../../reviews/q10-energy-ledger/sakiri-continuing-energy.json).

The scenario tests the authored compiled timeline in Rust and browser consumers. It does not establish native Normal/Skill energy eligibility, animation cadence, off-field delivery, recipient policy, or live readiness semantics; normal-chain reset and packet timing remain their named owner hypotheses. Natural AirAttack/plunge dispatch is outside this scenario.

## Implementation boundary

The consumed constant EffectFigure values live in the owner `parameters.rs`; unused/display rows stay outside Git. Seconds become exact microseconds; the .12 debuff bonus cap and .03 increment permit four contributions. Rust checks independently cover ten capped 6% defeat stacks, exact 15 s expiry and a continuing second lifetime, the additive 3%-per-debuff cap, and the existing 30%-of-source-base-ATK team grant with self-exclusion. This data migration preserves the bounded runtime recipients and does not establish the remaining kit branches.

- Natural AirAttack/plunge dispatch, hold/eating modes (Satiety/Swallow vs weak enemies/props), and A2 (`UltraSkill_Damage_LV2` `TargetMass` scaling) remain unmodeled in anonymous-dummy simulations; Scorch Enhancement (BT >= 2), Impish Trick DEF debuff (BT >= 4), packet Esper Cycle (`HeterochromeAdd`), and 16 s Skill cooldown are implemented.

## Open questions

- **Real timing/admission:** Native playback and buffering details remain open. The live rate-one gates and their completion fallbacks are recorded under [source input windows](#source-input-windows).
- **Eating mode & digestion state machine:** Eating mode hold costs, swallow/spit action rules, digestion ticks, and A6 multi-target digestion.
- **Target airborne detection & A5 reset:** The floating-effect task/callback and selected energy/CD-removal carrier are documented in the [client evidence](evidence.md). Native control/task admission, repeated-callback handling, energy-mode settlement and actual cooldown removal remain open.
- **Spatial geometry & targeting:** Skill AoE and Burst delivery use the all-in-range dummy contract; native geometry is outside product scope.

- Resolve natural jump/plunge dispatch, timing and resource/cancel rules, hold/eating costs and reset rules, Scorch Enhancement trigger/refresh, native Impish Trick control/application ordering and expiry, natural AirAttack energy eligibility, and remaining awakening gates. The DEF child, control callers, magnitude and predicate are documented in the [client evidence](evidence.md). The direct one-packet AirAttack input uses `sakiri.direct_plunge_packet_energy_v1` as a tested energy assumption; its exact source row and settlement limits are in the known card. This does not establish natural plunge eligibility.
