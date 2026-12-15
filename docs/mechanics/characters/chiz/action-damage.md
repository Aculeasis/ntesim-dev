# Chiz

`character:1073` · Cosmos · Grain, loans and the market

[Damage](#packets-and-gauges) · [Timing](#actions-and-timing) · [Effects](#passives-and-awakening) · [Limits](#verification-limits)

[Chiz Grain, loans and market](grain-and-market-source-findings.md)

Chiz is Cosmos character `1073` (`Chiichan073`). This card describes the stationary-dummy model. See [Grain, loans and the market](grain-and-market-source-findings.md) for the financial state and its verification limits.

## Packets and gauges

Each row gives the level-8 ATK ratio and raw Ultimate Energy, Esper Cycle and target Break per packet. The client stores 13 talent coordinates. Normal talent covers Barren, plunge and riposte, and Support uses its own talent. [Typed packet data](../../../../crates/data/src/native_damage/chiichan073.rs)

| Packet | Count on its route | ATK | Energy | Cycle | Break |
| --- | ---: | ---: | ---: | ---: | ---: |
| Normal 1 | 1 | .591 | 1.727 | 2.872 | .350 |
| Normal 2 | 3 | .293 | .855 | 1.421 | .173 |
| Normal 3 | 1 | .960 | 2.804 | 4.662 | .568 |
| Normal 4 | 5 | .358 | 1.046 | 1.739 | .212 |
| Normal 5 | 2 | .680 | 1.987 | 3.303 | .402 |
| Barren `Branch2 / Branch2_1` | up to 2 per target | 1.645 | 4.800 | 8 | .950 |
| Plunge | 1 | 1.542 × (1 + height bonus) | 4.500 | 7.500 | .900 |
| Critical Riposte 1 | 1 | .514 | .767 | 1.267 | .833 |
| Critical Riposte 2 | 1 | 1.028 | 1.533 | 2.533 | 1.667 |
| Support | 1 | 3.428 | 8.600 | 0 | 2.500 |
| No Grain | 1 + 1 | .326 / .686 | .966 / 2.034 | 1.578 / 3.322 | .193 / .407 |
| Half Grain initial | 2 | .912 | 2.650 | 4.450 | .550 |
| Half Grain held loop | ≤16 | .428 | 0 | 0 | 0 |
| Full Grain | 1 + 3 | .485 / .716 | 1.419 / 2.094 | 2.359 / 3.480 | .276 / .408 |
| Burst actor 1 | 4 | .764 | 0 | 0 | .134 |
| Burst actor 2 | 1 | .766 | 0 | 0 | .134 |
| Burst actor 3 | 1 | 4.749 | 0 | 0 | .831 |

Energy accrues once per connected request with positive HP loss. The source gets the raw amount, and eligible teammates each get 60%. Each receiver applies their live Charge Efficiency, fraction carry and cap. Cycle accrues by causal request and uses its own ledger. Break is per eligible target. A full Normal chain yields 16.300 raw Energy, 27.098 Cycle and 3.301 Break. Coins grant zero in all three channels. [Energy](../../shared/energy-and-gauges.md), [Cycle and Break](../../shared/cycles-and-break.md)

Normal, plunge, Riposte, Skill, Barren area hits and Support use the [primary-first box limit](../../shared/dummy-targets.md#recipient-caps). The three Burst actors use `UltraSkill1` and `UltraSkill2` spheres. Their cap remains unresolved, so Burst reaches all eligible dummies.

Barren's first phase has one locked-target request and another that excludes that lock before selecting up to ten other living targets. The exclusion survives the first target's defeat. The final box has its own ten-target cap. With twelve living dummies and no defeats, the three requests deliver 1 + 10 + 10 hits. The client also contains a `Branch_Damage` row (.775 ATK at talent 1, 3.9 Energy, 6.45 Cycle, .8 Break). Neither admitted route uses it because the decoded Melee effect containers bind `Branch2` and `Branch2_1`.

## Actions and timing

Normals 1–4 advance the chain at 366611, 433878, 683210 and 616006 µs plus reached hit pause. Their `BP_JumpSection` windows retain the 10, 12, 16 and 10 frame conditions. Terminal restart uses completion. Normal 1–5 allow Jump at 333817, 248872, 669966, 847815 and 842563 µs respectively. Other inputs use recovery unless specified below.

Times are montage progress in seconds unless noted. Connected hits apply owner hit pause once per causal request, with onset at hit +.0167 s. Lost progress per qualifying hit is .0594 s for Normal 1/3, .099 for Normal 5, .1485 for plunge, .184 for Riposte 2, .180 for each No Grain hit and .080 for each of the three Full Grain follow-ups. Support loses .160558 s at gates after the native .3 s Hermite curve. Released actor pulses run independently of owner montage hit pause. [Ordinary clock](../../../../crates/content/src/characters/chiz/clock/profile.rs), [Skill clock](../../../../crates/content/src/characters/chiz/pressed/profile.rs)

| Action | Hit or producer progress | Base recovery |
| --- | --- | ---: |
| Normal 1–3 | .200711 / .198745, .283704, .398206 / .517553 | .531209 / .783916 / .982782 |
| Normal 4 | .236106 spawn, five pulses at .15 s intervals from spawn | 1.099458 |
| Normal 5 | .333086, .666537 | 1.197803 |
| Barren | .749310 locked, .750524 secondary, 1.464538 final | 1.912478 |
| Plunge | .199456 after landing | .500015 after landing |
| Riposte | .150950, .333387 | 1.026147 |
| Support | .800160 | 1.736720 |
| No Grain | .183298, .599558 | .919881 |
| Half Grain | .599893, .966861 | 1.050484 pressed / 1.049910 held |
| Full Grain | .252173, .751256, .865237, .949679 pressed or .949538 held | 1.500268 pressed / 1.499861 held |
| Burst | 2.346949 spawn, pulses at +.01/.11/.21/.31, +.49 and +.98 | 4.250937 including cinematic release |

- Normal stages continue through recovery +2 action seconds and reset on another action or field exit. Already spawned Normal 4 pulses may finish off field.
- `attack[hold=0]` selects tap Barren. The simulator starts the 2.5 World-second limiter at admission, including on a later Jump cancel. The client binds `Buff_Chiichan073_Branch_Cheat` to `Branch.1` at .249717 s in `char_rabbit_skill_branch_Montage`. Its server-only tag leaves the native admission check unresolved. Jump opens at the .500015 s cue boundary and at .868260 s in the subsequent `Branch1` section. A positive hold after Normal recovery during the live chain skips the cue and the tap limiter. [Barren scenario](../../../../examples/chiz-barren-inputs.nte)
- Dodge costs 15 stamina. A declared successful Critical Dodge authorizes one next-Normal Riposte. Plunge takes authored landing time and a height bonus from 0 to 1. Qualified Support uses the outgoing actor's 100 Cycle and delivers one packet.
- `GA_Chiichan073_Evade` selects the ordinary `FrontEvade` or `BackEvade` montage. The front route admits Skill at its start and Jump at .082544 s. The back route admits both at .164091 s. Their general recovery fallbacks are .382780 and .384039 s. A successful Critical Dodge selects the corresponding `GA_Chiichan073_PerfectEvade` montage. Its front route admits Jump at .082544 s and Skill at .333716 s. The back route admits Jump at .000100 s and Skill at .350074 s. A voluntary Skill or Jump can replace Riposte's `Atk` at .000100 s. Both .000100 s gates include the positive trigger offset on a zero-position notify. The earlier `BP_JumpSection` windows for Dodge to `MeleePre`, Critical Dodge to `Atk` and Riposte to `Melee1` leave the exact input-to-start timing unresolved. Those transitions retain general recovery in the simulator.
- Skill starts with three stocks by default and refills one every 3 World seconds while below capacity. Presses pay one stock per No → Half → Full stage. A hold reserves two or three stocks. Held Half can spend through 16 pulses starting .2 s after loop entry, with natural end at 3.733333 s. A separate third press reserves one stock and finishes through the .268039 s loop gate without cashing out the remainder. A three-stock hold reaching natural completion cashes out before Full, with no second settlement. Held requests can continue off field. [Buffered Full scenario](../../../../examples/chiz-buffered-held-full.nte)
- Pressed No and Half Grain admit the next Skill at progress .632043 and .669036. Each replacement keeps live owner hit pause and cancels unreached montage hits, including Half Grain's second hit if the input arrives at its earliest gate.
- In `Chiichan073_Skill_2_ShortHold`, LoopHold starts at 5.983333 s. The simulator uses its 6.251372 s Jump opening as a provisional .268039 s minimum delay for buffered Full Grain. The native Skill transition also has frame and input conditions. A paid third tap remains committed if the hold ends before that gate. For a three-stock hold, a pause during the loop delays natural completion and the resulting Full Grain together. Held Full admits Jump at 1.327248 s in `Chiichan073_Skill_3_ShortHold`.
- Burst costs 100 Energy and starts a 15 World-second cooldown. Its market marker is at progress 3.420264.

## Relative combat timer binding

`char_rabbit_ultraskill_1_Montage` opens its general Skill and Jump window at 3.754213 s, ends its explicit switch restriction at 4.250000 s and fires `Common.EndAbilitySkill` at 4.250937 s. The latter releases the global cinematic pause and gates further player inputs. Market time begins at its own marker and advances on the World clock, including after a switch. [Shared clocks](../../shared/clocks-and-action-timing.md)

`GA_Chiichan073_QTE` inherits `StartLimitChangePlayer` for `QTE`. Its montage's explicit switch restriction runs through 1.650798 s and the simulator projects it through the same contact pause as other Support deadlines. After that restriction, direct swap still uses the general recovery fallback of 1.736720 s with applicable pause and the shared switch cooldown. Normal, Barren, Plunge, Dodge and Riposte keep their completion fallbacks. The three pressed tap Skills use provisional swap coordinates of 714457, 659934 and 1164855 µs for No Grain, Half Grain and Full Grain on the caster clock before applicable pause. Each value was initialized from that section's Jump marker. Positive holds and the separate tap that buffers Full Grain from held Half Grain keep their existing avatar gate and continuing producer clocks. The held Half and Loop Jump notifies belong to the played continuation, whose restrictions on the controllable avatar and cancellation effects are unresolved.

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
