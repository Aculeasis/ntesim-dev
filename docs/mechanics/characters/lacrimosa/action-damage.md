# Lacrimosa

`character:1004` · Chaos · Devilish Gift and Nightmare

[Actions and timing](#actions) · [Effects](#devilish-gift) · [Limits](#unknown-execution-policies)

[Lacrimosa Nightmare](nightmare-damage-and-duration.md)

Lacrimosa (`character:1004`) deals Chaos damage using live ATK. `DT_SkillDamageData` supplies packet coefficients, Ultimate energy (`ChargeAdd`), Esper Cycle (`HeterochromeAdd`) and Break (`UnbalValue`). [Typed packet data](../../../../crates/data/src/native_damage/lacrimosa.rs) owns the exact values.

## Actions

`Lacrimosa_Melee_001..004` and `Lacrimosa_Melee_B_001..004` sections bind ranged Normal continuity at 266225, 282232, 635313 and 1084468 µs and melee continuity at 712938, 366429, 580860 and 549141 µs. These are the selected rate-one `BP_JumpSection` plus `nFrame` deadlines for their ground sections. The later ranged stage-four gate applies to the next grounded Normal. Both fifth sections use their own `AnySkill` recovery because the final contact falls after the shared fallback.

| Input | Simulated packets |
| --- | --- |
| Tomato Percussion (ranged) | Five stages: Melee1, 3× Melee2, Melee3, 3× Melee4 + Melee6, Melee5. |
| Tomato Metal (melee) | Five stages: B_Melee1 + B_Melee2, 2× B_Melee3 + 3× B_Melee3_1, one projectile explosion + B_Melee4, B_Melee5 + B_Melee6, 3× B_Melee7 + B_Melee8. Stage three models a successful shatter of the stage-two projectile. |
| Flavor Variation | Uses SwitchModB once going to melee and Pan twice going to ranged. Each packet requests its own damage box. It changes form on admission; field exit preserves the selected form. |
| Morning Tomato | One area explosion. The source cooldown starts at admission and lasts 16 s. The Skill.2 marker at 0.471370 s arms the one-second fifth-stage carrier. In an adjacent source rotation, the Normal press uses the 0.586500 s AnySkill gate. |
| Working Day Judgement | Costs 120 energy; 20 s cooldown. Ranged Burst has four flurry packets and one slam. Melee Burst has two opening packets, five flurry packets and three finishers. Both use a damage box per contact. |
| Support | Source timing uses one sphere request with the purchased Support talent at the 0.930483 s QTE.1 notify. Adjacent supported combat inputs use the common 1.340612 s marker. Full recovery and a direct switch use the conservative parent cleanup endpoint at 1.408210 s. This follows the 1.316845 s no-swap interval. In the shared connected-pause policy, QTE.1 adds 0.320 s of Action delay once when it deals damage (0.400 s at 20% speed). World time continues. Explicit scheduled Support keeps the 0.1 s contact and 0.6 s recovery contract. |
| Critical Riposte and plunge | Riposte uses a sphere per contact and plunge uses a box. Riposte uses one immediate packet and five pulses at +0.15/0.23/0.31/0.39/0.47 s from the modeled common spawn. Plunge uses the base-height packet. Full live DSL admission for these two actions remains unbound. |

### Recipients and resources

Normal, Flavor Variation, plunge, Morning Tomato and Burst use the [primary-first box limit](../../shared/dummy-targets.md#recipient-caps). Support and Perfect Attack spheres share that cap. Each ranged Normal explosion selects targets separately. Three stage-two ranged explosions with eleven living dummies give 30 contacts and three resource grants.

The [source schedule](../../../../crates/content/src/characters/lacrimosa/skill.rs) uses montage event starts at rate one. Flavor Variation uses `SwitchModB`'s Melee.5_1 and `SwitchModA`'s Branch.2 and Branch.3. Projectile overlap uses the launch time without a travel estimate. Ranged section two launches all three projectiles together. Sections three and four use the `PlayerLacrimosaMelee3`, `Melee4` and `Melee4_1` delays and periods. A reached spawn request commits the actor's full train, including delayed checks. The model assumes these hits survive interruption.

Melee section two combines a direct `Melee.3` box and an aimed pan projectile. `DamageRange_Lacrimosa_MeleeModB_Pan` excludes the pan via `ExClassTypes` and `ExActorsByTags`. Its three `Melee.3_1` damage events occur before the next Normal gate. Explicit caller timelines retain the talent display grouping of those hits with section three. The model assumes a successful shatter at section three's `Melee.4_1` and uses the `PanExplode` box. Pan-only ranges with `ActorsByTags = Pan` add no direct dummy hits. Whether the late section-two `Melee.3_2` shatters the pan without a follow-up remains unresolved.

Each packet applies Break to each recipient. A causal area packet grants Ultimate energy and Esper Cycle once through its first recipient with positive HP loss; distinct hits can grant separately. Support gives 7.8 raw energy, 0 Cycle and 2.5 Break. The full Riposte gives 5.398 raw energy, 8.899 Cycle and 2.498 Break per target. Energy is attributed to the source, with the shared peer distribution and each recipient's efficiency and carry.

Two connected Melee1 groups at default efficiency give 2 × 2.376 = 4.752 Cycle. The owner retains four whole points and 0.752 carry regardless of the number of dummies. See the [packet checks](../../../../crates/content/src/simulation/tests/lacrimosa_actions.rs).

## Relative combat timer binding

Burst uses the [shared cinematic policy](../../shared/clocks-and-action-timing.md). In live source and replay, the pause component's `Common.EndAbilitySkill` comes from `GA_Lacrimosa_UltraSkillModA` at 3.983503 s in ranged stance and `GA_Lacrimosa_UltraSkill` at 4.218461 s in melee stance. The native `BP_CantChangePlayerNS` ends at 3.957158 s and 4.678198 s respectively. The modeled direct switch observes both restrictions. A ready ordinary input may proceed once its recovery and the cinematic release have passed. World timers pause during the cinematic interval. Explicit packet timelines use caller recovery. The ranged UltraSkill.1 event requests both actors. The model uses the `PlayerLacrimosaUltraSkill` trigger delay and period and the separate `PlayerLacrimosaUltraSkill1` spawn delay. Melee Burst uses the individual UltraSkill.1 through .3 markers. These rate-one projections leave native input buffering and contact pause unresolved.

### Incoming damage

The [simulator ignores these client immunity windows](../../shared/incoming-damage-harness.md#scope-of-scripted-hits).

Both directions of `GA_Lacrimosa_Evade` and `GA_Lacrimosa_PerfectEvade` use the shared [Dodge windows](../../shared/incoming-damage-harness.md#immunity-and-field-exit). Skill clears the bat exit route but can leave protection active. Riposte grants the long property at `Lacrimosa_PerfectAttack` entry via `Melee.3`. Attack end, replacement, exit or defeat removes it.

Both Ultimates grant `Buff_UltraSkill_ImmuneDamage` on activation. In ranged stance the GE component removes it on `Common.EndAbilitySkill`. In melee stance only the pause component declares that event. The melee `BP_TriggerEndAbilityEffect` marker at 4.741762 s is a possible endpoint on uninterrupted casts. The exact native melee callback remains unmeasured. `GA_Lacrimosa_QTE.ActivatedRemoveGEs` conflicts with the inherited `GA_QTEBase` grant. The activation order is unknown.

## Devilish Gift

Select one technique before rotation using `+params=[technique=tomato]` or `set lacrimosa.params.technique = tomato;`. The following totals assume every contact connects. Coefficients use the effective Skill talent.

| Selection | Technique | Contacts | Raw energy / Cycle / Break |
| --- | --- | --- | --- |
| `tomato` | Tomato Devil | Two waves of 16 homing missiles at 1.379–1.702 s and 2.132–2.543 s | 6 / 8 / 1.2 |
| `tome` | Black Tome | Two area hits at 1.384 s and 2.262 s | 6 / 8 / 1.2 |
| `swallow` | Swallowtail | Two area hits at 1.198 s and 2.410 s | 6 / 8 / 1.2 |
| `arachne` | Never-Ending Arachne | One area hit at 1.553 s | 6 / 8 / 1.2 |
| `rider` | Headless Rider | One spin hit at 0.454 s; the optional Normal input queues an area slam at 2.053 s | 3 / 4 / 0.6 per hit |

Devilish Gift starts the shared 16 s cooldown at its 0.230524 s notify. The wrapper grants +200 flat ATK for 15 World seconds from the book's 667 ATK and the native 30% clamp. Copied contacts use Skill damage and give no Morning Tomato Nightmare or fifth-stage follow-up. Sleep In still earns an extra Morning Tomato through five ordinary Normal sections.

The 0.250 s transformation marker anchors the copied attack timeline. Departure follows the [shared Skill switch rule](../../shared/action-timing.md#redirect-skill-swaps). Re-entry requires both the personal cooldown and the end of the transformation. Tomato Devil uses 3.350 s from commitment, estimated from 402 frames at 120 Hz between Skill icon dimming and portrait restoration. The other forms use the main montage end, including any queued Rider slam. These are estimates of native reversion. The separate 1.066667 s exit animation counts toward full recovery only. Rider accepts a slam press from 0.498921 s up to 1.103289 s, the start and end of the spin montage's `BP_JumpSection` after transformation. Use `skill, attack`. The press queues the slam on the original Skill cooldown. The sim anchors the slam to the spin end at 1.300 s.

Black Tome, Swallowtail and Arachne use `BP_AIType_DamageBoxBase.MaxCount = 10`. Swallowtail's two `act09` events in `mon_h_act_11_Steal_Montage` both select `Range_boss_08_act11_box01_Steal_BP`. The separate projectile requires `act01.2`, which this montage never emits. Rider's slam inherits the player box limit. Its spin uses collision event data, so it retains all eligible recipients. Tomato Devil's `act19.2–4` use event data and launch 6, 6 and 4 missiles respectively per wave. The projectile's own box points to the monster damage effect. The mapping from that box to the stolen effect remains uncertain.

Timings use rate-one client montage markers. Tomato Devil's missiles settle on the aimed dummy at launch time. Impact pause is omitted because its effect on copied montages and off-field projectiles has not been measured. Missile flight and the exact swap and Rider input frames still need a playback trace. The other book entries and learning mechanics are outside the modeled selection.

## Passives and awakenings

| Effect | Combat model |
| --- | --- |
| Tomato Banquet | Unlocks at breakthrough 2. A qualifying Discord adds one 400%-ATK packet from a living Lacrimosa, including off field, if the dummy is already Broken when the overlap is detected. Sample that state before Discord's gauge deduction or Daffodil's cap change. `AnHunZhouTwo` has category P and a constant 400% at all 15 coordinates. Its `GAName` is None, so the passive identity is a modeled binding. [Current kit cross-check](https://gachafans.com/nte/guides/lacrimosa-build-and-teams) |
| Sleep In | Unlocks at breakthrough 4. Five admitted ordinary Normal sections during the live Skill cooldown earn one extra Morning Tomato. Field exit clears partial count. An earned use survives field exit and preserves the original deadline when spent. Expiry clears unused permission. |
| A1 | Nightmare uses its enhanced per-stack talent row. |
| A2 | Entering with Support grants +15% damage for 15 World seconds. |
| A3 | The last hit of either fifth Normal stage [detonates Nightmare](nightmare-damage-and-duration.md#a3-detonation) on each surviving recipient, including after Morning Tomato. |
| A4 | Extends the Nightmare expiry interval from 3 s to 6 s. |
| A5 | Lacrimosa's [Nightmare ticks](nightmare-damage-and-duration.md#a5-maxhp-reduction-and-healing-source-chain) temporarily lower target MaxHP. She heals every 3 World seconds based on their damage, including off field. |
| A6 | Devilish Gift arms a five-World-second window. A return from an eligible ally can trigger Support and the matching Cycle without the ordinary Cycle payment. Consumption starts a separate five-World-second cooldown. Ordinary and earned Morning Tomato casts leave the window unchanged. |
| R3 | +1 to Normal, Skill and Burst levels at three owned awakenings. |
| R6 | 20% DEF ignore at six owned awakenings. The installed awakening text and effect curve agree. |

The ordinary Evade cancellation tag for [Baicang's entry](../baicang/action-damage.md) lasts 1.5 s after role-out. Flight and its resonance stamina discounts are outside the combat model.

### Free Support entry

In `1004AwakenEffect`, Effect6 uses the `star1` description and Level1 carrier. Both English and Chinese name Devilish Gift. The `GA_Lacrimosa_ChangeAvatar` commit handler checks the committed class against `Stolen Ability Class` before triggering cooldown and requesting `Buff_Lacrimosa004_Lv1TriggerReaction`. Its QTE-begin handler removes the permission and adds `Level1CD`. The sim measures the five seconds from Gift admission. The precise child commit frame remains uncertain.

During the A6 window a qualifying return triggers Nova or Scorch and Support once. The free route preserves the outgoing pool even at 100 Cycle. An overlap can trigger Discord. At the five-second deadline or during the internal cooldown, the standard paid route remains available. An empty outgoing pool then gives ordinary entry only.

[Public action checks](../../../../crates/content/src/simulation/tests/lacrimosa_public.rs) distinguish a target already Broken at Discord from one first Broken by the overlap.

## Unknown execution policies

- Explicit research timelines use ordered coincident delivery at the selected caller impact. Normal chains reset on another admitted ability, field exit or a gap greater than 2 s. Normal-to-other-input markers and Flavor Variation's stance-specific `JumpSection` branches have unresolved buffer, finish and pending-packet behavior. No Normal, Flavor Variation, or Morning Tomato montage supplies a direct switch opening. Normal and Flavor Variation use completion. Morning Tomato follows the [shared Skill switch rule](../../shared/action-timing.md#redirect-skill-swaps). This applies in either stance and to an earned cast. Native contact spacing, travel and shatter timing still need playback evidence.
- Both ordinary `GA_Lacrimosa_Evade` directions open `BreakSkill_Skill` at frame zero. The public front dash can use that gate for a ready Skill, which ends the ordinary Evade carrier and its role-out route. Back dodge remains outside source admission.
- `GA_Lacrimosa_PerfectEvade` uses the `Atk` section of `Lacrimosa_PerfectAttack`. Its Melee.1 event at 0.349822 s spawns both hit actors with zero spawn delay. The first is configured for immediate contact and matches the explicit caller's initial impact. The second runs the five-pulse repeat. `PerfectAttackModA` is a separate asset with different continuation markers. The reached attack montage lists Skill and Jump at entry and broad cancellation later, with an additional stance-gated Melee3 jump. Voluntary input before spawn, pending actor ownership after swap and the first direct swap need native execution evidence before full Riposte can use these windows.
- Morning Tomato's native cooldown marker is at 0.119548 s. The sim uses admission-time cooldown, a rate-one Normal gate and completion for other unbound inputs. An eligible early switch preserves the original cast and cooldown. The Skill projectile's travel and the 0.060 s dilation tied to its contact are outside this timing model. Sleep In's native enable marker is tied to Skill finish. The simulator counts admitted Normal sections during cooldown. An interruption before the Skill.2 marker discards the pending follow-up. Sleep In still counts an admitted Normal if the animation ends early. Nightmare already attached to a dummy persists off field. Devilish Gift's copied contacts continuing after switch and the Rider buffer are selected assumptions pending a playback trace.
