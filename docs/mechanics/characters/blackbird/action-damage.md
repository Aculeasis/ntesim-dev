# Blackbird

`character:1042` · Psyche · Transformation, Malice and B2 reactions

[Damage](#damage-packets) · [Timing](#native-source-input-windows) · [Effects](#combat-effects) · [Limits](#open-questions)

[Blackbird Malice and coordinated damage](malice-and-coordinated-damage.md) · [Ordinary and transformed actions](actions.md) · [Client evidence](evidence.md)

## Packet, timing and state rules

### Damage packets

**Mixed.** Preserve full arrays from [consumed typed damage rows](../../../../crates/data/src/native_damage/blackbird.rs), effective normal/Skill/Burst investment shared with its evolved counterpart, QTE its own investment; R3 adds 1 to Normal/Skill/Burst/evolved counterparts, not QTE. All ordinary and Malice-extra packets are **Psyche/ATK**, ordinary live CR/CD (FixedCritRate0 is the no-override sentinel). Coefficients below are level 1/8/9 checks. Bird uses Skill talent. Each evolved extra's coefficient calculator explicitly reads **Normal level**, even on Skill/QTE/Burst; this is independent from the primary packet's talent.

| Suffix after `GE_Player_BlackBird_` | Count | Coefficient 1 /8 /9 | Charge / Cycle / Break per primary packet |
| --- | ---: | --- | --- |
| Melee1_Damage | 1 | .237 /.406 /.439 | .838 /1.161 /.141 |
| Melee2_Damage | 2 | .487 /.835 /.901 | 1.726 /2.391 /.291 |
| Melee3_Damage | 4 | .301 /.516 /.557 | 1.066 /1.476 /.180 |
| Melee4_Damage | 5 | .258 /.442 /.478 | .913 /1.265 /.154 |
| Melee5_Damage | 5 | .364 /.624 /.674 | 1.289 /1.785 /.217 |
| Branch1_Damage | 1, Roostcall from any eligible branch montage | 1.139 /1.952 /2.108 | 4.08 /5.6 /.7 |
| AirAttack_Damage | 1 | .476 /.816 /.881 | 1.68 /2.3 /.3 |
| PerfectEvade_Damage | 1 | 1.275 /2.185 /2.360 | 3 /4.2 /2.5 |
| QTE_Damage | 1 | 2 /3.428 /3.702 | 7.56 /0 /2.5 |
| Skill_Damage | 4 | 1 /1.714 /1.851 | 1.89 /2.6 /.325 |
| SkillAssist_Damage | 1 per coordinated bird | 2 /3.428 /3.702 | 2 /3.34 /.4 |
| UltraSkill_Damage | 9, transformation Burst | .467 /.800 /.864 | 0 /0 /.278 |
| Evolve_Melee1_Damage | 2 | .325 /.557 /.602 | .974 /1.353 /.162 |
| Evolve_Melee2_Damage | 5 | .222 /.380 /.411 | .665 /.924 /.111 |
| Evolve_Melee3_Damage | 6 | .210 /.360 /.389 | .630 /.874 /.105 |
| Evolve_Melee4_Damage | 1 | 1.355 /2.322 /2.508 | 4.066 /5.648 /.678 |
| Evolve_Melee5_Damage | 6 | .471 /.807 /.872 | 1.414 /1.963 /.236 |
| Evolve_Branch1_Damage | 5, Bestowed Grace | .432 /.740 /.800 | 1.302 /1.798 /.217 |
| Evolve_Branch2_Damage | 5, Tidings Unto All | .404 /.692 /.748 | 1.218 /1.682 /.203 |
| Evolve_AirAttack_Damage | 1 | .560 /.960 /1.037 | 1.68 /2.3 /.3 |
| Evolve_PerfectEvade_Damage | 1 | 1.260 /2.159 /2.332 | 2.52 /3.5 /2.5 |
| Evolve_QTE_Damage | 1 | 2 /3.428 /3.702 | 6 /0 /2.5 |
| Evolve_Skill_Damage | 4 | 1.05 /1.800 /1.943 | 1.26 /1.75 /.2 |
| Evolve_UltraSkill_Damage | 7, finishing Burst | .900 /1.542 /1.666 | 0 /0 /.357 |

Derived sums at 8: ordinary **17 packets/9.470 ATK/19.564 charge/27.097 Cycle/3.298 Break** (source-row arithmetic corrects historical 27.135/3.421); evolved **20primary packets/12.338 ATK/21.603 charge/29.996 Cycle/3.603 Break**. Four-hit ordinary Skill is 6.856, evolved Skill7.2; transformation Burst7.2 and finisher10.794, without later upgrade/Malice modifiers. Ordinary Branch1/2/3 montage names all map the **same single** Roostcall row, not three chained damage skills. Evolved Melee5 uses one spawned actor with period .12/cap 6, not six actors or 12 primary hits. Plunge main coefficient multiplies by `1+h`, explicit scenario height bonus 0..1; no arbitrary height-speed curve or automatic maximum. All source primary packet resource channels remain separate from Malice.

**Separate Malice damage:** each successful evolved main impact that consumes resource produces **one** matching `Evolve_<action>_Extra_Damage` packet with coefficient `k_normal_level * consumed_malice`, or `(k+k3)*consumed_malice` with selected **individual A3**. Source base row is 0 and helper supplies **CoefAdd**, not CoefModify/general damage. Native `DT_BlackBirdEffectFigure` gives `k(1/8/9)=.28/.479871/.518260`, `k3=.14/.239935/.259130`; retain all 13 source entries. Choose atomic resource capture before spending, bounded at min(liveMalice,action threshold), never a later read of already spent 0. Extra uses captured amount/coefficient/causal action/recipients, live ATK/bonuses/DEF/RES and a separate ordinary critical draw at its own delivery. Do not merge it into the parent's critical roll/HP packet or grant raw energy/Cycle/Break: all Extra_Damage rows have zero resource channels and native **category A**, including QTE/Skill/Burst extras. Their primary category remains A/X/Z/H/E/Q as listed in native rows. A stale table name cannot turn an Extra into an E/Q action bonus.

Thresholds per **connected primary packet**, not per dummy, are: Melee1 .541591;2 .369949;3 .349951;4 2.258020;5 .784891; Branch1 .719900;Branch2 .673240; plunge .933204; riposte2.099708; QTE1.666435; Skill3.25. Each has matching direct Extra request except Melee5's located .033 s intermediate FINISH route. At full stock an evolved chain spends **11.999999**, leaving all source decimals exact; its Malice coefficient sum is `11.999999*.479871=5.758451520129` at 8. A3 raises the gain curve by half, not another +.50 absolute ATK on each main packet. At Malice.1 the first Melee1 spends .1 and adds coefficient .0479871, not .479871 and not a.1% ordinary bonus. At 0 the primary still executes but no positive extra damage packet is fabricated.

**Finisher:** its first UltraSkill.1 request is the only mapped extra path; six UltraSkill.2 events are primary-only. With **A1**, a positive HP hit from the first packet captures and spends all remaining Malice once (max 60). It delivers one matching extra with coefficient `k*capturedMalice`, or `(k+k3)*capturedMalice` with individual A3. Without A1 **do not call the extra helper's unassigned absent-marker branch**; the main 7 packets still execute and preserve Malice. `Evolve_UltraSkill_Damage_checkLV1` is a conditional/resource caller with empty coefficient arrays, not an eighth main hit. This reconciles the source A1 gate, first-event mapping and finite resource conservation; native pre/post-spend call order remains an explicitly inferred implementation choice.

Ordinary A2 and R3 coefficient changes bind **CoefModify**, interpreted as relative coefficient multipliers: A2 ordinary Skill ×2, R3 transformation Burst ×2, A1 evolved Skill ×2.5, R3 finishing Burst ×1.5. They do not add1/1.5 directly to the ATK coefficient or multiply the separate Malice CoefAdd a second time. Source calculators return1/1/1.5/.5 with their actual markers; absent marker explicit 0 means neutral multiplier 1. Individual A3 only changes the Malice-extra gain curve. At base Skill8, A2 gives 3.428 per hit (13.712 total), not 2.714; a bare1000 ATK first evolved Skill hit with A1/base 1.8 plus Malice-spend 3.25 gives main 4500 and separate 1559.58075, before other zones, not `(1.8+1.5+1.55958075)*1000`. The selected relative interpretation follows CoefModify versus CoefAdd and the repeated percentage descriptions; it corrects historical absolute-add implementations without changing their receipts.

The reaction enhancement's `GE_Reaction_4_new_1042_Damage` is a separate capped **fixed pending-settlement Mental** amount, not another attack coefficient; its complete rule belongs to effects/dependencies. Source review: [ordinary/evolved coefficient helpers](evidence.md#ordinary-a2-and-resonance-coefficient-consumers), [Malice formulas and delayed calls](malice-and-coordinated-damage.md#extra-coefficient-branches-and-delayed-request), frozen skill description numbers, [current public full kit](https://neverness.app), `DT_BlackBirdEffectFigure` and named source CDOs in original/supplement bundles.

### Action timing

The timing model advances montage progress at one asset second per combat second. Each primary packet that applies positive HP loss delays subsequent progress by `duration × (1 − rate)` once across all targets. Malice extras add no pause. The damage GE defaults supply `HitPauseData`, and the montage notifies and GA effect maps identify the packets. Ordinary Normals, both Skills, all branches and evolved Normals 1–4 use 0.03 s at rate 0.01 (29,700 µs lost). Evolved Normal 5 uses 0.03 s at 0.5 (15,000 µs), plunge, riposte and QTE use 0.13 s at 0.01 (128,700 µs), and transformation Burst uses 0.067 s at 0.3 (46,900 µs).

`GE_Player_BlackBird_Evolve_Skill_Damage` explicitly sets `HitPauseData.AttackDilationTime=0.03` and `AttackDilationRate=0.01`. With four connected hits, the `Blackbird_Evolve_Skill` montage contacts occur at 133333, 307019, 509242 and 773094 µs. Recovery takes 894130 + 4 × 29700 = 1012930 µs. The finisher GE specifies rate 0.001 without a duration. Neither `GE_BlackBird_DamageBase` nor `GE_DamageBase` supplies that duration, so the model retains no finisher pause pending evidence of the native default.

| Action | Primary hit progress coordinates | AnySkill recovery coordinate |
| --- | --- | ---: |
| Normal1 | .14994475 | .75591975 |
| Normal2 | .10052954,.36498323 | .7339425 |
| Normal3 | .33417627,.38361928,.45063588,.51631886 | 1.7302052 |
| Normal4 | .26699644,.3338795,.40135658,.46760905,.5342906 | 1.2989099 |
| Normal5 | .23370183,.35172206,.47744727,.60320276,.7178988 | .9164833 |
| Roostcall, all 3 branch montages | .20047607 | .75721043 |
| Ordinary plunge, after authored landing | .053784 | .28124905 |
| Ordinary riposte | .28227764 | .9036751 |
| Ordinary QTE | 1.0002216 | 1.3331809 |
| Ordinary Skill | .067548856,.41632304,.7170708,.9017731 | 1.3326912 |
| Transformation Burst | 3.2175567,3.458336,3.707061,4.149342,4.250603,4.349944,4.450082,4.54971,4.649931 | 5.118154 |
| Evolved Normal1 | .16745183,.35073686 | .9869099 |
| Evolved Normal2 | .093687,.23225366,.3675626,.39968485,.43489504 | .7626522 |
| Evolved Normal3 | .18380167,.365976,.4173092,.46672165,.51726854,.56689256 | 1.7506349 |
| Evolved Normal4 | .23295267 | 1.0643272 |
| Evolved Normal5 | spawn at .3371184, then 6 real-time actor hits at spawn+.12*n, n=0..5 | 1.1781635 |
| Bestowed Grace | .61771244,.7339041,.85248506,.96751726,1.08383 | 1.345821 |
| Tidings Unto All | .14384507,.28379494,.44197342,.5824538,.7306768 | .97510856 |
| Evolved plunge, after landing | .100642994 | .281249 |
| Evolved riposte | .22595885 | .83927536 |
| Evolved QTE | .8781806 | 1.1679292 |
| Evolved Skill | .13333334,.2773192,.44984162,.6839939 | .8941296 |
| Finishing Burst | 2.4333334,2.5833333,2.7333333,2.8833334,3.0333333,3.1833334,3.3505173 | 4.0833335 |

Derived uninterrupted ordinary chain **5.94036065 s**, evolved chain **6.2484877 s**, ordinary Skill1.4514912 s and transformation Burst5.540254 s. Actor periods are real-time, not montage progress: pausing its owner does not spread the six Melee5 hits over .675 s. Recovery still accounts for all 6 owner pauses, so it finishes after the last actor packet. This is checked against both the six-packet limit and the montage window, rather than treating one actor as six casts.

The executable `blackbird.ordinary_clock_v1` binds ordinary Normal1..5 and Skill to these source coordinates, rounded to microseconds before the shared Rust hit-pause projection. Independent Rust checks establish17 primary contacts and full-chain recovery 5.940361 s, four Skill contacts 67,549/446,023/776,471/990,873 µs with recovery 1,451,491 µs, no pause on zero applied HP, one pause across all AoE recipients and an independent 16 s Skill cooldown. Normal continuity uses actual recovery plus 2 s, including the inclusive boundary. The legal native bird fixture also runs two continuing controllers with this clock, aggregation and seeded replay. Burst/form and transformed-secondary clocks plus early cancel gates remain separate required bindings; the historical caller-clock model remains available when this bounded clock is absent.

Cancellation uses the **earliest applicable** gate, not always AnySkill. In stage order 1..5 ordinary Jump gates are `.18454874,.336276,.36836368,.88835806,.7656156`; Skill gates `.3330773,.50201637,.66792464,.6390141,AnySkill`; Move `.7543125,.7520547,1.0017732,1.3012999,1.2868648`. Evolved Jump `.17306578,.10392535,.17535761,.18590695,.52413434`; Skill `.6442127,.57939017,.9664505,AnySkill,AnySkill`; Move `1.0106286,.7696378,1.752073,1.0549064,1.8475844`. AnySkill also admits the next Normal. Roostcall Jump/Skill/Move `.250451,.66748893,1.010329`; Bestowed Grace `.66632885,1.1999046,AnySkill`; Tidings Jump .8402419/Move 1.762101/SkillAnySkill. Ordinary/evolved plunge Jump .149206, Move .77753407/.52225524. Ordinary/evolved riposte Jump/Skill0, Move=AnySkill. Ordinary Skill Jump .288606/Move 1.526221; evolved Skill Jump .83597463/Move 1.0074825. Transformation Burst Jump/Skill/Move 5.044123; finisher all gates4.0833335. QTE ordinary Jump=AnySkill/Move 1.3354977; evolved Jump 1.274009/Move 1.2715421. Add only pauses already caused before the gate. Gates permit early cancellation even before all hits: cancel removes remaining montage-bound requests; already spawned actors and captured extras continue.

The ordinary and evolved QTE switch locks end at 1.344509 and 1.266940 montage seconds. Both land after their respective attack recovery gates. The transformation and finisher use their distinct [cinematic and switch markers](#relative-combat-timer-binding). Source timing provisionally borrows the Skill Jump openings for switching. With all prior hits connected, ordinary Skill opens at 288606 + 29700 = 318306 µs and evolved Skill at 835975 + 4 × 29700 = 954775 µs. Those casts finish their pending requests after an eligible switch. After Normal, branch, Plunge, Riposte or Dodge the completion fallback still applies. Ordinary field-exit cleanup retains spawned effects and pauses form duration. AppearMelee uses the Normal1 model. Plunge landing starts its own montage clock after the authored airborne interval. The landing montage's Jump gate is 149206 µs after landing plus any reached hit pause, for either form.

Cooldowns start at commitment and advance on the World clock. Ordinary Skill uses 16 s, transformation Burst uses 20 s and evolved Skill uses 1 s. These have separate handles which survive entering or leaving form. The finishing Burst uses its own action recovery with zero cooldown. Ordinary and alternate Normals, plunge and riposte rely on recovery and admission. Qualified switches own QTE admission. Time-stop and sequence components follow the [relative combat timer binding](#relative-combat-timer-binding).

Extras: finalize the unresolved inherited duration policy as one delayed periodic execution at **primary real hit+.067**, from duration .1/period .067/no immediate. Melee5 alone uses its located intermediate FINISH.033, hence **+.100**. Do not also schedule the unused intermediate on direct routes. Rationale: only one tick fits .1, and a single request must conserve the atomic spent resource; instant-plus-period or direct-plus-intermediate would duplicate it. These are inferred delivery times; the serialized missing parent policy remains a factual limit. Pending packets survive normal field exit/form expiry, cancel on target death/scene termination, and never refund consumed Malice.

### Resources and admission

The form clock advances on field. World cooldowns and party energy grants can continue off field. The finisher leaves the original team ATK deadline intact.

**Mixed.** Ultimate Energy has capacity 100 and defaults to 0. Primary `GA_BlackBird_UltraSkill` spends 100 at successful commit and starts its 20 s cooldown. The finishing Burst `GA_BlackBird_Evolve_UltraSkill` requires the transformed state. It [costs no Ultimate Energy and has no separate cooldown](evidence.md#malice-marks-and-form-cooldowns). Energy continues accumulating from allied and self hits during form. Form expiry and Malice depletion preserve the Energy pool. Other combat attacks have zero Ultimate Energy admission cost. Ordinary dodge costs 15 stamina from the declared [stamina scenario profile](../../shared/energy-and-gauges.md).

Malice is an exact nonnegative resource capped60. Battle entry grants 20 once via TanFan ENTER_BATTLE; leaving combat schedules one further20 after 4 s if still out of combat (LeaveBattle duration 4.1, first periodic4, no immediate); re-enter cancels that pending out-of-combat callback and grants the distinct new entry20, clamped60. It is not 20 every4 combat seconds. Ordinary connected primary packets gain: Normal1 .857919,2 1.762896,3 1.089593,4 .933937,5 1.317647; plunge1.723077; riposte4.615385; Roostcall4.123077. One full ordinary chain gains **20.000003**, once per packet regardless target count. Gains require positive HP application, matching raw resource admission; never per dummy. Ordinary Skill's Skill.2 marker at 0 grants 40 once even if its later hits miss. QTE.2 at 1.0024883 grants 20 with B4, not the packet's zero Malice row. Successful parry grants 20 at its explicit PARRY_ATTACK event, separate from dodge damage. A6 accepted bird grants 4 only outside transformation. Transformation suppresses these ordinary gains; the specific R3 transformation-commit20 is an explicit exception. Both public no-gain-in-form and specific R3 grant remain meaningful.

Evolved packets spend only on successful positive primary HP application, using the thresholds in packets. Reserve/capture/spend once for the causal packet, then enqueue its extra; at 0 the primary is still legal. Miss/invulnerable/no living recipient spends nothing. Partial stock spends the remainder, without a negative pool or threshold-level admission restriction. With A1 the finisher's first packet spends all then-live Malice once if it applies positive HP loss; it does not prepay60 at cast. Resource conservation checks: full evolved chain11.999999; full evolved Skill13; two of each spend 49.999998 from 60, leaving10.000002. No integer rounding of Malice. Ordinary Skill activation also clears/rearms its bird controller and **fills Cycle gauge to 100 once**, before damage and even on miss; keep source HeterochromeExecution distinct from Ultimate Energy. Its four packets still have their own Cycle/charge rows and cap overflow. Duplicate hybrid callbacks share the same cast ID and cannot repeat the fill or 40 grant.

Use [shared exact charge/carry, per-packet positive-HP gate, per-ally .6 share and Cycle rules](../../shared/energy-and-gauges.md). Each actor's efficiency applies to its own received energy; multiple recipients do not multiply source energy. Save charge integer/carry/overflow, Cycle integer/carry/overflow and Malice independently across waits, switches, forms and cycle boundaries. Admission also requires living active actor, required target/airborne/riposte/branch authorization, cooldown and recovery; no implicit waiting or resource reset on failure. Burst mesh replacement is a declared successful zero-delay callback in stationary-dummy baseline; native callback timeout2 s is a failure diagnostic/incomplete run, not delayed damage. Inferred transaction: reserve energy/CD until successful callback, release reservation on timeout, never count failed execution as a successful comparison.

### Passives and awakenings

**Mixed;** source markers/curves are `1042AwakenEffect`, `DT_BlackBirdEffectFigure`, owner GA/CDOs; [public kit](https://neverness.app) resolves the native dispatcher gaps. Enable B2/B4 by breakthrough, individual awakenings by selected identity, R3/R6 by selected count. Do not confuse curve legacy suffix Level 2 with the actual Level 6 gate.

| Selection | Complete damage-relevant rule |
| --- | --- |
| B2 | Stain base 1.3 and duration 20; Nova cumulative settlement/reapplication in the linked effects specification, enabled while Blackbird is on the deployed team, including off field. |
| B4 | Ordinary QTE marker adds 20 Malice once; evolved QTE has its own spend row and no ordinary QTE.2 marker, so does not receive a fabricated extra20. |
| A1 | Evolved Skill main coefficients ×2.5; the finisher's first primary packet spends all remaining Malice for one extra if it deals positive HP damage. |
| A2 | Ordinary Skill main ×2; form DEF adds .20 of base DEF; evolved Skill commit heals own HP by 4×baseATK, capped at MaxHP. No heal for each of 4 hits; require the A2 marker. |
| A3 | Malice k3 curve adds to k on all eligible extras; not R3 and not an unrelated main coefficient bonus. |
| A4 | Transformation Burst's team ATK+.20 lasts25 instead of 15; same recipients also gain general damage+.12 for 25. Do not stack both base and replacement ATK carriers. |
| A5 | Blackbird positive HP packets apply Psyche/Lakshana/**Chaos** RES-.08 to each hit recipient for 25, one source stack, refresh expiry. Source `CutDef_an` explicitly binds DamageResistChaosBase despite its legacy Incantation curve name. Causal packet uses old RES, following packets see new RES; no per-hit 8% stacking. |
| A6 | Transformation Burst UltraSkill.3 grants own Psyche damage+.25 for 25; successful coordinated bird adds 4 Malice out of form. |
| R3, count>=3 | +1 Normal/Skill/Burst talent, shared with evolved counterparts, not QTE; transformation Burst main ×2, finishing Burst main ×1.5, successful transformation callback adds 20 Malice once. |
| R6, count>=6 | Whole deployed party CD+.30 as composition effect while Blackbird remains on the team, including off field and after defeat. The native carrier declares `CheckSourceDeath=false`. |

The form's native CritDamage curve is **0**; it is not another .30 on top of R6. Team ATK increases use base ATK, not compiled final ATK; e.g. base 1000/final 2000 becomes 2200, not 2400. Heal with base 1000 is 4000, even if buffed finalATK2200. A5 affects ordinary positive main/extra/bird packets without changing fixed Nova settlement; callback guards prevent the settlement from recursively modifying its already fixed amount. All short-lived source-cast buffs are cap 1/refresh, not per-target duplicates; independent external-source stacking follows the shared stat zones. Combat unlock/passive markers are not toggleable omissions at baseline BT6.

### Alternate actions and forms

**Mixed.** Ordinary Normal uses stages 1..5 then wraps1; a different action or field exit resets stage. Continuity is allowed through the previous stage's full recovery and until 2 action-clock seconds **after recovery**; later input starts at 1. This inferred recovery-relative rule replaces historical 2 s-between-starts, which would reset legal multi-hit chains solely because their own recovery exceeded the gap. Holding after ordinary stages 1/2/3 selects Roostcall (one identical packet row); native ordinary hold threshold .2 is used after a legal branch/cancel window. Evolved hold after stage 2 selects Bestowed Grace; hold during Bestowed Grace or evolved Skill selects Tidings Unto All. Adopt the same .2 s hold threshold for evolved branch admission where source threshold is absent, explicitly inferred from the ordinary input family; hold time elapses on the real axis and cannot manufacture a branch before its gate. A branch replaces, not appends free damage to, an unfinished montage. Completion resets the Normal stage. Plunge uses an authored landing interval/height bonus and its ordinary/evolved row; no airborne loop without a fresh airborne event. Explicit critical dodge consumes the one-use riposte authorization for the current form's row. Public “No Quarter” parry is its own event; never equate all ordinary evades with success.

Successful primary Burst switches ordinary abilities to `GA_BlackBird_Evolve_*` and gives hitstun immunity. Selected single-player/non-hybrid form timer is **21.5 on-field World seconds**, from native 16+5.5 calculator at successful mesh callback; Hybrid profile16 is separately declared, never silently mixed. The shared cinematic pause freezes the form timer during the primary Burst; the historical 15.959746 controllable-second subtraction no longer applies. The native finisher-permission carrier is 26 s in non-Hybrid and 16 s in Hybrid. Finisher admission in the simulator follows the main form window. The form clock pauses off field and resumes on re-entry. Evolved Skill permission, cooldowns, team buffs, marks and ordinary reactions use World time. Finite pending actors use their declared action contexts. Natural expiry removes replacement abilities and permission and resets Normal stage, preserves Malice, charge, cooldowns, pending packets and live external buffs. Already committed actions retain their captured row/form; expiry does not retroactively change an evolved packet into an ordinary one.

Evolved Normal5 **Melee.5_1 at progress .35128844** (not after all 6 actor hits) grants a 30 s cap 1/refresh Skill permission. Actual successful transformed parry grants the same permission. Evolved Skill requires permission plus its 1 s CD; Skill.2 at progress 0 removes it and performs A2 heal once. Cancellation after that cannot refund the permission or duplicate the heal. A pending Melee5 actor survives switching/expiry with its 6-hit cap and original Malice-spend behavior. Form-loss clears unspent evolved-Skill permission. The optional finisher requires live form and is free. It ends form at commit and delivers seven main packets, with the A1 extra tied to the first packet. The UltraSkill.3 event at finisher progress 0 has no matching damage/buff map and does not grant the primary Burst's team buff again. Neither the unbound Transform_test carrier nor class names add another automatic form. Source callback order/permission cleanup are finalized inferences checked against finite replacement lifetime and no use of form-only actions after expiry.

The bird is the only mandatory off-field damage mechanism, specified in [selected subsystem rules](malice-and-coordinated-damage.md#malice-bird-and-reaction-rules). Its cast generation/marks survive field exit; owner death stops new coordinated triggers but already committed packets retain normal pending-hit treatment. Fly/long-evade/GSkill movement has no outgoing damage in these tables; overworld flight is combat-ineligible. Stationary-dummy movement itself contributes no damage, but authored dodge/parry/proximity scenarios still pay time/stamina and preserve their actual effects.

### Combat effects

**Mixed.** The [complete subsystem rules](malice-and-coordinated-damage.md#malice-bird-and-reaction-rules) own every Malice extra, mark refresh/rearm, bird trigger/ICD/count, B2 Stain/Nova settlement/cap/filter/reapplication and cleanup rule. Do not use the historical alternative fixtures in place of those decisions. Roostcall applies one target movement restriction/70% speed reduction for 5 s, refresh not stack; source curve `Branch_SpeedCut=-.7`, duration 5. Treat imprisonment as no target movement during that same window, with no extra damage/vulnerability or invented boss-immunity multiplier. Stationary dummies are already in range, so restriction itself contributes zero extra damage; explicit incoming-action scenarios must respect that state.

Transformation Burst **UltraSkill.3 at progress 3.1669266** applies team ATK+.20 for 15 s (A4 replaces with 25 and adds general damage+.12 for 25). It is a buff event, **not a tenth primary hit**. Current living deployed teammates receive it, including off-field actors; it follows recipients through field changes, not a zone/proximity aura. Target cap 1 per source, refresh on a later primary Burst; real clock, expiry independent of form pause, source death does not clear the already applied team buff (`GlobalCheckSourceDeath=false`). Later roster changes do not retroactively grant a cast buff. A6 own Psyche+.25 for 25 is emitted at that same marker only with A6. A2 form DEF+.20 lasts only the form, A2 heal executes once at evolved Skill's progress 0. A5/R6 lifetimes, recipients, replacement and after-hit order are in passives. No phantom form CritDamage is added from the zero curve. These source-bound effects and the linked finite subsystem constitute all damage-relevant owner buffs/debuffs; hitback/flight visuals are not damage packets.

### Recipients and dependencies

**Mixed.** Declared scope is stationary all-in-range living dummies. Native DamageRange/Female051/BlackBird target-type bindings select an **AoE full-coefficient** train for Normal, Roostcall, plunge, riposte, QTE, both Skills and both Bursts. No located numeric recipient cap or splitting rule applies; each request hits each eligible dummy once, sorted by stable target index. Re-evaluate live eligibility at the scheduled primary hit; no target reselection creates additional packets. Each Malice extra captures the corresponding primary connected set and never widens it; one death removes just that pending recipient. Evolved Normal5's actor owns6 total pulses, not 6 per target. Resource gains/spends, bird count/ICD and hit pause are once per causal packet, while HP, RES debuffs and Nova accumulators remain per recipient. Bird has one chosen trigger target followed by full AoE to all live dummies. Thus doubling dummies doubles uncapped HP contribution without doubling its 5-budget, energy or Malice spend. Plunge height is an explicit 0..1 bonus scenario; no coordinates/native geometry are required.

Use [damage/stat zones](../../shared/damage-and-stat-zones.md), [equipment build rules](../../shared/equipment-builds.md), [charge/gauges](../../shared/energy-and-gauges.md) and [cycles/Break](../../shared/cycles-and-break.md), with the linked B2 exceptions. QTE requires a qualified adjacent-element switch spending outgoing 100 Cycle; ordinary switch does not execute free QTE. Blackbird is Psyche, so pairs with Lakshana for Stain and Chaos for Nova; the triggering pair selects shared reaction owner/CI normally. Do not substitute Blackbird's CI for the actual Stain damage actor or ignore another owner's Nova-end/Discord listener. Break packets use listed Unbal once per recipient and the target's declared bar, immunity/acceptance/reset profile; no hidden universal broken-damage multiplier is introduced. A5 Chaos shred does not affect Incant packets or the fixed B2 settlement. Ordinary zero-bar training configuration has no Break event; a breakable profile must retain live gauge across both cycles. Select explicit proximity/critical-dodge/parry/incoming-damage conditions when used, with their real costs/time, rather than auto-proccing them in a solo dummy case.

Implementation owner state is Malice plus charge/Cycle ledgers, Normal stage/recovery-relative continuation deadline, separate ordinary/evolved cooldowns, live form/permission clocks, one 30 s evolved-Skill permission, one-use riposte authorization, bird generation/marks/count/deadline, per-source temporary effect handles and per-target B2 Nova accumulator/lineage. Queue entries preserve cast/packet/generation IDs, captured recipients/spend/coefficient/form, real delivery time and critical RNG. Source death disables fresh owner action/controller admission; already cast team buffs/pending packets follow their specified retention. Reactions settle HP before owner after-hit listeners; a delayed extra does not consume Malice again or recurse into itself. These rules name code-level state and causal order without requiring native dispatcher recovery.

### Continuing rotations

The [form cycle](../../../../examples/blackbird-form-cycles.nte) covers transformation, Evolved Strikes and the finisher. The [bird cycle](../../../../examples/blackbird-bird-cycles.nte) exercises continuing Malice and autonomous hits.

## Native source input windows

The October player `BlackBird_Melee1..4` and `Blackbird_Evolve_Melee1..4` JumpSections provide the modeled same-form continuation at 380824, 568872, 733921 and 633333 µs and at 448449, 533333, 1000000 and 416668 µs respectively. Add reached hit pause. Terminal restart and cross-form input use the completion policy. The native held-input arbitration and the use of buffered inputs remain unresolved.

The [ordinary/evolved window script](../../../../examples/blackbird-input-windows.nte)
reaches unfinished-montage Roostcall, Bestowed Grace and Tidings through
`window=hold` and ordinary `attack[hold=200ms]`. The native selector retains
its stage/form conditions, hold lead-in and cancellation gates; source copies
no timing constants. Native Jump, Skill and paid Dodge/Riposte use their own
windows. Existing owned frame/cost tests remain authoritative.

Source checks independently retain the ordinary 214249 µs yield and 614725 µs
Roostcall contact, stage 3 Jump at 1977027 µs after only prior hitlag, committed
Normal2 extras after replacement, and six spawned Normal5 packets after Jump
even when all targets are immune. Two ordinary and two evolved branch cycles
retain continuing state, source artifacts, completion metadata and full native
replay. A window alone changes no native damage/RNG result; a following tap
still fails at its real recovery boundary.

## Relative combat timer binding

The October ability exports bind `GA_BlackBird_UltraSkill` to the Default section
of `Blackbird_Evolve_UltraSkill`, with `Common.EndAbilitySkill` at 5.021767
montage seconds. The replacement finisher `GA_BlackBird_Evolve_UltraSkill` binds
the Default section of `Blackbird_UltraSkill` on the ordinary player mesh,
with `Common.EndAbilitySkill` at 4.050000. These markers supply the modeled
cinematic releases. The ability defaults start a switch restriction in both
routes and their `BP_CantChangePlayerNS` windows end at 5.033333 and 4.066667
respectively. The simulator admits a direct switch at the later of the scene
release and the projected switch window, subject to the shared switch cooldown.
All primary Burst packets precede this window. A connected transformation
projects nine 46900 µs pauses, giving the cinematic release at 5443867 µs,
direct switch at 5455433 µs and ordinary control completion at 5540254 µs.
The finisher has no selected contact pause. Commitment owns the cinematic by
cast generation, and defeat or cancellation clips the executed interval.
Continuing effects keep their own clocks. See [shared clocks](../../shared/clocks-and-action-timing.md).

## Ordinary Normal chain

The five Normal stages deal 1, 2, 4, 5 and 5 hits (17 total) at the effective talent level including R3. Evolve forms and Malice transitions are not inferred from ordinary input execution.

### Caller-timed research scenario

Use the [caller-timed chain](../../shared/action-timing.md#caller-timed-normal-chains) with Blackbird's [packet groups](#primary-packet-groups). See [`blackbird-normal-chain.json`](../../../../reviews/q10-game-action-binding/blackbird-normal-chain.json).

### Primary packet groups

`blackbird.primary_packet_groups_v1` binds each ordinary Normal/Skill/transformation-Burst packet to all living in-range dummies, with recipients ordered within that packet and one causal resource group. The admitted primary's coefficient/metadata are cloned for additional recipients; child packets retain their own native coefficients. Equal-time packets remain distinct groups. A dead target 0 cannot suppress the resource opportunity of a surviving recipient.

| Attack | Packet groups | Raw Energy | Cycle from hits |
| --- | ---: | ---: | ---: |
| Normal chain | 17 | 19.564 | 27.097 |
| Ordinary Skill | 4 | 7.56 | 10.4 |
| Transformation Burst | 9 | 0 | 0 |

Custom primary coefficients stay independent of child rows. In the custom cases, Skill3 deals 1500 per recipient and Burst3 deals 1800 with team ATK. The [caller-timed rotation](../../../../examples/blackbird-primary-groups.nte) expands 42 groups into 84 HP packets. See [transformed actions](actions.md#transformed-secondary-actions-and-control-events) for form timing and Malice spending.

## Cycle gain and Skill fill

`combat.packet_cycle_accrual_v1` grants Cycle on positive HP loss once per living owner's packet group. Normal stages give 1.161/2.391/1.476/1.265/1.785 per packet, Skill gives 2.6 and Burst/QTE give zero. Explicit overlays require `HeterochromeAdd` even at zero. Evolved and alternate rows bind when their actions execute.

Four chains leave 100 Cycle + 0.388 carry with 8 overflow and 78.256 Ultimate Energy. Spending 100 Cycle on a qualified switch and landing another first Normal leaves 1.549 Cycle. At 1.5 Cycle efficiency one chain yields 40.6455 Cycle and the same 19.564 Energy.

`blackbird.skill_cycle_fill_v1` fills missing whole Cycle to 100 on admission, before damage, even on a miss. It ignores efficiency and preserves carry, overflow and Energy. A first Normal grants 1.161, Skill fills 99 and two connected Skills add 10.4 each, leaving 100 Cycle, 20 overflow and 0.961 carry. A rejected Skill after spending 100 leaves the pool empty. The [two-cycle rotation](../../../../examples/blackbird-primary-groups.nte) ends at 100 with 47 overflow and 0.994 carry. This rule covers neither Malice nor bird rearming.

## Executable B2 Stain

A living B2 Blackbird applies [enhanced Stain](../../shared/cycles-and-break.md#stain) under `blackbird.b2_stain_v1`. At live CI 108, `1000 × 1.3 × E(108) = 1397.5`. The [two-switch rotation](../../../../examples/blackbird-stain-cycles.nte) spends two separate Cycle pools. Refresh at 10 s moves expiry from 20 to 30 s. Invalid prerequisites or deadline overflow fail before field or Cycle mutation.

## Executable B2 Nova

`blackbird.b2_nova_v1` binds the selected accumulator/filter/cap model in [the subsystem rules](malice-and-coordinated-damage.md#stain-and-nova-enhancement). A living breakthrough2 Blackbird captures baseATK for each target/generation. Shared direct, reaction and party Break settlement report actual applied HP to the owner. The owner excludes the triggering Support cast and its children, ordinary Nova ticks and its own fixed settlement. Discord, Daffodil's independently charged Phantom Step and Hotori's playback can share that switch command and still contribute. Overlapping Novas retain independent accumulation windows.

At natural expiry of the last Nova on the target, that generation settles its already-scaled/capped value as a separate fixed Mental packet, attributed to Blackbird with the originating switch command. No second DEF/RES/crit/bonus calculation or packet resources apply. Zero accumulation emits no fixed HP packet. An eligible final generation from a qualified switch may create one child. Any generation that ends while the status continues discards its accumulator. Both generation deadlines are checked before field transfer or Cycle spending. Target/source defeat suppresses the owner extra/reapplication while shared already-armed Nova follows its own lifecycle.

In the [two-cycle example](../../../../examples/blackbird-nova-cycles.nte), each generation can produce one child. Accumulated losses of 10,000 and 5,000 HP yield 2,000 and 1,000 damage. At 1,000 base ATK, 10 million HP loss caps at 1 million damage even with 9,000 live ATK and 90% Mental RES. Overkill is clipped. Party Break and unrelated Scorch count. Aurelia's three 500 HP Harmonics after expiry enter the child only, settling `3 × 500 × 0.20 = 300` at 10.2 s. Native accumulation and filtering remain inferred.

## Recovered Stain and Nova extension parameters

Both effects require `Buff_BlackBird042_Passive1`. The first grants 10% more damage. The second uses **`CumulativeDamageRatio=0.20`**, **`BaseAtkCapRatio=1000`**, `GE_Reaction_4_new_1042_Damage` and reapplication class `Buff_Reaction_4_new`, with `ReactionAbilityID=GA_BlackBird_Passive_1`.

The frozen Reference guide description separately states Stain base bonus 30%/duration 20 seconds. For Nova it describes additional Mental damage equal to 20% of actual damage accumulated during Nova, excluding the triggering Support Skill and Nova's own damage, capped at **1,000 × Blackbird's base ATK**, unaffected by other damage buffs/debuffs, followed by one Nova reapplication that cannot recursively reapply again. These are described policies, not recovered admission/filter/dispatch code. The configured Stain 0.10 input does not itself prove an absolute 30% result or the 20-second clock. The later [shared Stain cue](../../shared/cycle-source-findings.md#stain-time-change-cue-consumer-recovered-october-18) now locates a start-time request with input 8 behind a native eligibility gate and time-change removal/reapplication; its native predicate, clock and re-entry remain unresolved. Preserve the cap's stated multiplication unit; it is not a 1,000% label.

The named extra GE uses native `FixedDamageExecution` with a source-snapshot additive `SkillCoefficient` custom magnitude `Cau_Reaction4_1042` and a separate `ExecutionDamageType` modifier. Its asset tags include `Ability.Player.ReactionDamage`; class/field names do not independently prove defense, crit, bonus or callback eligibility. Native cumulative-damage filtering/capture, cap settlement, reaction owner, end timing and the one-reapplication guard remain separate from these bindings. The [unknown owner](#open-questions) retains those decisions.

`Cau_Reaction4_1042`, `/2/ScriptBytecode`, resolves the ASC of **`HitActor`** at 108, checks it at 138/167, calls native **`GetPendingSettleDamageValue`** at 181, and returns that value via 231/258. It does not multiply by the row ratio or cap inside this graph. The initialized curve-handle locals at 0/54 do not supply a second scaling operation. Continue at the native writer/capture of this pending amount; applying the 20% ratio again to the returned amount is not established by the calculator name.

**Independent description-level counterexample:** explicit accumulated damage 10,000,000, ratio 0.20 and base ATK 1,000 produce `min(2,000,000, 1,000 × 1,000) = 1,000,000`. Reinterpreting the cap as 1,000% would produce only 10,000. This checks the stated model's units; it does not certify native damage settlement or grant the extra packet ordinary buffs.

## Modeled input and recipient policies

- **Action timing profiles (`blackbird.skill_animation_profile_v1`, `blackbird.burst_animation_profile_v1`):** Action timing uses asset notify coordinates. For Skill (`Blackbird_Skill`), 4 direct hits land at 0.068 s, 0.416 s, 0.717 s, and 0.902 s (`Event.Montage.Player.Skill.1`); cancel windows activate at 0.289 s (`BreakSkill_Jump`), 1.333 s (`BreakSkill_AnySkill`), and 1.526 s (`BreakSkill_Move`). For Burst (`Blackbird_Evolve_UltraSkill`), initial hit lands at 3.167 s (`UltraSkill.3`) followed by 9 direct hits at 3.218 s, 3.458 s, 3.707 s, 4.149 s, 4.251 s, 4.350 s, 4.450 s, 4.550 s, and 4.650 s (`UltraSkill.1`); cancel windows activate at 5.044 s (`BreakSkill_Jump`, `BreakSkill_Skill`, `BreakSkill_Move`) and 5.118 s (`BreakSkill_AnySkill`).
- **Multi-target delivery (`blackbird.aoe_all_in_range_dummy_v1`):** Under the all-in-range dummy contract, declared scenario dummies receive the full packet train for Skill (4x `GE_Player_BlackBird_Skill_Damage`) and Burst (9x `GE_Player_BlackBird_UltraSkill_Damage`) across all living dummies in ascending target_index order at the primary impact time.

## Action packets and owner effects

- GA_BlackBird_Melee public primary packet is GE_Player_BlackBird_Melee1_Damage. Native coefficients at Normal levels 1/8/9 are 0.237/0.406/0.439; category A/PSYCHE metadata stays source-bound.
- GA_BlackBird_Skill public primary packet is GE_Player_BlackBird_Skill_Damage, delivering a 4-hit packet train (1 primary + 3 children). Native coefficients at Skill levels 1/8/9 are 1.000/1.714/1.851 per hit; category E/PSYCHE metadata stays source-bound. Selected A2 (Wayward Chronicle) doubles each native main coefficient through CoefModify; it does not add1.0 ATK or modify SkillAssist/Malice extras.
- GA_BlackBird_UltraSkill public primary packet is GE_Player_BlackBird_UltraSkill_Damage, delivering a 9-hit packet train (1 primary + 8 children). Native coefficients at Burst levels 1/8/9 are 0.467/0.800/0.864 per hit; category Q/PSYCHE metadata stays source-bound. on_cast activates Requies Animarum team ATK buff (+20% ATK for 15 s base, 25 s at A4). At resonance count 3, doubles each native transformation main coefficient through CoefModify, independently of the individual A3 Malice curve.
- A4 grants +12% team damage bonus and extends Requies Animarum to 25 s; A5 reduces target Psyche/Lakshana/Chaos RES by 8% on hit; A6 grants +25% Psyche damage on UltraSkill. R6 grants the separate +30 percentage points of team Crit DMG.
- Canonical arbitrary awakening selections: Effect1/2 relative main-coefficient upgrades, Effect4 team duration/damage, Effect5 target resistance reduction and Effect6 self Psyche bonus use selected identities. Burst coefficient resonance_3 and team Crit DMG resonance_6 remain count-based. Existing unsupported owner mechanics remain pending; selection does not complete the kit.

Executable coefficient checks: native Skill8 with A2 gives 3.428 per packet (6856 noncritical total at 1000 ATK/DEF factor .5); with R3's Skill9 investment it gives 3.702 (7404 total). Transformation Burst9 with R3 gives 1.728, or 9331.2 across 9 packets at 1200 ATK/DEF factor .5. Evolved Skill and finisher modifiers apply to the main packets and exclude their separate extras. See [form entry and exit](actions.md#primary-form-and-burst) and [transformed actions](actions.md#transformed-secondary-actions-and-control-events) for the corresponding permissions and timing.

## Ordinary-hit Ultimate Energy

The modeled Normal chain gives 19.564 raw Charge and Skill gives 7.56. Apply the [shared hit rules](../../shared/energy-and-gauges.md#energy-recipients-and-packet-eligibility) on positive HP loss, including off-field hits.

Receipt: [`blackbird-aurelia-haniel-ordinary-hits.json`](../../../../reviews/q10-energy-ledger/blackbird-aurelia-haniel-ordinary-hits.json).

### A0 zero-start Normal → Skill → Burst → Normal continuation

The focused scenario starts at zero energy, delivers six complete A0 Normal chains and one A0 Skill, then admits Blackbird's 100-energy Burst from the resulting owner pool. After the Burst's 2 s recovery, a seventh five-input Normal chain begins at 27.2 s and finishes at 30.4 s, while the A0 Requies Animarum +20% team ATK effect remains active through 40.2 s. It reuses the existing `blackbird.ordinary_hit_energy_v1` adapter and its positive applied-HP-loss, recipient, carry, capacity, and overflow rules; Normal and Skill hits grant ChargeAdd, while Burst spends energy and grants none. The timeline follows the shared `actions.caller_timing_v1` research profile: 800 ms per Normal input, Skill at 24 s, Burst at 25.2 s after the 1.2 s Skill recovery, and continuation inputs at 27.2–30.4 s. The shared timing gate admits the Burst at the exact Skill recovery deadline. At level 8 and 1000 ATK against DEF factor 0.5/RES 0, the independent damage oracle is 6 × 4735 Normal + 3428 Skill + 4320 Burst + 5682 buffed Normal = 41840 across 132 hits, or 10460/9 damage per second over the 36 s horizon. Frozen ChargeAdd gives 7 × 19564m + 7560m = 144508m: the owner gets 144 whole energy, carries 127/250, overflows 24 at capacity 100, spends 100, and ends at 20; a living ally gets 86 and carries 881/1250. See [`blackbird-continuing-rotation.json`](../../../../reviews/q10-game-action-binding/blackbird-continuing-rotation.json) for the exact scenario and independent packet list.

This slice checks a zero-energy A0 rotation using the existing adapter policy; it does not establish native caller eligibility or cadence. Awakening-specific damage and resources, Evolve/Malice behavior, alternate forms, other Charge Efficiency values, and other energy sources remain outside this scenario.

## Open questions

- The simulator admits [Tidings](actions.md#transformed-secondary-actions-and-control-events) during an unfinished Evolved Skill or Bestowed Grace. Native input buffering, alternate entries and the earliest unbound direct swaps remain unresolved.
- Nova reads `GetPendingSettleDamageValue`. Native writer eligibility, exclusions, cap rounding and refresh/settlement ordering remain unresolved. Stain composition and duration use the stated model. [Reaction source parameters](#recovered-stain-and-nova-extension-parameters)
- ChargeAdd rows supply raw values. Eligibility and delivery-time distribution are modeled. Native bird target selection and Malice dispatch remain bounded. [Bird and Malice limits](malice-and-coordinated-damage.md#unknown-execution-policies)

## Related mechanics

- [malice-and-coordinated-damage](malice-and-coordinated-damage.md#unknown-execution-policies) contains the findings and questions for that distinct subsystem.

Source `dash[parry=true]` pays the existing Dodge cost and dispatches the explicit
parry after that actual input, including after an implicit switch. The flag is
separate from Critical Dodge. Continuing ordinary-source checks retain the
Malice path; transformed source reaches one Goner through its 30 s permission.
Consumed or expired permission is an ordinary typed resource-admission failure,
with the same readiness predicate and failed native replay, rather than an
internal execution error. Defensive cast validation still guards the invariant.
