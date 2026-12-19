# Hathor

`character:1025` · Lakshana · Gaze, Power and Cyclone

[Damage](#damage-packets) · [Timing](#action-timing) · [Effects](#combat-effects) · [Limits](#open-questions)

[Action sequences](actions.md) · [Cyclone, field changes and alternate actions](transitions.md) · [Checks and continuing rotations](checks.md) · [Client evidence](evidence.md)

Hathor builds Power through Skill, Gaze and qualifying kills. Burst spends Ultimate Energy at commitment and reads Power later, when Emergency begins. Cyclone spends Power while Emergency is active.

## Implementation boundary

| Rule | Where to look |
| --- | --- |
| Normal continuation, Tap and held Skill, A1 and marks | [Action sequences](actions.md) |
| Burst, Emergency, A3, A5, A6 and R6 | [Burst and Emergency](actions.md#burst-and-emergency) |
| Spending Power, DEF, A4 and ATK cleanup | [Cyclone](transitions.md#cyclone-costs-and-stages) |
| Battle reset, Dodge, Riposte and Support | [Lifecycle and secondary actions](transitions.md#combat-exit-and-reentry) |
| Plunge, held Branch and fallback | [AirAttack](transitions.md#airattack) and [landing](transitions.md#held-branch-and-landing) |
| Remora | [B2](#executable-b2-remora-dependency) |

Scripts support held inputs, paid parry, authored plunge and dummy events. The simulator caps Power at six. The direct Branch/AirAttack packet API uses caller timing. The modeled action routes use `hathor.branch_v1` and `hathor.airattack_v1`. Native timing and settlement still need measurement.

## Damage packets

Packet inputs come from `DT_SkillDamageData`, `DT_HathorEffectFigure`, `GA_Hathor_*`, montage notifies, actor timers and effect graphs. The public descriptions corroborate held finisher and Cyclone hit counts. [Client kit](https://neverness.app/characters/hathor) · [Independent kit table](https://www.icy-veins.com/neverness-to-everness/hathor-profile-skills)

All selected packets deal **Lakshana**, scale from Hathor's **live ATK**, use normal crit/DEF/RES and their source category. The [typed packet rows](../../../../crates/data/src/native_damage/hathor.rs) hold per-packet Energy, Cycle, Break and coefficients indexed by effective talent minus one. Normal owns ordinary/Branch/plunge/riposte, Skill owns unheld/held/Cyclone (grant level 1 is an ability-grant parameter, not forced talent 1), Burst owns Q, purchased QTE unchanged by R3.

| Suffix after `GE_Player_Hathor_` | Count in complete action/category |
| --- | --- |
| Melee1_Damage | 1 /A |
| Melee2_Damage | 1 /A |
| Melee2_1_Damage | 4 /A |
| Melee3_Damage | 2 /A |
| Melee4_Damage | 1 /A |
| Melee4_1_Damage | 1 /A |
| Melee4_2_Damage | 1 /A |
| Melee5_Damage | 1 /A |
| Melee5_1_Damage | 1 /A |
| Branch_Damage | 1 final BranchEnd impact /A |
| AirAttack_Damage | 1 landing /X |
| PerfectEvadeAttack_Damage | 1 first riposte /Z |
| PerfectEvadeAttack1_Damage | 1 second riposte /Z |
| QTE1_Damage | 1 /H |
| QTE2_Damage | 1 /H |
| Skill1_Damage | 2 unheld /E |
| Skill11_Damage | 1 unheld final /E |
| Skill1Power_Damage | 1 per actual held actor tick /E |
| Skill2_Damage | 4 held-End /E |
| Skill3_Damage | 1 held-End /E |
| Skill4_Damage | 5 held-End /E |
| Skill5_Damage | 7 Cyclone1 /E |
| Skill6_Damage | 1 Cyclone2 /E |
| Skill7_Damage | 1 Cyclone2 /E |
| Skill8_Damage | 1 Cyclone2 /E |
| Skill9_Damage | 1 Cyclone3 /E |
| Skill10_Damage | 1 Cyclone3 /E |
| UltraSkill1_Damage | 2 collision-window ticks /Q |
| UltraSkill2_Damage | 1 landing /Q |

Break is per surviving connected recipient with an explicit gauge. Energy and Cycle accrue once per connected causal packet in the clocked model. The native Riposte's second hit uses 1.300 ATK at talent level 1 rather than the 1.500 in the saved public reference. The model uses the native row and deduplicates the direct and actor routes. `Melee.4_3` and Branch1/2/4 are control effects without extra damage packets.

**Held model:** actor manually requests one Power damage every**.25 s** after its spawn, with first tick+.25, no immediate damage. Native separate actor-table.5 s sentinel route has an empty damage payload and does not add a second timer. Entry held threshold .22, Power Skill.6 actor spawn at+.46666664 =>birth **input+.68666664**. For maximal **5 s total input hold**, actor ticks at **input+.93666664+.25*k**, k0..16 (17 ticks), then release cancels future actor ticks and enters its 10-packet End. Full selected hold therefore27 packets **23.730 ATK /33.838 energy /56.438 Cycle /6.726 Break**. The source 4.5 s displayed charge is rounded actor-working time after entry; do not expand it into another 20 ticks without accounting for startup. Early release uses only ticks already issued, then its appropriate End route; interrupted action cancels unissued End requests rather than dumping the full coefficient.

**Burst collision inference:** `NotifyState_CollisionDamageCheck` opens at **2.0832872**, duration .8833289, `bMultiDamage=true`, period**.4**. Select first periodic damage after+.4, then+.8, at **2.4832872 /2.8832872**, plus source landing 3.8163476; this gives the independently published/native 2+1 hit count. An extra immediate collision tick would give 3+1 and contradict the multiplier. The event-data target set is all declared eligible in-range dummies. Emergency state applies earlier1.4999913, so neither collision nor landing can borrow a future stack count or skip its existing state bonus.

**Other branches:** successful To The Skies produces one 4.113 BranchEnd hit; an unlaunchable target follows source AirAttack1/Final Dispatch and produces the 2.142 plunge instead, not both. Plunge coefficient multiplies by 1+h for declared fall bonus h in[0,1], paying real descent/landing. Riposte actor/direct paths deduplicate the one second packet, and its five-second Power-reward carrier is independent of its two damage hits. Native orphan `GuangXiangFive_Damage` has fixed 1.5 ATK/categoryP/zero resources, but no selected current passive/ability producer: the described Remora enhancement is duration/crit, so do not append an invented1.5 ATK explosion to each expiry merely from that row's name. Keep the unbound row as historical candidate data; it is not an applicable automatic current-kit proc. Power, Gaze and Emergency ATK snapshot/cleanup rules in subsequent blocks are required for all these packets.

## Action timing

The installed `GA_Hathor_Melee` and `Hathor_Melee_001..005` bind the next grounded input at 299995, 800440, 699989, 1049915 and 1666424 µs. The fifth section names `AppearMelee`, which uses the retained October montage's 216389 µs contact and its own 300196 µs gate to Normal2. These coordinates use the model's 60 fps offset from notify start and the same hitlag projection as the contacts. Held and airborne branches retain their own predicates and output rules.

The same window governs the live `.hathor.normal` query and a delayed press. The model treats the exported `EndLink.LinkValue` as an exclusive end at 1099139, 1415988, 1249114, 1761019 and 2248928 µs respectively, or 1099186 µs in `AppearMelee`. Both ends advance on the owner's hitlag-adjusted clock. Ordinary recovery retains its queued continuation, and a later idle press restarts the chain.

**Hit pause.** Native montage coordinates advance at rate one. The model
integrates the linearly interpolated rate over `AttackDilationTime`, using
constant endpoints; lost progress is duration minus that integral. Delayed
onset is separate, and only a connected causal packet can add a pause. More
recipients do not multiply it. The [profile's stored curves](../../../../crates/content/src/characters/hathor/clock/profile.rs)
give the consumed values. For example, the source `Melee4_2` knot at
0.016666 s has rate `1.389485e-8`. The source knots at 0 and 0.066666 s
have rate zero; the 0.1 s knot has rate 0.5. Over the 0.05 s pause this
gives a pre-rounding loss of `0.04999999957543668 s`. The simulator uses
a 50,000 µs pause at rate zero. The final Burst rate curve supplies no positive duration by
itself. Power ticks, initial and collision Burst hits, Riposte and Plunge
have no reached positive-duration owner pause in this model.

For exact contacts and input gates see [ordinary actions](../../../../crates/content/src/characters/hathor/clock/profile.rs),
[controls](../../../../crates/content/src/characters/hathor/clock/controls.rs),
[held Skill](../../../../crates/content/src/characters/hathor/held.rs),
[Cyclone](../../../../crates/content/src/characters/hathor/cyclone.rs),
[Burst](../../../../crates/content/src/characters/hathor/burst.rs),
[Support and Riposte](../../../../crates/content/src/characters/hathor/secondary.rs),
and [Plunge](../../../../crates/content/src/characters/hathor/air.rs) and
[BranchEnd](../../../../crates/content/src/characters/hathor/branch.rs).
`AirAttack.2` at 0.08290854 s requests no second landing hit. BranchEnd's
source offset of `9.313226e-10` s rounds to zero. Riposte admits Skill or
Jump at its start, before either damage request.

Full connected Normal recovery is about **8.224615 s**. Author next inputs
at legal recovery or queued-combo windows, including pauses already caused.
An early Jump or Move cancels unissued requests and their resource grants.
An eligible provisional Skill switch lets the cast finish. Ordinary field
exit retires unissued montage work; independent impacts and committed costs
retain their usual rules. Normal resets on another admitted action, field
exit or explicit unqueued idle; a queued ordinary chain follows five stages.

**Held Skill:** direct hold selects Power at input+.22, source Power montage spawns its actor at+.46666664. First timer is birth+.25; grow range at actor age1.5 and 3 inclusively, leaving coefficient unchanged. Max total input hold 5 transitions PowerEnd immediately and stops actor before later timer work. Release at hold<=1 selects ShortEnd; >1 selects PowerEnd; this is the selected inclusive threshold interpretation of the native release-map1/999. Early release before hold threshold takes ordinary tap. Power actor ends on release/interrupt/field exit/death, not after a final ghost timer callback from its source false branch. Full 5 s hold has17 ticks (range stages 5/6/6), lastinput+4.93666664, PowerEnd recoversinput+7.2148167. A release with no emitted tick still uses its appropriate end train; do not grant a full hidden20-tick loop. Held CD 16 starts **input+.23665186** (.22 + Power notify.01665186); tap starts .3000733; ShortEnd path uses its notify.016368438 from that section if the original marker has not fired. One CD starts once, never restarts for each section. Pre-marker interruption3 s from interruption; later interruption retains started 16 deadline.

**Cyclone combo transitions:** queued Skill during source jump windows moves from stage 1 to 2 and 2to3 only if live Power/state predicates pass. Native notify starts/durations are(.50001776,.66657865) and(.6666748,.81668955), with nFrame37/46. The selected 60 fps model measures the frame offset from notify start, giving **1.1166844266667 /1.4333414666667** montage seconds. Both coordinates are inside their windows and follow each stage's damage train and Skill.1 marker. An absolute37/30 reading lies outside the first window. With connected pause the real stage times are **1.3430154966667 /1.4500074666667** seconds. Source waits can see an upcoming gate, while commitment checks the gate, live Emergency and Power again at admission. Stage 3 recovery is **1.62751502** seconds, for **4.4205379833334** seconds over the whole queued combo. A stage completes at ordinary recovery if no follow-up is queued. A press with insufficient Power is rejected. The ordinary Skill cooldown continues under the granted Cyclone and is restored later. `GA_Hathor_Skill2` sets `CooldownDuration.Value` to 0.3 s on its own tag. None of its three montages binds the ordinary Skill cooldown notify. The simulator applies no additional timer to these section transitions. Native startup and early interruption behavior for this tag remain open.

**Emergency mode timing.** The simulator uses [hybrid Emergency](actions.md#burst-and-emergency), active from the state event at 1.499991 s and counting down for 5 World seconds after initial recovery. The [8-second nonhybrid branch](evidence.md#emergency-delivery-duration-mode-split) remains a source alternative. Switching or death ends the state immediately. [Cyclone cleanup](transitions.md#cyclone-costs-and-stages) can retain the ATK carrier alone.

**Held Normal/air alternatives:** enter Branch through each source stage's open hold window: Normal1(1.3,1.6), stage 2/3(.5,.8), stage 4(.9,1.2), stage 5(.6,.9), entry(.5,.8). If another queued input would have ended a stage earlier, author the hold instead; do not automatically jump before its gate. Already delivered Normal hits stay delivered. Branch control events.35005626/1.2830819/1.4666667 deal0 HP damage. For a launchable target choose actual authored landing/release into BranchEnd (native OnLanded check.97, loop origin1.5), emit its one impact then recovery. No fixed movement/height is invented; scenario declares `can_be_launched`, landing and h. At branch progress .52, a target still not in Floating state takes AirAttack1 fallback; it emits only ordinary plunge at landing. Skill/Burst lock starts Branch admission, clears on every exit/cancel/end, never persists after a failed branch. Airborne entry lasts.45 s and repeats the .5 s section ending at source .95; native stamina−10 starts at .6166667, then every.5 s; exit to landing at authored landing or native Strength<=10 stop. Activation while falling requiresStrength>0. Account profile and authored descent determine costs/time; zero/<=10 are guards, not a universal ten-point admission fee. Critical Dodge costs common15/.9 s, with front/back any.996277/1.0095644, Skill.26750147/.33120757, jump .082544/0, backMove.7951953. Successful explicit response arms one riposte, not free repeated inputs.

## Relative combat timer binding

The [clock model](../../shared/clocks-and-action-timing.md#clock-model) assumes cinematic release at `Common.EndAbilitySkill` (4.518597 montage seconds).

## Modeled input and recipient policies

- In `Hathor_Skill1_Short`, `Skill.5` awards Power before the cooldown notify and before the two `Skill.1` hits and `Skill.7` finisher. In `Hathor_UltraSkill`, `UltraSkill.3` grants Emergency before collision hits; `UltraSkill.2` is the separate landing hit.
- [Recipient limits](#recipients) apply to each request at its own contact time.

## Resources and admission

Energy starts 0..100/cap 100, Burst spends **100** at commitment/CD 15, Cycle separate 0..100. Use [shared per-positive-packet resources/carries](../../shared/energy-and-gauges.md), living off-field.6 distribution and qualified outgoing 100-Cycle Support switches. Ordinary/held Skill, Normal/Branch/plunge/riposte/Cyclone have0 Ultimate cost; their Power, state, stamina and cooldown admissions remain real. Base Skill is replaced by Cyclone during Emergency; with no Power its input fails rather than using ordinary tap to refill itself. No generic auto wait or refund on a failed/committed input. Fractional carry persists across caps/spends/switches/periods.

**Power pool:** integer0..6, baseline0, Infinite lifetime, survives field exit; no ten-second decay from inactive duration scalar. Admit positive generation **only while not Emergency Delivery**. Clamp to 6, actual positive delta drives listeners; overflow is recorded and grants no extra energy/A5 count. At accepted delta d grant **5*d direct self Ultimate Energy**, ignoring Charge Efficiency and without teammate sharing, independently of ordinary packet awards. This follows native positive-stack-change callback/curve5 and [independent resource explanation](https://neverness.app). Treat its one-second CheckStack as this callback's delta context, consumed/cleared after one settlement, not an accumulator that pays old gains again. Two closely spaced gains 2 then 1 grant 10 then 5, not 10 then 15; cap 5 +request3 accepts 1 and grants 5, not 15. A preload is not a positive-change event. Source death clears Power; a new combat resets it, while reporting boundaries do neither. Death/current combat loss does not manufacture A5 gains.

| Actual producer | Complete admission/award |
| --- | --- |
| Tap Skill.5 | +2 once at source .28333333, not per hit; ShortEnd.5 at section0 if that release path selected. Held PowerEnd does not also grant tap2. |
| A1 first held Skill.6 | At actor-spawn event input+.68666664 in battle, selected A1 and unused battle marker: request+6, clip at 6, set once marker even at cap; field exit/death does not reset battle marker, combat exit does. A hold cancelled before this event grants none. |
| Excellent Rating Lock consumption | One own normal Gaze generation removed on marked enemy skill-begin targeting the same owning player's living team =>+1 once. Does not require HP loss. |
| Five-Star Tracking consumption | One own GazeEx generation removed on eligible marked enemy skill-begin **or** qualifying hit on that player's team =>+3 once, deduplicate both routes by generation removal before grant. |
| A2 natural Gaze/GazeEx expiry | Selected A2 only: +1 /+3 once on actual normal timer expiry. Consumption, dispel, replacement, source death or combat exit are not natural completion and do not also pay. |
| Riposte | First positive riposte hit while its five-second nonrefreshing reward gate is absent =>+1; its second packet cannot pay again. Gate starts on actual reward request, remains through field exit; ordinary dodge without hit gives 0. |
| B4 kill | One target death caused by Hathor-owned applied damage =>+1 once; off-field owner damage eligible, team kill by another source is not. Emergency rejects generation. |

Any marked enemy event during Emergency still consumes that generation, with 0 Power accepted and no deferred grant. No rank/kill success is synthesized by stationary dummies; explicit enemy attacks/target deaths are scenario/events. Source application requirements are side-effecting: evaluate each once on real delivery, never once for readiness prediction and again for mutation. A2 duplicate CDO/component callback lists deduplicate the same generation.

**Cyclone spends:** stage 1 requires Emergency+Power>=1, snapshot relevant cast context then **spend 1** at commitment. Queued stage 2 requires live Emergency+remaining>=2, spends 2 on transition. Stage 3 requires live Emergency+remaining>=3, spends 3. Thus6 ->5 ->3 ->0 enables all three, not three one-Power casts; with 2, stage 1 leaves 1 and stage 2 fails, though a later separate stage 1 may spend the remaining 1 while state lasts. No committed Power refund after cancellation; unadmitted later stage spends nothing. Last spend removes further grant permission, but source `RemoveAbilityOnEnd` allows the already admitted last stage to finish. Stage effective talent is ordinary Skill's purchased+R3 level, not literal grant-level 1. State expiry/switch prevents new transitions; queued inputs must recheck current resources and live admission.

**Emergency ATK:** at state application capture current accepted Power n, compute **+.15*n baseATK%** once through the located magnitude helper, retain that snapshot through state lifetime/explicit ATK-only pending-Cyclone cleanup. Spending Power does not retroactively shrink the already applied modifier. At n6 this is+.90 baseATK, not flat+.15, not a multiplier 1.90 of finalATK; n0 contributes0. Native helper evaluates count at application and the special ATK cleanup when grant/Power ends supports this choice. A later Emergency cast replaces the snapshot, no stacking. Generation is blocked for the state, so another kill cannot raise it midcast. Crit/DEF/resonance channels use their own live state rules; no generic all-stats snapshot is implied.

Stamina profile must declare capacity/initial/use efficiency/recovery and uses shared 2 s recovery gate. Ordinary hold Skill/Cyclone have no additional reached stamina cost and are modeled0, whereas falling Normal repeats its explicit 10 loss and dodge15. Airborne admission/stop predicates are bound by the [AirAttack model](transitions.md#airattack). This complete conditional account rule avoids fabricating a universal capacity or replenishment speed. Waits and real action time are authored; each continuing cycle retains all pools, marks, timers and pending impacts.

## Combat effects

Readiness checks leave effects and Power unchanged. Each mark is keyed by Hathor, target and generation. Power and buffs belong to the actual source. A display cue adds no damage packet.

**Excellent Rating Lock / Gaze:** the [independent complete kit](https://www.icy-veins.com/neverness-to-everness/hathor-profile-skills) includes the proximity mechanic omitted by the frozen shorter public description. While Hathor belongs to the team and a living enemy stays in the [proximity request](#recipients) for **5 s**, apply one ordinary Gaze to that enemy for **5 s**, no refresh while present. Default all-in-range stationary scenario declares proximity true; an explicit proximity change resets that enemy's accumulation. After natural expiry/consumption/replacement, require a fresh5 s unmarked proximity interval before reapplication; this rearm convention is inferred to prevent continuous readiness polling from generating instant endless marks. Each eligible enemy has an independent timer, stable target-index order. Existing GazeEx suppresses new ordinary Gaze and resets the proximity accumulator, rather than installing both at once. Hathor may be off field; source death/party removal clears her proximity/mark state. Buff UI Gaze_Stack/Menu is not an independent Power source.

Ordinary Gaze's first qualifying **enemy SkillBegin targeting any living character in the same owning player's equipped party** removes the generation and requests 1 Power. The recovered check compares owning player state, not just Hathor object equality; an attack on another teammate qualifies even if Hathor is off field. SkillBegin is sufficient, actual damage/landing not required. No party-directed enemy attack => no award except selected A2 natural expiry. The source's Gaze5 s duration is never increased by polling or hitting the marked enemy. At t5 application expires 10: an attack at 9.9 consumes it, gives 1; at 10 after expiry cannot consume that generation. A2's expiry callback may already have paid once before the 10 s attack, never both.

**Five-Star Tracking / GazeEx:** each actual held-actor tick requests one enhanced mark on each eligible hit-range enemy, whether its damage subsequently rounds to 0 or not. First accepted request creates a **5 s**, source-cap 1, **NeverRefresh** generation, removes ordinary Gaze/its UI stack, and resets ordinary proximity accumulation. Further requests while it exists retain original expiry; after consumption/expiry a later actual tick may create a fresh generation. First qualifying enemy SkillBegin on the source player's party **or** enemy positive hit whose last damage instigator belongs to that player consumes it and requests 3 Power. Remove generation before entering either callback, so attack-start plus contact cannot pay 6. The source LastDamageInstigator/attack-target routes are not a reward for Hathor simply hitting the marked enemy. Mark consumption remains real even at Power cap/Emergency rejection; no stored future refund. UI cleanup may run+.2 after missing both marks, but cannot extend gameplay duration or award Power.

Held actor growth changes only recipient range at ages **1.5 /3**, inclusive; the stationary model uses the same [recipient rule](#recipients) for all three stages. Actor lifetime is scoped to its real held action; stop at release/ability end/source death/field exit, invalidating pending callbacks before dispatch. Empty.5 s actor-table configuration does not duplicate the manual.25 s timer. If a timer and release coincide, selected end/expiry processing wins and cancels that timer; no destroy-then-one-last-hit from the native false-branch continuation. Example full hold 40: birth 40.68666664, first mark40.93666664, expiry 45.93666664 despite16 further requests. Enemy SkillBegin45.5 consumes it for 3 requested Power; a hit 45.6 cannot pay again, since actor stopped45 and cannot reapply it. A2 natural completion pays 0 for the consumed generation.

**Emergency Delivery:** one self state, source-mode duration chosen in timing block, field exit/death removes it immediately. It pauses ordinary **Power gain admission**, not cooldown/world/mark timers. At state entry snapshot Power n and install+.15*n **baseATK%**; cap 1/reapplication replacement. Movement+.30 is outside stationary DPS movement, but cannot change action/recovery speed without a separate source. Base Skill slot becomes Cyclone and requires Power. At state end remove A4 stack pool/A6CD/R6DEFignore and new-Cyclone permission immediately. Keep only already applied ATK until an in-progress Cyclone finishes or 2 s safety deadline (earliest), per located conditional retention; otherwise ATK ends with state. No blanket two-second extra Emergency state is granted.

**Cyclone DEF:** native figure `Buff_Hathor_Skill2_DefUp=1.0` gives **+100% of own baseDEF** during an admitted Cyclone stage/chain, summed with otherDEF%; remove on action/chain end, interruption, field exit or death. It matters to explicitly modeled incoming damage; it is not outgoing DEF scaling, immunity or a second attack bonus. No own heal/shield or hidden autonomous summon damage is configured. The summoned motorcycle is the admitted finite Skill packet train, not an off-field turret. Break/RNG/gear listeners still see its actual E category.

## Passives and awakenings

Select individual A1..6 by identity, R3/R6 by count. Preserve all resource/effect conditions even if a chosen fixture does not select them.

| Selection | Complete rule |
| --- | --- |
| B2 Delay Warning | Qualifying Cosmos+Lakshana Remora with living party Hathor/B2 uses **12 s** instead of baseline5, target cap 1/refresh. Every eligible living allied damage actor gets **+.10 CR** against that enhanced Remora target, evaluated live per packet, not just Hathor or a team-wide unconditionalCR buff. Fixed crit/no-crit reactions retain their own overrides. Target status/bonus lasts its selected generation even if Hathor switches; no new dead-source enhancement. |
| B4 Efficiency Boost | Hathor-owned actual kill grants 1 Power once when not Emergency, including owned off-field damage. No team-global kill credit or per-overkill packet grant. |
| Intrinsic Gaze proximity | Team membership enables the 5 s proximity/5 s ordinary Gaze rule in effects; it is not a city passive or disabled because the saved abbreviated kit omitted it. |
| A1 | First actual held Skill.6 in battle requests 6 Power and sets battle marker; no new grant each held cast, no reset on field switch/reporting period. |
| A2 | Only normal expiry of Gaze/GazeEx grants 1/3; no consumption/dispel/death duplicate. |
| A3 | Own general damage bonus +.15 against the **non-Boss** recipient of the current hit, in the additive damage zone. The target's declared Boss flag controls eligibility. |
| A4 | During Emergency each **successful Cyclone stage** snapshots previous counter k for that stage's eligible E packets: CR+.25*k, clamped with totalCR. After stage 1/2 positive packet train, source Skill.1 marker increments once for the next stage/input; stage 3 increments once at successful completion if state still live. Native carrier cap 10, no invented cap 4. An interrupted stage which never reached success marker does not increment; no positive damage =>not successful. Counter persists across chained stages/separate Cyclone inputs only within current Emergency, then clears. |
| A5 | On actual accepted positive Power delta d while marker exists, lifetime earned count+=d, cap 15; general damage+.01*count. Spending Power does not reduce earned count. Overflow/rejected/Emergency requests grant 0; not currentPower*.01. Preserve through field exit/death/revival during combat, clear at combat exit. No initial synchronization from a preloaded pool. |
| A6 | SelfCD+.30 while Emergency live, removed at state end even if ATK-only retention remains. |
| R3 | Normal/Skill/Burst effective level+1, including Branch/plunge/riposte and all held/Cyclone rows, not QTE; native 13 cap. |
| R6 | Self targetDEFignore+.10 while Emergency live, ordinary additive ignore zone, removed at state end; not 10% DEF shred on every target or a Mental bonus. |

A4 consistency: with fresh counter0 and full six-Power combo, stage 1 has no addedCR; stage 2+.25; stage 3+.50. Its own successful stage cannot retroactively buff earlier hits. If state expires between hits, live-state gating removes A4/A6/R6 from later hits despite retained ATK; no universal frozen offensive stats. A5 gains 2+2+actual 2 from an overcapped3 request =>earned6, bonus .06; spend 1+2+3 leavesPower0 but bonus .06. Subsequent accepted+6 raises lifetime earned12, not 6. This follows the native positive stack-delta cue and separates source energy count from ordinary per-hit ChargeAdd.

Enhanced Remora integration: use 12 s status for Charge eligibility/other consumers, so Chaos's separately specified timed Remora explosion sees12 s but keeps its own source formula. The+.10 CR applies only on that Remora target and only to crit-eligible packets; raw resource awards do not change. Shared Stain's own actor-CI factor and equipped Street Boxer triggers remain separate, no double innate crit from the enhancement. Native `GuangXiangFive_Damage` is not an automatically admitted new Remora explosion; no producer is described/bound in the selected current kit. Life skills affect city deliveries/Fons only, not Express Delivery Power or combat time.

### Executable B2 Remora dependency

`hathor.b2_remora_v1` now binds Delay Warning through the shared qualified-switch
Remora service. A living party Hathor with breakthrough2 selects 12 s and target
CR+.10 at each real application. One refreshed status stores those consumed
values; it keeps its generation after source exit/death, while a new application
after source defeat replaces it with the ordinary 5 s/zero-bonus policy. The
damage actor's living state and specific recipient are checked at delivery.
Native fixed-crit overrides retain precedence. No orphan damage row is retained
or dispatched and no additional energy callback is introduced.

Enhanced Remora covers all five Blossom emissions at 2/4/6/8/10 s, giving 50 Charge versus 20 during the ordinary 5 s window. Each emission grants once. Remora adds target-specific CRIT Rate separately from Street Boxer's replacement rule.

## Alternate forms

Ordinary input states: grounded five-stage chain, held Branch/launch sequence, airborne descent/landing, explicit Critical Dodge/riposte and qualified Support. Branch grants its source Skill/Ult lock before entering; remove on every end/cancel/field exit/death. Launchable scenario target follows Branch/BranchLoop until authored landing, then one BranchEnd impact. Nonlaunchable target still notFloating at source check.52 follows AirAttack1 fallback and its declared landing/cost, never the Branch4.113 plus ordinary plunge. Default stationary boss-like dummy can declare nonlaunchable; a launchable training scenario is equally legal. No spatial AI is required to choose that input flag.

Skill states: `Tap -> Idle` or `.22 hold -> Power(entry/loop) -> ShortEnd/PowerEnd -> Idle`. Base tap+2 and A1 first-hold+6 are independent source events, never both automatically at initial commitment. Full hold chosen>1 uses no tap2. Actor manual timer ceases at end transition, existing target marks continue for their own 5 s unless consumed/death/combat cleanup. The held actor ends at release. An eligible provisional switch during the release section retains its pending damage requests. Installed mark generations keep their own lifetimes and explicit death or combat-end cleanup. A mark may still be consumed by an authored team-targeted attack while Hathor is benched, granting Power/energy to her actual source outside Emergency. Natural mark expiry A2 is likewise off-field.

Burst state: ordinary Burst action runs on its full clock; Emergency begins at 1.4999913 and independently grants the one slot replacement/ATK snapshot. During it Skill means granted Cyclone; base Skill CD continues, no cooldown reset or additional charge. Cyclone stages are finite admitted actions with costs 1/2/3, each requires actual queued input at the source transition window; a script may stop after an affordable earlier stage and later start a new stage 1. Last spend removes permission but current admitted stage finishes under RemoveAbilityOnEnd. State expiry prevents a not-yet-admitted next stage. Field exit clears the field-only locks, defense and new-stage permission. An eligible provisional switch lets the admitted Cyclone cast finish, subject to the ordinary defeat and combat-end rules. ATK-only cleanup never authorizes a new Cyclone.

There is no off-field motorcycle attack, persistent post-Burst normal form, heal-on-Power gain or repeatable free Burst at zero energy. The only Power-to-energy handler is positive accepted delta*5; ordinary resource/cooldown/gaze state continues across authored cycles. Previews may compute legal predicates without mutating side-effecting conditions, while actual events execute each once. Failed inputs expose the violated state/Power/CD/target/stamina gate.

## Recipients

Hathor uses the [primary-first box limit](../../shared/dummy-targets.md#recipient-caps). The clocked Normal, plunge, Skill, Cyclone, Riposte, QTE and Burst landing requests select recipients when scheduled. BranchEnd and its alternative AirAttack1 select at landing. A later death skips delivery without refilling that scheduled packet. Damage keeps its full coefficient on each recipient. Energy, Cycle and owner pause still count once per connected packet.

`GA_Hathor_UltraSkill` takes collision targets from `HTGATargetType_UseEventData` for UltraSkill.1. Only UltraSkill.2 uses a box. With eleven living dummies, Burst delivers 11 + 11 + 10 = 32 hits, including ten landing hits. Native target ordering remains uncertain.

`DamageActor_HathorSkill1Power` places damage and GazeEx in one container for all three range stages. They share the same ten slots. The independent `GA_Hathor_Gaze` request uses `DamageRange_Hathor_Gaze_AddSkill`, also a ten-target box. The first ten living nearby dummies in declaration order qualify for [ordinary accumulation](actions.md#gaze). A death or proximity change may open a slot. A newly eligible dummy starts a fresh interval and an existing mark keeps its expiry even after losing its slot.

Branch target must have declared launchability and falling scenario must provide landing/h and account stamina; critical/parry/enemy attack starts are explicit event inputs. No fictional attack is inferred just because Gaze would benefit from it. Empty visual/control containers are not HP packets. Source/target death skips future invalid packets and removes its marks as specified, never reallocates dead target's stored Gaze reward to an unmarked enemy.

Use [damage/stat zones](../../shared/damage-and-stat-zones.md), [resources](../../shared/energy-and-gauges.md), [cycles/Break](../../shared/cycles-and-break.md) and [equipment/build inputs](../../shared/equipment-builds.md). Lakshana+Cosmos creates Remora, Lakshana+Psyche Stain under qualified-switch admission; ordinary hits do not unconditionally create either status. Enhanced Remora12 and target-conditioned partyCR+.10 are owner dependencies; Charge keeps its own pistil/recipient rule, no automatic5 energy per hit from Power merely because a gauge is full. No-bar dummy does not Break; breakable targets use original cap and explicit recovery/Discord inputs, no invented percentage. Direct packet resources, Power grants and Chakra-like Cycle are distinct; HP-shield decisions only matter under incoming/branch scenarios.

Equal-time: expiry/recovery and native state cleanup first; already admitted hit/HP/resources/gauge then kill/proc callbacks. Mark-consuming event removes generation **before** Power mutation; accepted delta then pays 5 energy and selected A5 count once. Burst cost is paid on commit, state snapshot reads Power at its later native event. Conditional selection never mutates readiness. Release/death wins over a same-time unissued held tick; a final mark expiry's A2 normal-completion callback runs once and an enemy attack at that deadline cannot consume it again. These finite causal guards preserve required mechanics without native-body dispatch recovery.

## Configured alternate Skill grant

**Serialized source fact, not a complete held-Skill/Cyclone transition.** The compact effect table (effect_parameters.jsonl), record `Buff_Hathor_AddSkill2`, retains `/4/Properties` `AbilitiesGameplayEffectComponent.GrantAbilityConfigs`: `Ability=GA_Hathor_Skill2`, explicit level parameter **1**, InputID **2**, and removal-policy label **`RemoveAbilityOnEnd`**. This resolves the grant's class and configured input/level/removal fields. Native admission, effective talent mapping, hold/Power prerequisites, replacement, delivery and cleanup remain in [unknown](#open-questions); a class name alone does not establish a Cyclone packet or its cost.

## Configured Gaze completion and Power sources

Native callback delivery remains unverified. The following effects specify `OnCompleteNormal` handlers.

| Carrier | Ordered completion request | Exact export identity |
| --- | --- | --- |
| `Buff_HathorAnger_Gaze` | `Buff_HathorAngerStack_GazeEndAdd` | `asset:8012a30265d450c9291240d63707f3146f922fc8329b8a7d9d603b4175273830` |
| `Buff_HathorAnger_GazeEx` | `Buff_HathorAngerStack_GazeExEndAdd` | `asset:d7f5d4fd2edd55928677c800fffd20670d561557e40f17422d30deafe7c79961` |

Both carriers serialize duration scalar **1** against their respective `DT_HathorEffectFigure` Gaze/GazeEx duration rows, each constant **5**; they aggregate by source with limit **1**, `NeverRefresh` and `NeverReset`. The CDO's `RoutineExpirationEffectClasses` repeats the same request. That duplicated configuration does not establish two callbacks or two grants. Their `SKILL_BEGIN` requests use `UseSourceObject=true`; GazeEx also has a separate `SKILL_AFTER_HIT` path. Do not equate all removal, hit and normal-completion paths.

The end-add carriers bind `Con_Hathor_GazeEndAddAnger` and `Con_Hathor_GazeExEndAddAnger` under `/2/Properties/ApplicationRequirements` (`asset:dbd70c352077111434e1bde4ea286c3d88b37d56ce0e6ef459a5db1e79e48ce1`, `asset:356c060ca49e5e74fe06f8cd405dbe1f7d2454357434075699e2739fdb387613`). Their `/2/ScriptBytecode` casts **InstigatorActor**, tests its `Buff_Hathor025_Level2`, then directly requests `Buff_HathorAngerStack` on that actor. Frozen `1025AwakenEffect` binds **Effect2** to this Level 2 carrier and describes natural-expiry Power; this mapping is checked independently of the asset suffix.

- Base end-add graph (`asset:4bd38695538ab4751f5cc304447285ffbbb3d55ad30a489e59f576b4b0d872b8`): carrier test at **79**, activation at **167**, explicit true assignment at **309**. The literal `BufferData` has level **1** and stack-count argument **0**. Level 1 is not proof of one granted Power; the native zero-stack argument convention is unresolved.
- GazeEx end-add graph (`asset:5da1ed03c172db477712bc8d88df4e8bd1ac619e0fc269b590f48309a083d71d`): carrier test **79**, evaluate `Hathor_GazeExAddAnger` at coordinate **0** at **167**, convert and **FTrunc** at **303**, assign `nStackCount` at **563**, activate at **719**. The frozen constant row is **3**, giving a configured request for three stacks. Curve-result failure and failed cast/carrier paths reach the return without an explicit false assignment. These are side-effecting requirement graphs, not pure predicates to evaluate repeatedly.

`Buff_HathorAngerStack` (`asset:67507b80a991ea9e6e9699bc0bbd819db483fd7af5bcc4928ad6f7a6a95432d5`) serializes `/2/Properties` **Infinite**, `AggregateByTarget`, **StackLimitCount=6**; its scalar duration field **10** does not define a timer under Infinite. `/3/Properties/ApplicationRequirements` also requires `Con_Hathor_AngerStack` and `Con_IsServerOrStandalone`. The former (`asset:7212c0390961b70a34d2e44775f8675253d572fc8bf8cafd21279a29ffdcf685`, `/2/ScriptBytecode`) casts **TargetActor**, tests `Buff_HathorAngerActive` at **108**, and returns its negation at **189**. The serialized limit and no-Emergency predicate are located; native overflow, mutation and final admission are not established by those fields.

For A1, frozen **Effect1** binds `Buff_Hathor025_Level1` and states six Power on the first held Skill in battle. `Buff_HathorAngerStack_SkillAddOnce` (`asset:88b5838b9c15c68c6c96ab2e410ec40ba3026ce904d26d5cd7fcdd9da26b1646`, `/1/Properties/BuffEventEffectData/0`) requests **six** Power stacks and the once marker at BEGIN, gated by `Con_Hathor_SkillAddAngerOnce`. That graph (`asset:0ef2c452a8b725aa2374bbb1a8974b752695ea19ec8a38b0c10a2fdd6da5ae9d`, `/2/ScriptBytecode`) checks **InstigatorActor**: `not IsInPeace`, Level 1 present and marker absent, returning the conjunction at **403**. The marker (`asset:10a7a11e8ec79bfe13f420ccb361834cb8f2e86c6f7e971f30661780bcce4fdc`, `/1/Properties`) is **Infinite** and requests self-removal on `BUFF_LEAVE_BATTLE`. Its reset request is located; the [client evidence](evidence.md) identifies the owner Skill.6 caller; native battle-event delivery and activation ordering remain open.

Exact graphs and the 164-export, hash-checked inspection inventory remain in ; none of the selected exports has recorded parser warnings. This does not certify complete defaults or native execution. Only the two completion arrays above add new compact data; graph bodies remain cache-only. The existing executable Power policy is unchanged.

## Open questions

- Native buffer/delay arbitration for MeleePre and Riposte, direct switch on the BranchLoop seam or during AirAttack1, and earlier ordinary switches remain unresolved. Branch costs, landing precedence and modeled cancels are covered by the [held-Branch model](transitions.md#held-branch-and-landing).
- The [Gaze and Power declarations](#configured-gaze-completion-and-power-sources) expose the native requests. Exact battle-reset order, completion classification, zero-stack arguments and native GazeEx replacement remain unverified.
- The [Cyclone model](transitions.md#cyclone-costs-and-stages) consumes live Power at admission. Native grant arbitration and removal order at an active Skill boundary remain open. Direct Branch and AirAttack packet energy follow a separate positive-HP-loss model.
