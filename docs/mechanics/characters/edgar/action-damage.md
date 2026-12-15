# Edgar

`character:1021` · Cosmos · Keys and Wake healing

[Damage](#damage-energy-esper-cycle-and-break) · [Timing](#action-timing) · [Effects](#healing-passives-and-upgrades) · [Limits](#modeling-limits)

Edgar (`character:1021`) deals Cosmos damage. The build-backed combat model uses `edgar.full_kit_v1`.

## Damage, energy, Esper Cycle and Break

Damage packets scale with live ATK and use their native talent coordinate. Energy and Cycle accrue once per packet with positive applied HP loss, including when a packet hits several dummies. Break is per surviving hit recipient with an explicit [Break profile](../../shared/content-break-model.md). See [energy and gauge rules](../../shared/energy-and-gauges.md) for settlement and efficiency.

| Packet | Count | ATK at talent 1 / 8 / 9 | Base energy | Esper Cycle | Break |
| --- | ---: | --- | ---: | ---: | ---: |
| Normal 1 | 1 | .309 / .530 / .572 | 1.931 | 3.215 | .390 |
| Normal 2 | 1 | .627 / 1.075 / 1.161 | 3.923 | 6.532 | .792 |
| Normal 3 | 2 | .390 / .668 / .722 | 2.436 | 4.056 | .492 |
| Normal 4 | 1 | .833 / 1.428 / 1.542 | 5.208 | 8.672 | 1.052 |
| Normal 5 | 1 | .698 / 1.196 / 1.292 | 4.366 | 7.270 | .882 |
| Plunge | 1 | .312 / .535 / .577 | 2 | 3.3 | .4 |
| Critical Dodge follow-up | 1 | 1.040 / 1.782 / 1.925 | 2.6 | 4.3 | 2.5 |
| Weight of Knowledge (Support) | 1 | 2 / 3.428 / 3.702 | 3.6 | 0 | 2.5 |
| Wild Current (Skill) | 1 tap, up to 7 held | .800 / 1.371 / 1.481 | 3.2 | 5.329 | .643 |
| Finnegan's Vigil (Burst) | 1 | 4 / 6.855 / 7.404 | 0 | 0 | 1.5 |

A full Normal chain yields 20.3 energy, 33.801 Cycle and 4.1 Break before modifiers. A full held Skill yields 22.4 energy, 37.303 Cycle and 4.501 Break. Skill hits one locked dummy per pulse, choosing the lowest-index living dummy if that target dies. Other attacks hit all eligible dummies. Plunge uses the authored landing delay and a normalized fall bonus of 0–100% on damage.

## Action timing

Coordinates are montage seconds at unit play rate. A connected packet adds owner-only action delay once. A queued Normal at recovery continues the chain. Earlier cancels drop unreleased montage requests. Normal 3 has two separate effect requests, so a Jump between them preserves the first delivered hit and drops the second request.

The October and installed Global PC exports bind `GA_Edgar_Melee` to `Edgar_Melee_001..005`. The first four `BP_JumpSection` starts plus `nFrame / 60` give candidate gates at 0.266652, 0.550000, 0.783025 and 0.816837 s, before local hit pause. Each also has a 0.01 s trigger delay. The simulator uses queued completion while their interaction is unresolved. Normal 5 restarts the chain. Ordinary Dodge and Riposte retain their separate queued transitions to `Melee1` and `Melee5`. The exact installed hotfix is unknown.

| Action | Damage event | Any-ability gate | Jump gate | Connected action delay |
| --- | --- | ---: | ---: | --- |
| Normal 1 | .183333 | 1.096206 | .200726 | .0297 |
| Normal 2 | .283333 | .950352 | .313329 | .0297 |
| Normal 3 | .200357, .433734 | 1.166324 | .225131 | .0603 per hit, onset +.04 |
| Normal 4 | .567506 | 1.276495 | .591627 | .0297, onset +.033 |
| Normal 5 | .734407 | 1.335250 | .766480 | .0297, onset +.033 |
| Plunge after landing | .049876 | .198548 | .082917 | 0 |
| Critical Dodge follow-up | .517731 | .901881 | 0 | .297 |
| Support | .716894 | 1.393653 | 1.393653 | .210 |
| Tap Skill | .866099 | 1.350100 | .928624 | 0 |
| Burst | 2.750956 | 3.398164 | 3.398164 | 0 |

- **Wild Current** enters Loop at .8 s for held inputs. Damage and healing repeat separately at .821980 s and .821711 s plus .6 s per loop, strictly before release. Forced release is at 4.9 s. A tap heals at .867115 s. Tap cooldown starts at .849585 s. A released channel starts cooldown .096741 s after release, and ordinary recovery ends .430891 s after release. Cooldown is 16 s plus 1.676 times elapsed Loop time, capped to 3 s of extra cooldown with A2. Interruption before a cooldown marker or Loop entry incurs 3 s. Interruption after Loop entry settles the base plus accrued extension from the interruption time. Time in the End montage adds no extension.
- **Dodge** uses the shared stamina profile. Ordinary front/back dodge uses .382994/.382437 s for the any-ability gate, .082544/.164091 s for jump, and immediate Skill cancel. Client-only immunity lasts .35 World seconds for an ordinary dodge and .8 for Critical Dodge. An authored paid Critical Dodge success restores 15 stamina, capped by the stamina pool. Its front/back any-ability gates are 1.004912/1.000811 s and the Skill gates are .328189/.428208 s. One Normal can branch to the follow-up from .033/.010 s through the queued recovery boundary. The follow-up can cancel into Skill immediately or chain into Normal 5 at ordinary recovery.
- **Burst** spends 100 energy and starts its 20 s cooldown at admission. Its damage and field spawn share the 2.750956 s marker. Cancellation before spawn leaves the key pool intact.

### Incoming damage

The [simulator ignores these client immunity windows](../../shared/incoming-damage-harness.md#scope-of-scripted-hits).

Edgar gains separate protection during the Critical Dodge follow-up, Support and Burst. Each grant ends on cancellation or its own `Common.EndAbilitySkill` marker. The original .8 s Dodge buff runs independently. Scripted hits still reach shields and HP. Authored HP costs still apply.

- `Edgar_PerfectEvadeAtk` sends `Melee.2` at section start. `GA_Edgar_PerfectEvade.EffectContainerMap` applies `Buff_ExtremeEvade_Property_Long` to the owner for 1 World second. Its removal marker is .889751 montage seconds into the follow-up. A connected follow-up reaches that marker after .889751 + .297 = 1.186751 s, so the World duration wins. Without contact the marker wins.
- `GA_Edgar_QTE` and `GA_Edgar_UltraSkill` apply `Buff_UltraSkill_ImmuneDamage` at activation. Its duration policy is infinite. The Support component inherits removal from `GA_QTEBase` at 1.378057 montage seconds, or 1.588057 s with connected pause. Burst removes it at 3.402224 s.

### Direct switch

`Edgar_UltraSkill` starts with a switch restriction and uses `BP_CantChangePlayerNS` through 3.326474 s. Its cinematic releases at `Common.EndAbilitySkill` at 3.402224 s, after the general input gate. Ordinary inputs and a direct switch wait through the release in the full-kit model. An admitted force interruption ends the montage lock and cinematic. Any field already spawned keeps its owner and timers, and the paid Burst and cooldown remain committed.

`GA_Edgar_QTE` inherits the start switch restriction from `GA_QTEBase`, and `Edgar_QTE` supplies a `BP_CantChangePlayerNS` end at 1.336149 s. The owner action clock projects that boundary through the .210 s connected pause. The explicit notify supplies a lower bound. The direct switch keeps the 1.393653 s completion fallback, projected on the same clock, while the inherited restriction's full release rule remains unresolved. Grounded or entry Normal, landing, Dodge and Riposte keep their individual completion fallbacks. Source timing provisionally uses the tap Jump opening at 928624 µs or the selected hold's Jump deadline at its release. The hold and release use Edgar's original cast clock. The Loop has no verified native switch opening. The World switch cooldown and incoming Support qualification are checked separately.

## Relative combat timer binding

The Burst cinematic releases at `Edgar_UltraSkill` Common.EndAbilitySkill, 3.402224 montage seconds. Use the [shared cinematic clock](../../shared/clocks-and-action-timing.md) for cancellation and overlap.

## Healing, passives and upgrades

Skill rescans living injured party members per heal request and selects lowest current HP, with party order breaking ties. Burst's field heals the active living actor. Both use `flat(talent) + ratio(talent) × Edgar's live Max HP`, followed by healing modifiers and HP clamping. At talent 1 the Skill uses `300 + .014 × Max HP` and the field uses `350 + .011 × Max HP`. Actual healing, attempted healing and overheal are available to equipment callbacks.

| Unlock | Simulated effect |
| --- | --- |
| B2 Gentle Edge | A qualifying Vita Pistil on a Remora target replaces the ordinary Charge energy with 120 raw energy for the current active actor. The same recipient gets zero from subsequent qualifying pistils for 30 World seconds. Charge Efficiency and energy cap apply to the grant. |
| B4 Unchanging Warmth | The first Skill heal request grants one Key of Truth with a 6 s nonrefreshing gate, even with no injured ally. Edgar's admitted Support also grants one. Cap 3. Burst samples and clears the pool at field spawn. Each sampled key adds 1 s to the 10 s field. Keys survive ordinary switches and clear on defeat. |
| A1 | With B4, teammates' admitted Support casts grant Edgar one key each, including while he is off field. |
| A2 | Caps Wild Current's cooldown extension at 3 s. |
| A3 | Multiplies Skill healing by 1.15 at or below 30% recipient HP before healing. |
| A4 | Adds 50% to the Skill damage bonus for every pulse. |
| A5 | Adds 20% to Edgar's static Max HP percentage pool. |
| A6 | Adds 15% DEF of each living ally's own base DEF while Edgar's field is active. All party slots are in range in the dummy model. |
| R3 | Adds one talent level to Skill, Burst and Support, up to native talent 13. |
| R6 | Accumulates one pending Charge per 3% of loss-time Max HP actually lost by a party member, including Edgar. Fractions combine up to 20. A paid Burst floors the pool for a self refund through Charge Efficiency and resets the entire pool. Shield absorption and Max HP clamps contribute nothing. |

The field persists through ordinary switches. Healing ticks start after 1 World second, repeat every World second and may tick at lifetime expiry. Cinematics pause both clocks. Hotori's active stop pauses tick activity while the field's object lifetime advances. Replacement, Edgar's defeat and leaving combat end the field and its DEF bonus.

`Skill.2` grants the owner `Buff_Edgar_TreatKey_KongKe` independently of the heal selector. This 6 s effect grants a key at entry and is also listed for removal at Skill end. The simulation keeps the 6 s deadline across actions. Ordinary Skill cooldown exceeds that interval. `Buff_Edgar_TreatKey` requires `Con_Edgar_Pas2`, which checks the source's Passive 2. At field creation, `BP_EdgarUltraSkillField.CalcFieldDuration` checks the same passive before sampling stacks. BeginPlay sets the lifetime before removing the keys. Burst also lists key removal at ability end. Whether that path runs on cancellation before spawn remains unresolved.

The English and Chinese A3 descriptions say “below 30%”. The calculation in `Edgar_Skill_Treat.HTCustomCalculateBaseMagnitude` uses `LessEqual_DoubleDouble` on current HP divided by Max HP, so equality qualifies. At talent 1 with 10,000 source Max HP, a recipient at 300/1,000 gets (300 + 140) × 1.15 = 506 before other modifiers.

## Modeling limits

- Gentle Edge's game text ties the 120-energy grant to the actor whose Support triggers Charge. The shared reaction currently models Charge on later pistil contact. The exact Support linkage and immediate grant timing remain unbound.
- Release and cancellation edges, the Critical Dodge follow-up's input buffer, and the final Wake tick use timing estimates. The simulator uses the configured 15-stamina restore for authored Critical Dodge success. Native branches of its stamina-cost check, A1's native event dispatch, R6's HP-cost eligibility and refund timing remain unverified.
- An ordinary switch changes the active actor. The optional native AppearMelee branch is unbound pending an authored switch-entry Normal window.
- Native range, movement and the precise plunge height curve are outside the stationary-dummy model. Target positioning and field radius cannot remove specific actors from healing or A6 coverage.

Client references are `DT_SkillDamageData`, `DT_EdgarEffectFigure`, `1021AwakenEffect`, `GA_Edgar_*`, the `Edgar_*` montages, `Buff_CommonEvade_Property`, `Buff_ExtremeEvade_Property`, `Buff_ExtremeEvade_EnergyAdd`, `BP_EdgarUltraSkillField`, `Calc_Edgar_Passive1` and `Calc_Edgar_Level6Extra_Charge`. [Consumed damage rows](../../../../crates/data/src/native_damage/edgar.rs) · [Action timing](../../../../crates/content/src/characters/edgar/clock/profile.rs)
