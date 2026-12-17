# Chaos

`character:1071` · Lakshana · Crime, Dread Echo and Final Verdict

[Damage](#damage-energy-esper-cycle-and-break) · [Timing](#action-timings) · [Effects](#crime-dread-echo-and-final-verdict) · [Limits](#evidence-and-limits)

`character:1071` uses Lakshana damage. The executable damage and timing model covers ordinary and Dread Echo attacks, Final Verdict, Doubtmark, Retribution, qualified Support, Dodge, Critical Riposte and authored plunge. It includes both breakthrough passives, all six awakenings and both count-based resonances.

## Damage, energy, Esper Cycle and Break

[Native packet rows](../../../../crates/data/src/native_damage/chaos071.rs) use live ATK and normal critical, DEF and RES rules. The table shows each contact's values. Talent levels 1, 8 and 9 are examples from the full native curves.

| Action and packet | Contacts | ATK coefficient at Lv. 1 / 8 / 9 | Energy | Cycle | Break |
| --- | ---: | --- | ---: | ---: | ---: |
| Normal 1 | 1 | .182 / .312 / .337 | .913 | 1.519 | .181 |
| Normal 2, first | 1 | .151 / .259 / .279 | .754 | 1.256 | .149 |
| Normal 2, second | 1 | .390 / .668 / .722 | 1.951 | 3.247 | .386 |
| Normal 3 | 2 | .144 / .247 / .267 | .719 | 1.197 | .142 |
| Normal 4, first | 1 | .268 / .459 / .496 | 1.340 | 2.231 | .265 |
| Normal 4, middle | 2 | .102 / .175 / .189 | .510 | .848 | .101 |
| Normal 4, last | 1 | .860 / 1.474 / 1.592 | 4.300 | 7.159 | .851 |
| Normal 5, first two | 2 | .249 / .427 / .461 | 1.246 | 2.074 | .246 |
| Normal 5, last | 1 | .798 / 1.368 / 1.477 | 3.994 | 6.649 | .790 |
| Final Verdict, initial stage | 2 | .575 / .985 / 1.064 | 2.900 | 4.800 | .600 |
| Final Verdict, Settlement | 2 | 4.000 / 6.855 / 7.404 | 2.350 | 3.900 | .450 |
| Plunge | 1 | .450 / .771 / .833 | 2.300 | 3.800 | .500 |
| Critical Riposte | 1 | 1.060 / 1.817 / 1.962 | 2.700 | 4.400 | 2.500 |
| Onslaught (Support) | 1 | 2.000 / 3.428 / 3.702 | 6.400 | 0 | 2.500 |
| Doubtmark, first bite | 1 | .825 / 1.414 / 1.527 | 2.006 | 3.353 | .412 |
| Doubtmark, second bite | 1 | 2.175 / 3.728 / 4.026 | 5.294 | 8.847 | 1.088 |
| Retribution, suppression | 4 | 1.273 / 2.182 / 2.356 | 0 | 0 | .239 |
| Retribution, final hit | 1 | 2.909 / 4.986 / 5.384 | 0 | 0 | .545 |
| Justice in Time | 1 | 8.000 fixed | 0 | 0 | 0 |

Dread Echo swaps both Normal 2 rows, including their resource values. Normal, Final Verdict, plunge and Critical Riposte use Normal talent and retain source categories A, A, X and Z respectively. Qualification for Onslaught follows an adjacent-element switch that spends the outgoing actor's 100 Cycle. The next authored Normal after completed Support can use the Appear montage.

Each direct contact deals its full coefficient to targets selected [primary-first](../../shared/dummy-targets.md#recipient-caps) at admission, or at launch for Settlement. A target defeated before delivery drops out without replacement. A positive-HP contact grants Energy, Cycle and Crime once per packet across recipients. Energy uses the shared owner and 60%-to-ally grant and each recipient's efficiency, carry and cap. Cycle accrues to the owner. Break gauge damage settles independently per connected living recipient according to its declared Break profile. At base efficiencies one full Normal chain grants 18.202 Energy, 30.299 Cycle and deals 3.600 Break per eligible target. Doubtmark totals 7.300 Energy, 12.200 Cycle and 1.500 Break. Retribution spends 100 Energy at commit and deals 1.501 Break. [Resource rules](../../shared/energy-and-gauges.md) · [Cycle and Break rules](../../shared/cycles-and-break.md)

## Action timings

The October `char_Chaos_skill_melee_1..4_Montage` and their Ultra counterparts bind Normal continuation at 301510, 452373, 507153 and 1206604 µs montage progress in both forms. Appear uses the 301510 µs continuation. The terminal input and uncovered ordinary Skill follow-ups use AnySkill. Verdict holds retain their separate charged-input predicate, Crime admission and continuing clock. Native input buffering beyond the recorded frame thresholds remains unresolved.

Normal3 has a specific ambiguity in both forms. Its JumpSection starts at approximately 0.173820 s and specifies 20 frames. Adding 20/60 s gives 0.507153 s, while its serialized end is 0.506844 s. Ordinary recovery already opens at 0.506253 s of montage progress in the simulation. The native handling of the final JumpSection frame still needs confirmation.

Coordinates below are montage seconds, before hitstop. The model projects contacts and cancels through the owner clock. Connected packet pauses are .0198 s for Normal 1 and each Normal 3 contact, .005/.016 s for the two Normal 2 contacts in both forms, .0495 s for the first Normal 4 contact and each Doubtmark bite, .297 s for riposte, and .185253 s for each Settlement contact.

| Action | Contacts | AnySkill recovery |
| --- | --- | ---: |
| Normal 1 | .214573 | .499062 |
| Normal 2 | .237320, .394444 | 1.153976 |
| Normal 3 | .342045, .478629 | .506253 |
| Normal 4 | .194213, .304919, .418481, .618425 | 1.968881 |
| Normal 5 | .093479, .252913, .729399 | 1.072842 |
| Dread Echo Normal 5 | .093479, .252913, .752119 | 1.090035 |
| Appear Normal | .217820 | .499062 |
| Initial Verdict | .166691, .883658 | .898334 |
| Dread Echo initial Verdict | .167196, .883187 | .899451 |
| Settlement | .065847, .466857 | .633193 |
| Dread Echo Settlement | .065847, .431182 | .633193 |
| Plunge after authored landing | .047594 | .159289 |
| Critical Riposte | .250157 | .366207 |
| Onslaught | .704643 | 1.376352 |
| Doubtmark | .298280, .636395 | .955994 |
| Retribution | 2.807466, 3.180295, 3.501765, 3.947290, 4.792259 | 4.915031 |

- Normal retains its next stage through recovery and two more action-clock seconds. A different admitted input, field exit or form transition resets the chain.
- Combo Verdict uses an overlapping hold and the original montage's strict progress predicate. Supported parents are Normal, Appear, plunge and a live Settlement continuation. The latter requires progress beyond 1.06 s and a .2 s hold (.1 s in Dread Echo) before EndAbilitySkill at 1.088377 s (1.102773 s in Dread Echo). A cancelled montage drops future requests and keeps committed effects.
- Idle Verdict requires a hold of at least 1 s. If the hold cannot fit in a combo, automatic timing waits for ordinary recovery and then spends the entire authored hold on the lead-in. An explicit `window=hold` still yields at the requested opening.
- In the client, Settlement grants up to 1.1 s of damage immunity, clipped by recovery or cancellation. [Scripted hits](../../shared/incoming-damage-harness.md#scope-of-scripted-hits) still apply during Settlement and Retribution.
- Doubtmark starts its 15 s cooldown at .243640 s progress. A forced interruption starts its own cooldown at the interruption time, with 3 s below .2 s elapsed and 15 s otherwise. Retribution starts its 15 s cooldown at commit and blocks switches through 4.944578 s. [Clock and cancel implementation](../../../../crates/content/src/characters/chaos/clock.rs)
- Front and Back Dodge spend 15 stamina and retain the shared dash cooldown. The October `GA_Chaos_Evade` selects `FrontEvade` or `BackEvade`. Jump opens at .100091 s front or .164091 s back. Ordinary front dodge uses AnySkill at .351263 s and ordinary back dodge uses AnySkill at .382863 s. Back alone has a frame-zero Skill window.
- A declared successful Critical Dodge selects `GA_Chaos071_PerfectEvade` and authorizes one subsequent Normal as Critical Riposte. The front and back sections open Jump at .082544 s and .000100 s, Skill at .333716 s and .590149 s, and ordinary recovery at .998284 s and .795195 s. Riposte's `Atk` section opens voluntary Skill or Jump at .000100 s, before its .250157 s damage request. Burst uses general recovery after both Dodge and Riposte. A legal early Skill or Jump can remove a future Riposte request. It preserves any delivered damage, Crime and caused pause.
- The Critical Dodge sections both target `Atk` with a 15-frame `BP_JumpSection` and a .033 s trigger delay. The effective press and launch times, and the lifetime of a queued Riposte, remain unresolved. The model still admits Riposte at the existing ordinary recovery fallback and measures its impact from the start of `Atk`. Front ordinary dodge also names the position-dependent `MeleePre` and back ordinary dodge names `Melee1` in its section transition. Native routing after those windows and the separate Falling cancel predicate remain unresolved.
- Plunge requires authored flight time and height fraction `h` in 0–1, with coefficient scaled by `1+h`. The landing montage and Onslaught each open Jump on the same notify as AnySkill. Jump can use that exact recovery boundary while the source action is current. The opening and later Move markers describe different kinds of input. The model uses ordinary completion where no earlier supported transition applies.

### Direct switch

The saved October Retribution montage and its `StartLimitChangePlayer` section produce the 4.944578 s switch lock from cast start. Onslaught inherits `StartLimitChangePlayer` from `GA_QTEBase`, and its `BP_CantChangePlayerNS` extends through .875734 s of montage progress. This is a lower bound before the existing 1.376352 s completion fallback. The earliest direct swap after Normal 1–5 in either form, Appear, Verdict and Settlement, Dodge and Riposte, landing, or Doubtmark remains unresolved. The model uses each action's ordinary completion and still checks the shared switch cooldown and incoming Support qualification separately.

Chaos's modeled hits use the originating ability's montage events. Field exit clears pending requests from the retired action. Landed packets, committed costs and cooldowns, existing Warrant, the Remora listener and Dread Echo's world-clock phase survive exit. Dread Echo grants Crime only on its eligible on-field ticks. The ordinary `GA_Chaos071_Appear` and its parry section use separate client entry conditions. The modeled Appear Normal follows qualified Onslaught.

### Relative combat timer binding

Retribution uses `Common.EndAbilitySkill` in `char_Chaos_skill_ultraskill_Montage` at 4.802493 s progress to release its cinematic pause. The client uses the same event to end immunity. Cancellation or defeat clips the pause. The release coordinate is serialized in the montage. Its use as the shared combat timer release is a model choice. [Shared clocks](../../shared/clocks-and-action-timing.md)

## Crime, Dread Echo and Final Verdict

- Crime has an exact 0–1000 pool with default 0. Source inputs use `start_crime` and `.chaos.res.crime`. Ordinary Normal stages grant `22 | 33+15 | 28+28 | 35+13+13+19 | 41+41+94` for 382 per chain. Dread Echo swaps Normal 2's grants to 15+33. Doubtmark grants 50 per bite, plunge 30 and riposte 100. Other damage packets grant zero.
- Dread Echo starts at the 2.718888 s Retribution marker. The form lasts 12 combat seconds. A living on-field Chaos gains 30 Crime every .2 combat seconds, including the final tick. Off-field ticks grant nothing and the timer keeps its phase. The Burst cinematic suspends combat-time accrual through 4.802493 s, so at an isolated cast from zero the first tick lands at absolute 5.002493 s and form expires at 16.802493 s. `.chaos.dread_echo.active` reads the live form.
- At the end of Final Verdict's initial stage, read Crime after any due grants. At 1000, spend it once and launch both Settlement packets. Below cap, retain the pool. A hold can begin below cap and fill during startup. The action captures its form on admission, including Settlement that resolves after Dread Echo expires.

## Warrant, passives and awakenings

Doubtmark applies 15 s Warrant at .283733 s montage progress, before its first bite. It marks up to two living dummies, preferring the authored aim target and then ascending target index. Retribution marks up to ten living dummies in the same order at 2.700000 s. Each source's Warrant refreshes per target and survives field exit. Chaos gains +20 percentage points of general damage against his marked targets.

### Justice in Time (Breakthrough 2)

A living Chaos listens for the end of each real Remora, including reactions applied by allies while he is off field. Expiry or explicit non-death removal delivers one Lakshana Q-category packet only to the status recipient. It uses live stats and Warrant, with a separate final factor of `1 + min(3, .45 × max(0, duration − 5))`, where duration is in combat seconds since the latest application. Reapplication restarts that clock without triggering damage. Source death or target death cancels the follow-up. At 5, 10 and 12 seconds the effective coefficients are 8, 26 and 32 ATK before damage zones.

| Unlock | Combat effect |
| --- | --- |
| B4 · Prime Target | Warrant grants +30 percentage points of general damage to Chaos. |
| A1 · Piercing Insight | A connected packet that damages at least one target with this Chaos's Warrant grants 40% extra Crime once. |
| A2 · Charge / Sin | Chaos ignores 20% DEF for damage to targets with his Warrant. |
| A3 · Emberflare | Retribution commit grants Chaos +30 percentage points Crit DMG for 20 combat seconds. Recasting refreshes the buff. |
| A4 · Drowning Tide | When Chaos defeats a target with his Warrant, the lowest-index living dummy without his Warrant gets a fresh 15 s mark. An ally's finishing hit only clears the defeated target's mark. |
| A5 · Voidgaze | If exactly one living target has his Warrant, Chaos gets +20 percentage points of general damage against that target. |
| A6 · False Origin | Retribution commit fills Crime to 1000. |
| R3 · Justice / Truth | Three selected awakenings add one Normal, Skill and Burst talent level. |
| R6 · Light / Daybreak | Six selected awakenings reduce Lakshana RES by 10 percentage points on Warrant recipients for all damage sources. The model ties refresh and removal to Warrant. |

## Linked equipment

[What's Desired](../../weapons/fork_goldwool/passive.md) refreshes its Crit DMG window at successful Doubtmark recovery or Retribution commit. An interruption before the Skill finish prevents that refresh. [Street Boxer](../../sets/street-boxer/passive.md) responds to qualifying Remora or Stain. [Continuing native example](../../../../examples/chaos-native-cycles.nte)

## Evidence and limits

- Skill and Burst use `Ability.Skill` and `Ability.UltraSkill` respectively. Input slots remain 2 and 3.
- Both Doubtmark bites and all five Retribution hits carry `State.Damage.Summon` in `InheritableAssetTags.CombinedTags` on `GE_Player_Chaos_Skill1_Damage`, `Skill2_Damage`, `UltraSkill1_Damage` and `UltraSkill2_Damage`. A living [Exe with A4](../exe/action-damage.md) adds 10 percentage points of damage bonus to each. The hound's damage comes from montage events. These tags alone establish no independent summon lifetime for Burst Overclock.
- Retribution's `UltraSkill.1_1` uses the same `DamageRange_Chaos071_UltraSkill2` as its last hit. Doubtmark's `Skill.3` uses `LockRange_Chaos071_HuntMark.MaxCount = 2`. With eleven living dummies and no deaths, Doubtmark therefore produces 20 damage deliveries and two marks. Retribution produces 50 deliveries and ten marks.
- Both Dread Echo Verdict montages emit the ordinary `Branch.1` through `Branch.4` event tags. The simulator retains the `_Ultra` packet IDs as form labels. The corresponding damage rows, hit pauses and damage tags agree. `BP_ChaosLogicObj` references Crime keys for ordinary `Branch2_Damage` and `UltraSkill2_Damage` that are absent from `DT_ChaosEffectFigure`. Zero Crime for these contacts remains a modeling assumption.
- Packet channels and coefficient curves come from `DT_SkillDamageData`. Crime values come from the GE-keyed `DT_ChaosEffectFigure` and `BP_ChaosLogicObj`. The tooltip's 300 Crime per Normal chain differs from the 382 sum of the mapped contacts. The native curve and both English and Chinese descriptions (`Chaos_SkillDes.GA_Chaos_star1_des`) give A1 +40%. One English guide lists +30%. [Chinese kit and awakenings](https://wiki.mysqil.com/characters/kaesi)
- Remora's duration curve follows the published passive description. The recovered native calculator instead returns a flat +300% behind a Hathor passive gate. The two sources agree at 5 s and at Hathor's 12 s duration. Intermediate durations and native removal ordering remain unverified.
- R6's native child has its own 15 s timer and a NeverRefresh policy. The sim follows the Warrant lifetime based on the parent removal request. Exact R6 reapplication ordering, positive-HP versus native hit eligibility for Crime, Verdict's live Crime read and the form's final tick are modeled decisions.
- Action timing uses montage markers. Real hitstop, cancellation behavior and native target selection order have no live-client measurements. A4 kill credit follows the Chinese in-client description.
- Retribution's montage contains a passive-effect limit notify through 3.880336 s. Its flags have no verified combat mapping, so the sim applies no extra suppression from that notify.
- The distance-gated `MeleePre` approach and native geometry are outside the stationary-dummy model. Plunge takes authored flight and height.
