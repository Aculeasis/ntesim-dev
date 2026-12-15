# Aurelia

`character:1070` · Psyche · Legato, Cadenza Aria and Dissonance

[Damage](#packet-values) · [Timing](#public-timing) · [Effects](#passives-and-progression) · [Limits](#research-inputs-and-limits)

Aurelia (`character:1070`, Mitsuki in client assets) deals Psyche damage. The public source runner models Legato, Cadenza Aria, Canon Chorus, qualified Dissonance, authored plunges and Critical Riposte. Staccato is a finite research input.

## Packet values

Each row gives values per packet from `DT_SkillDamageData`. ATK coefficients below use talent level 1. Full talent curves and category data are in the [typed rows](../../../../crates/data/src/native_damage/mitsuki.rs). Ordinary Normal, plunge, riposte and jellyfish bullets use the Normal talent coordinate. Dissonance uses the separate Support coordinate.

Staccato's Critical Dodge bullets use Cappella's Normal talent (slot 1, `Ability.Melee`). The ordinary and powered packets have distinct `GAName` values and both use damage category Z.

| Packet | Count | ATK | Ultimate | Esper Cycle | Break |
| --- | ---: | ---: | ---: | ---: | ---: |
| Legato 1 | 1 | .347 | 2.168 | 3.619 | .428 |
| Legato 2 | 1 | .630 | 3.936 | 6.570 | .776 |
| Legato 3, ordinary / powered | 3 | .300 / .510 | 1.872 | 3.124 | .369 |
| Legato 4 | 4 | .099 | .620 | 1.035 | .122 |
| Staccato blast, ordinary / powered | 1 per slot | .258 / .438 | 1.300 / 1.288 | 2.100 / 2.146 | .300 / .258 |
| Staccato Critical Dodge bullet, ordinary / powered | 4 | .400 / .680 | 1 | 1.675 | .625 |
| Critical Riposte | 1 | 1.950 | 6.5 | 10.8 | 2.5 |
| Plunge | 1 | 1.300 × (1 + height bonus) | 6.5 | 10.8 | 1.3 |
| Dissonance | 1 | 2.000 | 5.3 | 0 | 2.5 |
| Cadenza Aria | 1 | 1.000 | 6.7 | 11.1 | 1.3 |
| Canon Chorus, initial | 5 | .890 | 0 | 0 | .445 |
| Canon Chorus, final | 1 | .552 | 0 | 0 | .276 |
| Harmonics | 3 | .500 | 0 | 0 | 0 |

One full Legato chain contributes 14.2 Ultimate, 23.701 Cycle and 2.799 Break against a single eligible target at unit efficiency. Canon Chorus costs 120 Ultimate, the capacity of Aurelia's pool, and contributes 2.501 Break per eligible target. Ultimate grants require positive HP loss and distribute 100% of the row to Aurelia and 60% to each eligible ally, before each recipient's efficiency. Only Aurelia gains Cycle from her packets, scaled by Cycle gain efficiency. A packet with several recipients grants each resource once. Break settles separately for each eligible recipient with a declared gauge. [Energy accounting](../../shared/energy-accounting.md) · [Break](../../shared/content-break-model.md)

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

Cadenza Aria grants Cadenza at .828678 and becomes ready 15 seconds after its .834835 contact marker. Canon Chorus starts its 15-second cooldown at admission. Research invocations without the public timing profile retain authored impact/recovery timing.

### Follow-up inputs

- The October `GA_Mitsuki_Melee` selects `Mitsuki_Melee1..4` for the grounded chain. Its `BP_JumpSection` transitions use 434831, 382400 and 959008 µs of montage progress before projected contact pauses. The `BreakSkill_Skill` markers are 551012, 579507, 1400855 and 741517 µs. Normal 4 restarts at ordinary recovery. The position-specific `MeleePre`, `AppearMelee` and `Melee2_notmove` routes are outside the grounded timing profile. Powered Legato 3 uses the same montage and transition as ordinary Legato 3.
- `GA_Mitsuki_PerfectEvade` selects `Mitsuki_PerfectEvadeAtk` for the Riposte's `Atk` section. Its `BP_JumpSection` targets Legato 3 from .439182 s with 23 frames and .01 s of trigger delay. The rate-one 60 fps model adds those inputs and the existing .297 s contact-pause estimate. A grounded Normal admitted from 1.129515 until 1.563551 s into Riposte starts Legato 3. At the closing timestamp it uses ordinary recovery and restarts the chain. Riposte damage comes from the earlier .356143 s montage request plus the actor's .05 s trigger delay. The `BP_TriggerParryAttack` interval concerns triggered parry and has its own conditions. The separate startup Skill and Jump markers need native arbitration and interruption behavior before they can be used as voluntary cancel gates.
- Cadenza Aria's grounded AnySkill, Move and Jump markers start at 1.108281 s before its local pause estimate. The projected Jump coordinate already matches completion, leaving the switch deadline unchanged. Plunge uses the `AirAttackEnd` Jump/AnySkill marker at .195412 s plus local pause as its recovery from authored landing. A public plunge uses a separate admission path. Dash and successful Dodge currently use the shared dash recovery. The front/back montages and critical Dodge's side-dependent entry into Riposte have separate windows whose selection and buffering are outside that profile.
- Canon Chorus has Move, AnySkill and Jump markers at 4.560442 s. Its earlier held Evade transition to `EvadeBranchEntry` requires the held-input selector. Research Staccato uses the finite ride profile. Its native entry-to-loop and release-to-End paths have separate windows, with Jump/AnySkill during Loop and an earlier Jump marker than AnySkill on End. The public profile has no sustained held Evade or release input.
- Direct switch uses the separately bound `BP_CantChangePlayerNS` ends for Canon Chorus at 4.810458 s and Dissonance at 1.083416 s of montage progress. Dissonance also projects its .32 s pause on contact and retains its separate ordinary recovery. Both remain subject to shared switch readiness. The first direct switch after Legato, Cadenza Aria, plunge, dash, Riposte, or Staccato is unresolved. The simulator uses ordinary completion where no owner switch marker is bound. Qualified QTE admission remains separate from the outgoing actor's switch gate.

The modeled early grounded transitions occur after the outgoing damage requests and preserve the scheduled packets and their owner. Staccato field exit stops pending ride blasts. Separately scheduled Critical Dodge bullets and Harmonics keep their existing owner attribution. Native projectile travel and cleanup across earlier unresolved cancels remain unmeasured.

## Relative combat timer binding

Canon Chorus uses action completion for cinematic release. Its native release marker is unresolved. [Shared clocks](../../shared/clocks-and-action-timing.md)

Source inputs include `DT_PlayerPackData`, `DT_MitsukiEffectFigure`, `1070AwakenEffect`, and the `Mitsuki_Melee1/2/3/4`, `Mitsuki_Skill_001`, `Mitsuki_UltraSkill`, `Mitsuki_QTE`, `Mitsuki_EvadeBranch`, `Mitsuki_PerfectEvadeAtk` and `Mitsuki_AirAttackEnd` montages. [Rust checks](../../../../crates/content/src/simulation/tests/aurelia_actions.rs)

## Passives and progression

| Effect | Implemented behavior |
| --- | --- |
| Cadenza | Skill refreshes the state to 12 seconds. It powers jellyfish projectiles. Canon Chorus has no Cadenza producer. |
| Harmonics, B2 | Natural expiry of the last Nova on a living target schedules hits at +.3, +.6 and +.9 seconds. Aurelia supplies live stats even off field. The owner and target must still be alive at delivery. |
| Crescendo, B4 | Each connected jellyfish-bullet recipient adds one stack worth 1% of base ATK. The model uses a common five-second expiry refreshed on hit. Without A6, first reaching 10 stacks sets a seven-second expiry for that hit. A later hit refreshes it to five seconds. |
| A1 | +15 percentage points of CR while Cadenza is active. |
| A2 | Explicit Critical Dodge success or admitted Dissonance grants five seconds of Cadenza or adds five seconds up to 12 remaining. |
| A3 | +20% Burst damage bonus while Cadenza is active. |
| A4 | +20% base DEF during the finite Staccato input. |
| A5 | +15 percentage points of Burst CR, additive with A1. |
| A6 | Raises the Crescendo cap from 10 to 20 and grants 10 stacks at Skill finish. |
| R3 | Three selected awakenings add one talent level to Normal, Skill and Burst. |
| R6 | Entering or extending Cadenza refreshes +8% Psyche damage for the living party for 15 seconds. |

`.aurelia.res.crescendo` exposes the live stack count. `.aurelia.mods.cadenza` and `.aurelia.mods.crescendo` expose remaining World time.

## Recovered Nova extension source

`DT_ReactionExtendDataTable` row `1070` binds `Buff_Mitsuki070_Passive1` to an infinite Nova attachment. The end listener requests the finite damage carrier with a one-second duration and .3-second period. The current Global damage export labels the Psyche packet Category A. The simulation treats the passive as separate reaction follow-up damage. Native interaction with Normal-only modifiers remains uncertain.

## Research inputs and limits

- Staccato currently schedules four blasts in a fixed two-second ride. A scripted Critical Dodge during the ride can schedule four extra bullets at +.2, +.4, +.6 and +.8 seconds. Field exit or a different cast stops pending ride blasts. The finite ride selects its ordinary or powered blasts from the Cadenza deadline captured at entry. The public held-movement entry, sustained loop, stamina drain and release recovery are absent.
- `Mitsuki_EvadeBranch` enters `Loop` at .958333 s. The section repeats at 5.091667 s after two 2.066667 s animation segments. Each has eight paired Branch.1/2 requests and 15 StrengthCost markers. The English and Chinese `Mitsuki_SkillDes` keys `EvadeBranchPowerCost_num` and `EvadeBranchPowerCostLow_num` give 5 stamina/s and a minimum remainder of 40. The Melee tips row references those keys directly. The separate `DT_MitsukiEffectFigure.Stamina_Persecond_Show` curve holds 38. Applying the magnitude of `Buff_MitsukiEvadeBranch_EnergyCost` once per loop marker gives 30 × .6866 / 4.133333 ≈ 4.9834 coefficient units/s. The native stamina conversion and entry cost remain unresolved.
- The fixed public profile does not model pre-contact Skill cancellation and its short cooldown, native projectile travel, or contact-dependent hitstop. The two-second Legato reset rule, buff refresh policy and projectile recipient selection are modeling choices.
- The client data gives the packet values. Live native eligibility for resource grants, the ordinary-to-powered projectile arbitration, and Crescendo's omitted expiration defaults remain unmeasured.
