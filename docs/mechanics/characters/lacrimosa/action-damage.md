# Lacrimosa

`character:1004` · Chaos · Devilish Gift and Nightmare

[Actions and timing](#actions) · [Effects](#devilish-gift) · [Limits](#unknown-execution-policies)

[Lacrimosa Nightmare](nightmare-damage-and-duration.md)

Lacrimosa (`character:1004`) deals Chaos damage using live ATK. `DT_SkillDamageData` supplies packet coefficients, Ultimate energy (`ChargeAdd`), Esper Cycle (`HeterochromeAdd`) and Break (`UnbalValue`). [Typed packet data](../../../../crates/data/src/native_damage/lacrimosa.rs) owns the exact values. The client audit used the installed Global tables, `DT_GameplayAbilityTipsData`, `1004AwakenEffect`, and the ability, effect and montage assets.

## Actions

The Global PC `Lacrimosa_Melee_001..004` and `Lacrimosa_Melee_B_001..004` sections bind ranged Normal continuity at 266225, 282232, 635313 and 1084468 µs and melee continuity at 712938, 366429, 580860 and 549141 µs. These are the selected rate-one `BP_JumpSection` plus `nFrame` deadlines for their ground sections. The later ranged stage-four gate applies to the next grounded Normal. The installed owner exports use the October schema, with the exact installed hotfix unresolved.

| Input | Simulated packets |
| --- | --- |
| Tomato Percussion (ranged) | Five stages: Melee1, 3× Melee2, Melee3, 3× Melee4 + Melee6, Melee5. |
| Tomato Metal (melee) | Five stages: B_Melee1 + B_Melee2, 2× B_Melee3, B_Melee4 + 3× B_Melee3_1 + one projectile explosion, B_Melee5 + B_Melee6, 3× B_Melee7 + B_Melee8. Stage three models a successful shatter of the stage-two projectile. |
| Flavor Variation | Uses SwitchModB once going to melee and Pan twice going to ranged. Each packet covers all eligible dummies. It changes form on admission; field exit preserves the selected form. |
| Morning Tomato | One all-in-range explosion. The source cooldown starts at admission and lasts 16 s. The Skill.2 marker at 0.471370 s arms the one-second fifth-stage carrier. In an adjacent source rotation, the Normal press uses the 0.586500 s AnySkill gate. |
| Working Day Judgement | Costs 120 energy; 20 s cooldown. Ranged Burst has four flurry packets and one slam. Melee Burst has two opening packets, five flurry packets and three finishers. Both reach all living eligible dummies. |
| Support | Source timing uses one all-in-range packet with the purchased Support talent at the 0.930483 s QTE.1 notify. Adjacent supported combat inputs use the common 1.340612 s marker. Full recovery and a direct switch use the conservative parent cleanup endpoint at 1.408210 s. This follows the 1.316845 s no-swap interval and the shared switch cooldown still applies. In the shared connected-pause policy, QTE.1 adds 0.320 s of Action delay once when it deals damage (0.400 s at 20% speed). World time continues. Explicit scheduled Support keeps the 0.1 s contact and 0.6 s recovery contract. |
| Critical Riposte and plunge | The native packet paths cover all living eligible dummies. Riposte uses one immediate packet and five pulses at +0.15/0.23/0.31/0.39/0.47 s from the modeled common spawn. Plunge uses the base-height packet. Full live DSL admission for these two actions remains unbound. |

Each packet applies Break to each recipient. A causal all-in-range packet grants Ultimate energy and Esper Cycle once through its first recipient with positive HP loss; distinct hits can grant separately. Support gives 7.8 raw energy, 0 Cycle and 2.5 Break. The full Riposte gives 5.398 raw energy, 8.899 Cycle and 2.498 Break per target. Energy is attributed to the source, with the shared peer distribution and each recipient's efficiency and carry.

Two connected Melee1 groups at default efficiency give 2 × 2.376 = 4.752 Cycle. The owner retains four whole points and 0.752 carry regardless of the number of dummies. See the [packet checks](../../../../crates/content/src/simulation/tests/lacrimosa_actions.rs).

## Relative combat timer binding

Burst uses the [shared cinematic policy](../../shared/clocks-and-action-timing.md). In live source and replay, the pause component's `Common.EndAbilitySkill` comes from `GA_Lacrimosa_UltraSkillModA` at 3.983503 s in ranged stance and `GA_Lacrimosa_UltraSkill` at 4.218461 s in melee stance. The native `BP_CantChangePlayerNS` ends at 3.957158 s and 4.678198 s respectively. The modeled direct switch observes both restrictions. A ready ordinary input may proceed once its recovery and the cinematic release have passed. World timers pause during the cinematic interval. Explicit packet timelines use caller recovery. These rate-one projections apply no unmeasured contact pause and leave native input buffering and Burst contact spacing unresolved.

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

The early switch model uses the extracted transformation marker at 0.250 s. Normal rotation timing selects this gate when a teammate's switch immediately follows `lacrimosa skill`. Scheduled contacts remain Lacrimosa's after a switch. Full recovery includes the exit montage. Rider accepts a slam press from 0.498921 s up to 1.103289 s, the start and end of the spin montage's `BP_JumpSection` after transformation. Use `skill[window=attack], attack`. The press queues the slam on the original Skill cooldown. The sim anchors the slam to the spin end at 1.300 s.

Timings use rate-one client montage markers. Tomato Devil's missiles settle on the aimed dummy at launch time. Impact pause is omitted because its effect on copied montages and off-field projectiles has not been measured. Missile flight, the exact swap and Rider input frames, and Swallowtail's effect binding still need a playback trace. The other book entries and learning mechanics are outside the modeled selection.

## Passives and awakenings

| Effect | Combat model |
| --- | --- |
| Tomato Banquet | Unlocks at breakthrough 2. A qualifying Discord adds one 400%-ATK packet from a living Lacrimosa, including off field, if the dummy is already Broken when the overlap is detected. Sample that state before Discord's gauge deduction or Daffodil's cap change. [Current kit cross-check](https://gachafans.com/nte/guides/lacrimosa-build-and-teams) |
| Sleep In | Unlocks at breakthrough 4. Five admitted ordinary Normal sections during the live Skill cooldown earn one extra Morning Tomato. Field exit clears partial count. An earned use survives field exit and preserves the original deadline when spent. Expiry clears unused permission. |
| A1 | Nightmare uses its enhanced per-stack talent row. |
| A2 | Entering with Support grants +15% damage for 15 World seconds. |
| A3 | A fifth-stage finish on a living Nightmare target reports unsupported settlement. The amount and pending-tick consumption rule remain unresolved. |
| A4 | Extends the Nightmare expiry interval from 3 s to 6 s. |
| A5 | A Nightmare tick due on a living target reports unsupported MaxHP reduction and healing. See [Nightmare](nightmare-damage-and-duration.md#a5-maxhp-reduction-and-healing-source-chain). |
| A6 | Devilish Gift arms a five-World-second window. A return from an eligible ally can trigger Support and the matching Cycle without the ordinary Cycle payment. Consumption starts a separate five-World-second cooldown. The model also arms on Morning Tomato; its native eligibility remains uncertain. |
| R3 | +1 to Normal, Skill and Burst levels at three owned awakenings. |
| R6 | 20% DEF ignore at six owned awakenings. The installed awakening text and effect curve agree. |

The ordinary Evade cancellation tag for [Baicang's entry](../baicang/action-damage.md) lasts 1.5 s after role-out. Flight and its resonance stamina discounts are outside the combat model.

### Free Support entry

During the A6 window a qualifying return triggers Nova or Scorch and Support once. The free route preserves the outgoing pool even at 100 Cycle. An overlap can trigger Discord. At the five-second deadline or during the internal cooldown, the standard paid route remains available. An empty outgoing pool then gives ordinary entry only.

[Switch checks](../../../../crates/content/src/simulation/tests/support_dispatch.rs) cover the free route, expiry and paid fallback. [Public action checks](../../../../crates/content/src/simulation/tests/lacrimosa_public.rs) distinguish a target already Broken at Discord from one first Broken by the overlap.

## Unknown execution policies

- Normal stages and Burst packet trains use ordered coincident delivery at the selected caller impact. Normal chains reset on another admitted ability, field exit or a gap greater than 2 s. Normal-to-other-input markers and Flavor Variation's stance-specific `JumpSection` branches have unresolved buffer, finish and pending-packet behavior. No Normal, Flavor Variation, or Morning Tomato montage supplies a direct switch opening. Normal and Flavor Variation use completion. Morning Tomato has its own provisional swap coordinate of 548533 µs, initialized from the `Lacrimosa_Skill_001` Jump marker. The coordinate uses the cast clock in either stance and on earned use. Native contact spacing, travel, shatter timing and recipient caps still need playback evidence.
- Both ordinary `GA_Lacrimosa_Evade` directions open `BreakSkill_Skill` at frame zero. The public front dash can use that gate for a ready Skill, which ends the ordinary Evade carrier and its role-out route. Back dodge remains outside source admission.
- `GA_Lacrimosa_PerfectEvade` uses the `Atk` section of `Lacrimosa_PerfectAttack`. Its Melee.1 event at 0.349822 s spawns both hit actors with zero spawn delay. The first is configured for immediate contact and matches the explicit caller's initial impact. The second runs the five-pulse repeat. `PerfectAttackModA` is a separate asset with different continuation markers. The reached attack montage lists Skill and Jump at entry and broad cancellation later, with an additional stance-gated Melee3 jump. Voluntary input before spawn, pending actor ownership after swap, protection expiry and the first direct swap need native execution evidence before full Riposte can use these windows.
- Morning Tomato's native cooldown marker is at 0.119548 s. The sim uses admission-time cooldown, a rate-one Normal gate and completion for other unbound inputs. An eligible early switch preserves the original cast and the scheduled Sleep In finish notification. The Skill projectile's travel and the 0.060 s dilation tied to its contact are outside this timing model. Sleep In's native enable marker is tied to Skill finish. Interruption and pre-marker cancellation behavior remain unresolved. Nightmare already attached to a dummy persists off field. Devilish Gift's copied contacts continuing after switch and the Rider buffer are selected assumptions pending a playback trace.
