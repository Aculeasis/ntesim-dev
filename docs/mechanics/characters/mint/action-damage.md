# Mint

`character:1019` · Anima · Wind, stamina and held attacks

[Damage](#damage-energy-and-break) · [Timing](#action-timing) · [Passives](#passives) · [Awakenings](#awakenings-and-resonances) · [Limits](#limits)

[Mint reviewed A0 build](build-candidate-context.md)

Mint (`character:1019`) deals ATK-based Anima damage. The [Rust packet table](../../../../crates/data/src/native_damage/mint019.rs) contains the 22 used rows from the Global client's `DT_SkillDamageData` and their full talent curves. `1019AwakenEffect1`, `DT_MintEffectFigure` and the reached ability/effect maps supply the owner effects. The [reviewed A0 build](build-candidate-context.md) records a separate static configuration.

## Damage, energy and Break

Values are per packet, before efficiency, recipient sharing and caps. The multiplier is at talent level 8. Packet names omit `GE_Player_Mint_`.

| Action | Packet suffixes in order | ATK multiplier | Ultimate Charge | Esper Cycle | Break |
| --- | --- | --- | --- | --- | --- |
| Normal 1 | Melee1_Damage_New, Melee2_Damage_New | .178, .396 | .578, 1.283 | .966, 2.142 | .116, .257 |
| Normal 2 | Melee3_Damage_New | .291 | .943 | 1.575 | .189 |
| Normal 3 | Melee4_Damage_New, Melee5_Damage_New | .449, .584 | 1.455, 1.893 | 2.429, 3.161 | .291, .379 |
| Normal 4 | Melee6_Damage_New | .315 | 1.023 | 1.708 | .205 |
| Normal 5 | Melee7_Damage_New, Melee8_Damage_New | .437, .896 | 1.417, 2.907 | 2.366, 4.853 | .283, .581 |
| Hold opener | Evade1_Damage ×3, Evade4_Damage | .485 ×3, .800 | 1.418 ×3, 2.335 | 2.361 ×3, 3.888 | .282 ×3, .465 |
| Hold spin | Evade5_Damage, up to 30 hits | .228 | .667 | 1.111 | .133 |
| Plunge | AirAttack1_Damage | 1.114 | 3.300 | 5.400 | .700 |
| Critical Riposte | PerfectEvadeAttack_Damage | 2.982 | 4.400 | 7.300 | 2.500 |
| Redirect Skill | Skill1_Damage_New ×2 | 1.542 each | 2.450 each | 4.100 each | .500 each |
| Burst | UtraSkill1_Damage_New through UtraSkill7_Damage_New | 2.273, 1.008 ×5, 6.401 | 0 | 0 | .249, .110 ×5, .700 |
| Support | QTE1_Damage | 3.428 | 8.400 | 0 | 2.500 |

- Each packet uses the [primary-first box limit](../../shared/dummy-targets.md#recipient-caps), including AirAttack1, Melee5 and Skill5. Each Redirect pass makes a separate request, so eleven surviving dummies receive twenty hits in total.
- The shared [Ultimate Charge ledger](../../shared/energy-accounting.md) and Cycle ledger count a connected attack group once across dummies. Ultimate Charge uses the owner's and each eligible teammate's own efficiency/carry, with the Anima team-share coefficient .6. Cycle uses Mint's own pool. Break applies to each hit dummy with a [declared Break profile](../../shared/dummy-targets.md#break-and-incoming-damage).
- An uninterrupted five-stage Normal chain supplies 11.499 Charge and 19.200 Cycle, with 2.301 Break per target at unit efficiency. The full hold section supplies 26.599 / 44.301 / 5.301. Skill supplies 4.900 / 8.200 / 1.000. Burst spends 100 Ultimate Charge on admission and contributes 1.499 Break per target.
- Support performs one packet on an engine-qualified switch, using the outgoing participant's shared Cycle payment. Normal stages loop through 1–5. Entry and approach replace stage 1 and advance the chain. An input-start gap over 2 s, another ability or field exit resets it.
- Hold spends from the account stamina pool. Its four opener hits have no separate debit. Wind suppresses stamina recovery from montage progress 1.416667 s. Each of the 30 spin opportunities costs 2 stamina scaled by use efficiency, including misses. Release or inability to pay enters End before further damage. Natural End starts at progress 5.410 s and adds .616639 s of recovery. The named tenacity cue can pause the hold-end timer independently of other timers.
- Plunge requires Jump and a declared landing. Its single landing hit scales by `1 + fall_damage_bonus` with bonus in [0, 1]. An explicit successful parry during paid Dodge selects the Back section after 20 ms. Back and Front have no damage packet of their own.

## Action timing

The [native clock](../../../../crates/content/src/characters/mint/clock.rs) projects montage offsets at a nominal rate of one source unit per real second and applies actor-local hitstop on contact. Native playback, cache delivery and undocumented hitstop defaults lack live measurements.

| Action | Nominal offsets from input (s) | Recovery (s) |
| --- | --- | --- |
| Skill | Cooldown notify .182791, A5/R6 `Display.1` .199568, hits .200178 and .515924 | .868323 |
| Burst | 1.615911, 1.754891, 1.937954, 2.143918, 2.260660, 2.427269, 3.499036 | 3.907992 |
| Support | .739424 | 1.366703 |
| Riposte | .227216 | .443505 |
| Plunge | .064514 after landing | .333451 after landing |

Skill starts its 6 s world cooldown at its notify. An explicit interruption before that notify starts a 3 s cancel cooldown. Interrupting before `Display.1` cancels its pending effects, including on scheduled Skill casts. Each connected Skill hit adds .0495 s of lost montage progress, so a connected two-hit cast recovers at .967323 s.

### Follow-up inputs

- The `Mint_Melee_001..004` JumpSections bind the next grounded Normal at 365930, 198526, 632137 and 199483 µs under the nominal frame model. The same Melee2 transition applies to both `Mint_AppearMelee` and `Mint_PreMelee` at 365931 µs. Normal 5 restarts at ordinary recovery. Jump uses each outgoing section's own `BreakSkill_Jump` window. Authored plunge uses its separate landing condition and `Mint_AirAttackEnd` Jump window at 216850 µs after landing. The source executor uses the ordinary recovery fallback for entering a new plunge from another action.
- Ordinary paid Dodge uses `GA_Mint019_Evade` and the selected `Mint_FrontEvade` or `Mint_BackEvade` montage. Both have a Skill window at montage start. Jump opens at 82544 µs on Front and 164091 µs on Back. The modeled general recovery uses their AnySkill starts at 333716 and 382863 µs. The 900000 µs world Dodge cooldown is checked independently. The older Move-based Dodge deadlines on other actions remain model assumptions.
- A declared successful Critical Dodge selects the corresponding `GA_Mint019_PerfectEvade` montage, with Skill at 340205 µs on Front or 448540 µs on Back. Front Jump opens at 82544 µs and Back Jump at the section start. Explicit successful parry enters this Back section after the declared 20000 µs trigger delay. The separate Critical Dodge outcome arms the Riposte. The selected `Mint_PerfectEvadeAtk` Riposte has Skill and Jump windows at section start. A voluntary replacement before its 227216 µs contact drops the pending request. A connected hit has already settled its energy and A1 eligibility.
- A held Normal checks for `Begin` in its selected ground or landing section. During a grounded Normal, entry or approach, the next Normal waits for both the tap window and release of the attack button. If `Begin` occurs before release, its own input windows take over.
- In the current Global `Mint_Skill_001_Begin`, the first `BreakSkill_Jump` window ends at 547587 µs and the second opens at 1276349 µs. With all three Evade1 hits connected, the second opens at 1276349 + 3 × 49500 = 1424849 µs after Begin. The explicit Redirect Skill window opens at 1818746 µs, where the model also uses its AnySkill marker for grounded Normal and Burst. Release, natural timer expiry and exhaustion enter `Mint_Skill_001_End`, with Jump at section start and ordinary recovery at 616639 µs. The unbound follow-ups use completion of the named hold timer and End. Native cache input and button-release arbitration remain unresolved.
- Qualified Support uses `Mint_QTE` after shared eligibility and Cycle settlement. Its AnySkill, Move and Jump windows start together at 1366703 µs. The entry and Support ability maps also contain native auto-targeting routes into AppearMelee. The authored entry Normal, Dodge into MeleePre, Riposte into Melee3 and the Critical Dodge opportunity still lack native dispatch or buffer arbitration for their additional JumpSection delays. The simulation keeps its existing explicit inputs for those routes.

### Dodge and incoming damage

Evade grants `Buff_CommonEvade_Property` and checks `Buff_ExtremeEvade` before entering Perfect Evade. A successful Critical Dodge pays the ordinary cost first. The begin event of `Buff_ExtremeEvade` gives `Buff_ExtremeEvade_EnergyAdd` (+15 stamina via `StrengthExecution`, capped at capacity) and `Buff_ExtremeEvade_Detection` (1.1 World seconds). Mint's Melee checks Detection for the Riposte replacement. Entering Atk consumes it. The model retains the single-use opportunity until expiry, another input or field exit. A parry alone does not grant these effects.

The [client-only immunity effects](../../shared/incoming-damage-harness.md#scope-of-scripted-hits) of the two abilities grant `State.Property.ImmuneDamage` for .35 and .8 World seconds respectively, including the Perfect Evade Back section when reached by parry. Field exit clears the timed grants. Skill and Jump cancels leave the timer running. `Mint_PerfectEvadeAtk` sends `Melee.3` on entry, granting the separate one-second `Buff_ExtremeEvade_Property_Long`. Its ability removes this effect at `Common.EndAbilitySkill` (.395318 s progress, .692318 s with the .297 s contact pause) or earlier exit.

Burst's `HTGAComponent_AddOrRemoveGE_0` grants the infinite `Buff_UltraSkill_ImmuneDamage` on activation and removes it on exit or `Common.EndAbilitySkill` at 3903489 µs. The earlier `EndAbilitySkill1` event has a different tag. Support inherits the activation grant from `GA_QTEBase` but also lists the same effect in `GA_Mint019_QTE.ActivatedRemoveGEs`. The native add/remove order is unknown.

### Direct switch and pending effects

Burst starts its 15 s cooldown on admission. Its `BP_CantChangePlayerNS` interval ends at montage progress 3792167 µs. The reached `GA_Mint019_UltraSkill` pause component releases separately on `Mint_UltraSkill/Common.EndAbilitySkill` at 3903489 µs. The runtime checks both deadlines. Support inherits `GA_QTEBase`'s start switch lock and uses the `Mint_QTE` switch notify end at 1333238 µs, projected through the reached Support contact pause. The common switch cooldown and incoming Support checks remain independent.

Direct switch uses ordinary completion for Normals, entry and approach attacks, Dodge, Riposte and Plunge. Source timing provisionally uses Redirect's Jump opening at 783683 µs on the reached Skill clock. Hold waits for its timer and End even though Skill can interrupt it earlier. The Wind effect listens to role exit and montage finish. Held spin hits come from their montage events.

Ordinary field exit and forced interruption remove the active action's remaining queued hit requests and release its stamina suppression. An early switch admitted through the provisional Redirect gate keeps that cast's original clock. Delivered contacts and their attributed effects persist. Burst cancellation or defeat clips the remaining cinematic pause. The separate `GA_MintActorWind_Skill` effect has a periodic actor-passive caller whose entry and lifetime are outside the modeled Wind spin train.

## Passives

- **Blossom Enhancement (breakthrough 2).** `DT_ReactionExtendDataTable/1019` adds 400 units to Vita Pistil damage radius. All eligible dummies are already in range, so the simulator gives it no numeric effect. The source supplies no replacement damage row.
- **Field DEF (breakthrough 4).** Mint gains +20% DEF on initial field assignment and later entries, and loses the buff on exit or defeat. Authored attacks with `basis=before_defense` read the live value. The companion 30% interruption resistance is unmodeled because interruption is an explicit scenario outcome and the game's armor calculation is unverified.

## Awakenings and resonances

| Selection | Effect in the simulator |
| --- | --- |
| A1 Task Force Operation | A connected Critical Riposte clears a running Skill cooldown. The first successful reset starts a nonrefreshing 3 s guard. |
| A2 Re-examination | Both Redirect Skill hits get +40 percentage points in the general damage bonus zone. |
| A3 Attendance Bonus | Allied Blossom or Hexed activation gives living Mint +15% ATK for 15 s, including off field. Reapplication refreshes one instance. |
| A4 Lunch Break | Mint gets +12 percentage points of CRIT Rate while there is at most one living eligible dummy. Re-evaluated for each packet. |
| A5 First Instinct | Redirect Skill's `Display.1` grants +25 percentage points of CRIT DMG for 6 s. A new application refreshes the buff. It persists on field exit. |
| A6 Elite Member | Mint's damage gets +15 percentage points in the damage bonus zone against a target at or below 40% HP immediately before the packet. |
| R3 Minty Bubble Tea | Three selected nodes give +1 effective level to Normal, Skill and Burst. Support uses its own level. |
| R6 | Six selected nodes make Redirect Skill's `Display.1` add 2 flat Esper Cycle to Mint once. The effect requires reaching the event and works on a miss. `Cau_Mint019Advance6_AddCharge` calls owner `AddHeterochromeValue(2)`. |

Attendance Bonus uses the selected A3 node independently of the R3 talent milestone. Living Mint receives one 15-second refresh when any teammate triggers Blossom or Hexed through a modeled reaction path, including autonomous owner paths. This follows the English and Chinese `Mint_SkillDes/GA_Mint_star3_des`. The `BUFF_EVENT_QTE_BEGIN` tag alone cannot establish team-wide delivery. The native dispatcher remains unverified. A4 models `LockRange_MintPas2` under the all-in-range dummy convention. The native query has radius 500 and a result cap of 10. A6 uses the explicit `LessEqual` asset predicate at 40%, while the description says “below”.

## Limits

- Native stamina settlement is unmeasured. The hold model pairs each spin opportunity with the reached −2 cost calculator. In `Mint_Skill_001_Begin`, the thirty `Common.StrengthCost` markers range from 2155 µs before to 2362 µs after their corresponding `Skill.5` events. The simulator requires payment at each damage opportunity, including misses. The client also has display values of 38 stamina per second and 6 s, which do not establish the per-event debit. Account capacity and recovery are scenario inputs.
- The hold-to-Skill cancel is modeled. Native weapon clash recognition and the shared parry carriers' Cycle grants depend on unresolved trigger, target-class and recipient rules. They are outside Mint's explicit Dodge, parry and Riposte outcomes.
- The model uses each damage row's Cycle basis, including 8.2 per Redirect Skill. Its client tooltip curve is 8. Native multi-target grant eligibility and settlement still lack direct meter observations.
