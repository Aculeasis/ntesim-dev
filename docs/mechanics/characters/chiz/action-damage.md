# Chiz

`character:1073` · Cosmos · Grain, loans and the market

[Damage](#packets-and-gauges) · [Timing](#actions-and-timing) · [Effects](#passives-and-awakening) · [Limits](#verification-limits)

[Chiz Grain, loans and market](grain-and-market-source-findings.md)

Chiz is Cosmos character `1073` (`Chiichan073`). This card describes the stationary-dummy model. See [Grain, loans and the market](grain-and-market-source-findings.md) for the financial state and its verification limits.

## Packets and gauges

Normal talent covers Barren, plunge and riposte, and Support uses its own talent. Plunge multiplies its landing coefficient by one plus the authored height bonus. See the [typed packet rows](../../../../crates/data/src/native_damage/chiichan073.rs) for coefficients and gauges.

| Packet | Count on its route |
| --- | ---: |
| Normal 1 | 1 |
| Normal 2 | 3 |
| Normal 3 | 1 |
| Normal 4 | 5 |
| Normal 5 | 2 |
| Barren `Branch2 / Branch2_1` | up to 2 per target |
| Plunge | 1 |
| Critical Riposte 1 | 1 |
| Critical Riposte 2 | 1 |
| Support | 1 |
| No Grain | 1 + 1 |
| Half Grain initial | 2 |
| Half Grain held loop | ≤16 |
| Full Grain | 1 + 3 |
| Burst actor 1 | 4 |
| Burst actor 2 | 1 |
| Burst actor 3 | 1 |

Energy accrues once per connected request with positive HP loss. The source gets the raw amount, and eligible teammates each get 60%. Each receiver applies their live Charge Efficiency, fraction carry and cap. Cycle accrues by causal request and uses its own ledger. Break is per eligible target. A full Normal chain yields 16.300 raw Energy, 27.098 Cycle and 3.301 Break. Coins and the held Half Grain loop damage grant none of those three gauges; the initial Half Grain hits have their own resource values. [Energy](../../shared/energy-and-gauges.md), [Cycle and Break](../../shared/cycles-and-break.md)

Normal, plunge, Riposte, Skill, Barren area hits and Support use the [primary-first box limit](../../shared/dummy-targets.md#recipient-caps). The three Burst actors use `UltraSkill1` and `UltraSkill2` spheres. Their cap remains unresolved, so Burst reaches all eligible dummies.

Barren's first phase has one locked-target request and another that excludes that lock before selecting up to ten other living targets. The exclusion survives the first target's defeat. The final box has its own ten-target cap. With twelve living dummies and no defeats, the three requests deliver 1 + 10 + 10 hits. The client also contains a `Branch_Damage` row (.775 ATK at talent 1, 3.9 Energy, 6.45 Cycle, .8 Break). Neither admitted route uses it because the decoded Melee effect containers bind `Branch2` and `Branch2_1`.

## Actions and timing

The Normal 1–4 `BP_JumpSection` windows retain the 10, 12, 16 and 10 frame conditions. The [Normal input profile](../../../../crates/content/src/characters/chiz/clock/profile.rs) distinguishes chain continuation from Jump. Project both through reached hit pause. Terminal restart and other inputs use recovery unless specified below.

Times are montage progress in seconds unless noted. Connected hits apply owner hit pause once per causal request, with onset at hit +.0167 s. Lost progress per qualifying hit is .0594 s for Normal 1/3, .099 for Normal 5, .1485 for plunge, .184 for Riposte 2, .180 for each No Grain hit and .080 for each of the three Full Grain follow-ups. Support loses .160558 s at gates after the native .3 s Hermite curve. Released actor pulses run independently of owner montage hit pause. [Ordinary clock](../../../../crates/content/src/characters/chiz/clock/profile.rs), [Skill clock](../../../../crates/content/src/characters/chiz/pressed/profile.rs)

The [secondary bindings](../../../../crates/content/src/characters/chiz/secondary.rs) cover plunge, Riposte and Support. Normal 4's actor emits five pulses at 0.15 s intervals from spawn. Barren requests its locked hit before the secondary and final hits. Half and Full Grain have separate pressed and held recovery. [Burst](../../../../crates/content/src/characters/chiz/market/mod.rs) spawns three actors: the first issues four early pulses, and the other two issue one later pulse each. Recovery includes cinematic release.

- Normal stages continue through recovery +2 action seconds and reset on another action or field exit. Already spawned Normal 4 pulses may finish off field.
- `attack[hold=0]` selects tap Barren. The simulator starts the 2.5 World-second limiter at admission, including on a later Jump cancel. The client binds `Buff_Chiichan073_Branch_Cheat` to `Branch.1` at .249717 s in `char_rabbit_skill_branch_Montage`. Its server-only tag leaves the native admission check unresolved. Jump opens at the .500015 s cue boundary and at .868260 s in the subsequent `Branch1` section. A positive hold after Normal recovery during the live chain skips the cue and the tap limiter. [Barren scenario](../../../../examples/chiz-barren-inputs.nte)
- Dodge costs 15 stamina. A declared successful Critical Dodge authorizes one next-Normal Riposte. Plunge takes authored landing time and a height bonus from 0 to 1. Qualified Support uses the outgoing actor's 100 Cycle and delivers one packet.
- `GA_Chiichan073_Evade` has separate front and back profiles. The ordinary front route admits Skill immediately; the back route opens its Skill and Jump gates together. Critical Dodge uses the corresponding `GA_Chiichan073_PerfectEvade` montage. Jump after a Critical back Dodge and Skill or Jump from Riposte's `Atk` use a 100 µs trigger offset on zero-position notifies. The earlier `BP_JumpSection` windows for Dodge to `MeleePre`, Critical Dodge to `Atk` and Riposte to `Melee1` leave exact input-to-start timing unresolved. Those transitions retain ordinary recovery.
- Skill starts with three stocks by default and refills one every 3 World seconds while below capacity. Presses pay one stock per No → Half → Full stage. A hold reserves two or three stocks. Held Half can spend through 16 pulses starting .2 s after loop entry, with natural end at 3.733333 s. A separate third press reserves one stock and finishes through the .268039 s loop gate without cashing out the remainder. A three-stock hold reaching natural completion cashes out before Full, with no second settlement. Held requests can continue off field. [Buffered Full scenario](../../../../examples/chiz-buffered-held-full.nte)
- Pressed No and Half Grain admit the next Skill at progress .632043 and .669036. Each replacement keeps live owner hit pause and cancels unreached montage hits, including Half Grain's second hit if the input arrives at its earliest gate.
- In `Chiichan073_Skill_2_ShortHold`, LoopHold starts at 5.983333 s. The simulator uses its 6.251372 s Jump opening as a provisional .268039 s minimum delay for buffered Full Grain. The native Skill transition also has frame and input conditions. A paid third tap remains committed if the hold ends before that gate. The model preserves the remaining hold through an allied cinematic both before and during the loop. Local hit pause still counts toward hold duration. For a three-stock hold, the cinematic delays natural completion and the resulting Full Grain together. Held Full admits Jump at 1.327248 s in `Chiichan073_Skill_3_ShortHold`.
- Burst costs 100 Energy and starts a 15 World-second cooldown. Its market marker is at progress 3.420264.

## Relative combat timer binding

`char_rabbit_ultraskill_1_Montage` opens its general Skill and Jump window at 3.754213 s, ends its explicit switch restriction at 4.250000 s and fires `Common.EndAbilitySkill` at 4.250937 s. The latter releases the global cinematic pause and gates further player inputs. Market time begins at its own marker and advances on the World clock, including after a switch. [Shared clocks](../../shared/clocks-and-action-timing.md)

`GA_Chiichan073_QTE` inherits `StartLimitChangePlayer` for `QTE`. Its montage's explicit switch restriction runs through 1.650798 s and the simulator projects it through the same contact pause as other Support deadlines. After that restriction, direct swap still uses the general recovery fallback of 1.736720 s with applicable pause. Normal, Barren, Plunge, Dodge and Riposte keep their completion fallbacks. No Grain, Half Grain and Full Grain taps follow the [shared Skill switch rule](../../shared/action-timing.md#redirect-skill-swaps). Positive holds and the separate tap that buffers Full Grain from held Half Grain keep their existing avatar gate and continuing producer clocks. The held Half and Loop Jump notifies belong to the played continuation, whose restrictions on the controllable avatar and cancellation effects are unresolved.

## Passives and Awakening

Breakthrough unlocks B2/B4. Awakening effects A1–A6 follow the selected identities. R3/R6 unlock at three/six selected effects. [Awakening levels](../../../../crates/content/src/characters/resonance.rs)

| Unlock | Effect |
| --- | --- |
| B2 Hanahaki Disease | Adds 4 raw Energy to a real Charge reaction for its active living recipient. One global carrier applies even while Chiz is off field or defeated. |
| B4 Hoarding | +20 percentage points of Chiz's received Charge Efficiency while on field. |
| A1 | +10% own Grain and loan capacities. |
| A2 | Credits 10% of the positive balance each World second in living Surplus. |
| A3 | The modeled price rise weight increases from 50 to 75, giving a .60 rise probability against weight 50 for falls. |
| A4 | +20 percentage points of Grain acquisition efficiency. |
| A5 | Deposits one own capacity of Grain per battle entry. Uses the ordinary deposit route and ignores acquisition multipliers. |
| A6 | Adds .15 to the general damage bonus of tagged Coin1/Coin2 packets. |
| R3 Friends and Family | +50 percentage points of acquisition in Debt. Chiz has zero resonance talent levels. |
| R6 Homecoming | Applies Cosmos RES −.10 to the target before the triggering Chiz hit calculates damage. The single stack per source and target lasts .05 s. Another hit during that window uses its remaining time. Other Cosmos damage can use the live reduction. |

B2 is bound by `DT_ReactionExtendDataTable[1073]` (`AddChargeValue=4`) and `Buff_Chiichan073_Passive1` (`CheckSourceDeath=false`). B4 uses `Chiichan_Pas2` and only Chiz's field state. `1073AwakenEffect` maps the eight awakening/resonance effects. R6's `Buff_Chiichan073_LevelExtra2` runs on `SKILL_HIT_BEFORE_CALC` and applies `LevelExtra2_1` with `AggregateBySource`, cap 1 and `NeverRefresh`. A6 uses the two coin tags through `Calc_ChiiChan_SkillDamUp`.

## Verification limits

- `DT_SkillDamageData` and `DT_SkillTeamChargeRelationData` provide packet values and sharing ratios. Montages provide coordinates and gates. Actual native wall-time pause composition and damage-dependent eligibility for shared channels have not been measured.
- The client maps each damage effect to its Grain curve. The Normal/Barren per-input grant cadence and the use of one reached Barren route for both inputs are simulator choices. Native per-pulse and per-recipient limits are still unresolved.
- Appear/Pre has no separate authored route. `GA_Chiichan073_Melee` binds `MeleePre` to Normal 1's packet with a distinct next-section frame condition. The separate `GA_Chiichan073_Appear.EffectContainerMap` references `Female051` children for `Melee.1` and `AirAttack.1`. Their reachability on entry is unresolved. Authored Normal and plunge use Chiz's Melee bindings. Enemy displacement, city mechanics and account Fons rewards are outside the stationary-dummy model.
