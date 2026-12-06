# Aurelia combat model

The October `GA_Mitsuki_Melee` selects `Mitsuki_Melee1..4`. Its standard grounded section transitions use 434831, 382400 and 959008 µs montage progress before the current contact-pause estimates. The corresponding Skill-family windows are 551012, 579507, 1400855 and 741517 µs. The separate `Melee2_notmove` asset has a different frame offset and lacks a verified runtime selector here. Normal4 restart, Cadenza and Crescendo keep their existing completion. The native timing of the Staccato branch transition and Canon Chorus cinematic release remain unresolved.

Aurelia (`character:1070`, Mitsuki in client assets) deals Psyche damage. The public source runner models Legato, Cadenza Aria, Canon Chorus, qualified Dissonance, authored plunges and Critical Riposte. Staccato is a finite research input.

## Packet values

Each row gives values per packet from `DT_SkillDamageData`. ATK coefficients below use talent level 1. Full talent curves and category data are in the [typed rows](../../../../crates/data/src/native_damage/mitsuki.rs). Ordinary Normal, plunge, riposte and jellyfish bullets use the Normal talent coordinate. Dissonance uses the separate Support coordinate.

| Packet | Count | ATK | Ultimate | Esper Cycle | Break |
| --- | ---: | ---: | ---: | ---: | ---: |
| Legato 1 | 1 | .347 | 2.168 | 3.619 | .428 |
| Legato 2 | 1 | .630 | 3.936 | 6.570 | .776 |
| Legato 3, ordinary / powered | 3 | .300 / .510 | 1.872 | 3.124 | .369 |
| Legato 4 | 4 | .099 | .620 | 1.035 | .122 |
| Staccato blast, ordinary / powered | 1 per slot | .258 / .438 | 1.300 / 1.288 | 2.100 / 2.146 | .300 / .258 |
| Staccato Critical Dodge bullet, ordinary / powered | 4 | .400 / .680 | 1 | 1.675 | .625 |
| Critical Riposte | 1 | 1.950 | 6.5 | 10.8 | 2.5 |
| Plunge | 1 | 1.300 Ã— (1 + height bonus) | 6.5 | 10.8 | 1.3 |
| Dissonance | 1 | 2.000 | 5.3 | 0 | 2.5 |
| Cadenza Aria | 1 | 1.000 | 6.7 | 11.1 | 1.3 |
| Canon Chorus, initial | 5 | .890 | 0 | 0 | .445 |
| Canon Chorus, final | 1 | .552 | 0 | 0 | .276 |
| Harmonics | 3 | .500 | 0 | 0 | 0 |

One full Legato chain contributes 14.2 Ultimate, 23.701 Cycle and 2.799 Break against a single eligible target at unit efficiency. Canon Chorus costs 120 Ultimate, the capacity of Aurelia's pool, and contributes 2.501 Break per eligible target. Ultimate grants require positive HP loss and distribute 100% of the row to Aurelia and 60% to each other living ally, before each recipient's efficiency. Only Aurelia gains Cycle from her packets, scaled by Cycle gain efficiency. A packet with several recipients grants each resource once. Break settles separately for each eligible recipient with a declared gauge. [Energy accounting](../../shared/energy-accounting.md) Â· [Break](../../shared/content-break-model.md)

## Public timing

Times are seconds from admission, except plunge offsets, which are measured from authored landing. The finite profile uses rate-one montage coordinates and fixed Normal/Skill hitstop estimates. Burst uses its action completion as the [cinematic release](#relative-combat-timer-binding).

| Action | Damage times | Recovery |
| --- | --- | ---: |
| Legato 1 | .195857 | 1.006006 |
| Legato 2 | .171300 | .599307 |
| Legato 3 | .151628, .290798, .461245 | 1.815171 |
| Legato 4 | .289210, .389010, .488810, .588610 | .820717 |
| Cadenza Aria | .834835 | 1.128081 |
| Canon Chorus | 2.491249, 2.747718, 2.997487, 3.173966, 3.338998, 3.934946 | 4.560442 |
| Dissonance | .805977 | 1.300967 plus .32 on contact |
| Critical Riposte | .406143 | 1.610207 |
| Plunge | .050169 | .215212 |

Legato loops after the fourth stage. A different ability, field exit or more than two seconds of idle time after recovery resets the chain. Ordinary third-stage projectiles stay on the locked target. Cadenza selects the powered row for each eligible slot and expands it to the other in-range dummies. The powered coefficient already includes the enhancement. Legato 1/2/4, Skill, Burst, Support, plunge and riposte use the all-in-range dummy model.

Cadenza Aria grants Cadenza at .828678 and becomes ready 15 seconds after its .834835 contact marker. Canon Chorus starts its 15-second cooldown at admission. Its switch gate is 4.810458 seconds. Research invocations without the public timing profile retain authored impact/recovery timing.

## Passives and progression

| Effect | Implemented behavior |
| --- | --- |
| Cadenza | Skill refreshes the state to 12 seconds. It powers jellyfish projectiles. Canon Chorus has no Cadenza producer. |
| Harmonics, B2 | Ending a Nova generation on a living target schedules hits at +.3, +.6 and +.9 seconds. Aurelia supplies live stats even off field. The owner and target must still be alive at delivery. |
| Crescendo, B4 | Each connected jellyfish-bullet recipient adds one stack worth 1% of base ATK. The model uses a common five-second expiry refreshed on hit. Crossing to 10 stacks grants a one-time two-second extension for that stack generation. |
| A1 | +15 percentage points of CR while Cadenza is active. |
| A2 | Explicit Critical Dodge success or admitted Dissonance grants five seconds of Cadenza or adds five seconds up to 12 remaining. |
| A3 | +20% Burst damage bonus while Cadenza is active. |
| A4 | +20% base DEF during the finite Staccato input. |
| A5 | +15 percentage points of Burst CR, additive with A1. |
| A6 | Raises the Crescendo cap from 10 to 20 and grants 10 stacks at Skill finish. |
| R3 | Three selected awakenings add one talent level to Normal, Skill and Burst. |
| R6 | Entering or extending Cadenza refreshes +8% Psyche damage for the living party for 15 seconds. |

`.aurelia.res.crescendo` exposes the live stack count. `.aurelia.mods.cadenza` and `.aurelia.mods.crescendo` expose remaining World time.

## Research inputs and limits

- Staccato currently schedules four blasts in a fixed two-second ride. A scripted Critical Dodge during the ride can schedule four extra bullets at +.2, +.4, +.6 and +.8 seconds. Field exit or a different cast stops pending ride blasts. The finite ride selects its ordinary or powered blasts from the Cadenza deadline captured at entry. The public held-movement entry, sustained loop, stamina drain and release recovery are absent. The native montage has eight blasts per 2.066667-second loop after .958333 seconds of entry. The 38/s display value and the .6866 executor coefficient still need a native unit conversion.
- The fixed public profile does not model pre-contact Skill cancellation and its short cooldown, native projectile travel, or contact-dependent hitstop. The two-second Legato reset rule, buff refresh policy and projectile recipient selection are modeling choices.
- The client data gives the packet values. Live native eligibility for resource grants, the ordinary-to-powered projectile arbitration, and Crescendo's omitted expiration defaults remain unmeasured.

## Recovered Nova extension source

`DT_ReactionExtendDataTable` row `1070` binds `Buff_Mitsuki070_Passive1` to an infinite Nova attachment. The end listener requests the finite damage carrier with a one-second duration and .3-second period. The current Global damage export labels the Psyche packet Category A. The simulation treats the passive as separate reaction follow-up damage. Native interaction with Normal-only modifiers remains uncertain.

## Relative combat timer binding

Canon Chorus uses the action-completion fallback because a reliable native release notify is unresolved. The cinematic pause clips at cancellation or defeat. [Shared clocks](../../shared/clocks-and-action-timing.md)

Source inputs include `DT_PlayerPackData`, `DT_MitsukiEffectFigure`, `1070AwakenEffect`, and the `Mitsuki_Melee1/2/3/4`, `Mitsuki_Skill_001`, `Mitsuki_UltraSkill`, `Mitsuki_QTE`, `Mitsuki_EvadeBranch`, `Mitsuki_PerfectEvadeAtk` and `Mitsuki_AirAttackEnd` montages. [Rust checks](../../../../crates/content/src/simulation/tests/aurelia_actions.rs)
