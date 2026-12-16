# Linko

`character:1072` · Anima · Synced Strikes and Oversync

[Actions and timing](#inputs-and-timing) · [Effects](#resources-and-progression) · [Limits](#modeling-limits)

Linko owns Synced Strike damage, including attacks performed by allies during
Full-Frequency Pulse and Oversync. These attacks use her live stats and
Spectral Cross talent. The chosen ally supplies the damage element. Xiaozhen
uses Anima. All Synced Strikes count as follow-up damage.

## Inputs and timing

- `linko skill[sync="sakiri"]` selects one teammate. `sync="xiaozhen"`
  selects the companion. Omission selects the first teammate in roster order,
  with Xiaozhen replacing empty or defeated selections. Four rockets
  release at 0.130542, 0.281632, 0.488676 and 0.783425 s. The battle timer
  pauses at selection. The simulator opens selection at the fourth rocket
  release and supplies the choice immediately. Xiaozhen's three strikes and
  finisher use native montage timestamps. An ally strike uses 0.817401 s to impact and 1.002216 s
  to release the pause, using Linko's own Synced Strike montage as a proxy.
  The remaining recovery advances the battle timer. A connected Xiaozhen
  finisher adds 0.1485 s to both the selected release and recovery deadlines.
  During [Hotori's playback](../hotori/time-stop-resource-and-cooldown.md),
  selection spends live Modulation and the strikes follow the replayed
  barrage within Time Stop. Playback adds no selection pause or input lock.
- `linko burst[sync="sakiri,zero,nanally"]` calls up to three distinct
  teammates in the given order. Omission uses team order. An empty list or a
  solo team goes from the opening directly into the finisher. Each ally strike
  and its field pulses settle before the next selection. Six Anima waves and a
  last explosion each hit up to ten living dummies. The explosion gains 4 percentage
  points of damage bonus per target debuff, capped at five.
- While Resonance Field lasts, allied Support damage keeps its original owner
  and talent and gains the Synced Strike and follow-up effects. Each Support
  activation can trigger a field pulse. Awake 4 adds a separate pulse
  that can consume a mark. A selected Baicang strike generates one Silence through his normal Power Word rules.
- Five Normal sections use their montage release times. Held Normal uses
  Spectral Smack. A successful Critical Dodge arms the four-hit Ghosthand
  Counter. An authored Jump and plunge select an area landing hit with the
  declared height bonus.
- Modulation is shown at `.linko.res.modulation` and caps at 100. Normal hits,
  Critical Riposte and consuming a mark build it. Full-Frequency Pulse spends
  the full pool and applies +150% DMG Bonus plus 0.4 percentage points per
  point. Xiaozhen gains another 25 percentage points for each unavailable or
  empty teammate slot.
- Spectral Rush starts after 8 battle seconds off field, or 6 with Awake 1.
  Xiaozhen hits one living dummy and places a 10-second mark. A Redirect Skill
  hit consumes the mark and calls Linko's Anima Synced Strike. Linko consumes
  her own marks through Xiaozhen. Re-entry stops the cadence. Defeat clears the
  mark, cadence and Linko's Oversync permission. The [six-selection team damage bonus](../../../../crates/content/src/characters/linko/skill.rs) keeps its original expiry even after `.linko.oversync.active` becomes false on defeat.

### Damage requests and field triggers

Linko uses the [primary-first box limit](../../shared/dummy-targets.md#recipient-caps). This covers Normal, Branch, landing, Riposte, rockets, Xiaozhen's throw, Support, the finisher sequence and both field pulses. Two Support targets share 5.2 Charge. All four throw hits can apply Precision Tuning. Only the finisher requests a pulse.

| Synced Strike path | Recipients and evidence |
| --- | --- |
| Mark consumption | `GA_Radio072_QTE_BackToLTE` uses `DamageRange_Female_QTE` (10). |
| On-field `FrontToLTE` | The trigger actor uses `DamageRange_Radio072_LTE_Xiaozhen1.UseEventDataTarget` and a single-target alternative. Borrowed animations use the aimed target as a proxy. |
| Off-field Rush | One victim. `GA_Radio072_Pas2_BuffVersion` displays up to 25 candidates before `GC_Xiaozhen_MarkNew` checks for an existing mark. Neither this display nor the AI sphere in `GA_xiaozhen_Skill1` establishes multiple simultaneous marks. |

After the cooldown check, Linko requests the base pulse, starts the cooldown, then checks A4 for an additional pulse. Each pulse uses its own Ultimate-level GA. The 0.6 s cooldown runs in real time (`State.Common.IgnoreTimePause`). It blocks an immediate pulse from a mark broken by the second pulse, but allows both selections 1.002216 s apart during a battle pause.

### State across switches

[Resonance Field](../../../../crates/content/src/characters/linko/parameters.rs) lasts 8 World seconds, or 13 at six awakenings. `.linko.mods.oversync` reports time remaining and `.linko.oversync.active` clears at expiry. `.linko.xiaozhen.active` tracks Spectral Rush, which starts on field exit only.

In the [two-cycle example](../../../../crates/content/src/simulation/tests/source_queries.rs), A1+A3 Linko selects Mint for Skill and Burst, then switches to her. Six seconds later Mint's Skill consumes the mark. Linko returns with 34 Modulation to spend on Skill. Xiaozhen has no separate energy pool.

### Relative combat timer binding

Oversync pauses battle time from activation. Its opening montage allows
SubUltraSkill at 2.800 s. The final montage hits at 1.528235–2.107317 s and
2.354017 s, releases the pause at 2.566559 s, and permits the next action at
2.602380 s. These final coordinates are relative to the start of the final
montage. Each ally adds a paused 1.002216 s segment, using Linko's Synced
Strike montage as a timing proxy. Solo Oversync skips those segments.

### Follow-up and direct switch windows

The December 2 exports bind `GA_Radio072_Melee` to
`char_radio_skill_meleeN_Montage` without a build ID. The table gives montage
seconds. Normal transitions add the configured frame delay at 60 fps to
`BP_JumpSection` progress.

| Grounded action | Next Normal | Jump | Redirect | Burst |
| --- | ---: | ---: | ---: | ---: |
| Normal 1 | 0.332579 | 0.231121 | 1.017394 | 1.017394 |
| Normal 2 | 0.682873 | 0.166090 | 0.934875 | 0.934875 |
| Normal 3 | 0.350593 | 0.168689 | 1.018190 | 1.018190 |
| Normal 4 | 1.580369 | 0.135418 | 1.497751 | 2.400811 |
| Normal 5 | Ordinary completion | 0.591212 | 0.754457 | 0.754457 |

The separate Normal 4 Redirect notify uses `BreakSkill_Skill`. Its broader
`AnySkill` window opens later. Connected final hits in Normals 1, 3, 4 and 5
project later gates through their configured caster pauses. Authored input
delay runs after the resolved gate. The current model predicts the first
accepted press and preserves readiness checks at admission. It retains the
existing chain reset policy while native input-cache expiration and the
distance-based `MeleePre` selector remain unbound.
Normal 4's source completion fallback also reaches its tap Normal gate,
so an observation between the stages can still precede the fifth tap.

`char_radio_skill_branch_Montage` opens Jump at 0.398500 s after authored
release. This is after the damage notify and before the delayed caster pause.
The distinct held opener and the transition from a grounded stage into a new
hold keep the completion fallback. Plunge uses its authored airtime and
the selected landing montage's 0.247857 s Jump/AnySkill gate.

`GA_Radio072_Skill` plays `char_radio_skill_skill1_1_Montage_New`, whose Jump
window opens at 0.178339 s. This permits retirement after the first rocket.
An admitted Jump preserves the first modeled release, retires future
montage requests and prevents the scripted selection at the fourth release.
Its cooldown stays committed. Normal 2 and 4 also lose any unissued hits
when a legal Jump replaces their montage. In-flight rocket travel and the
client's own selection instant remain unresolved.

`GA_Radio072_PerfectEvade` plays the Riposte `Atk` section. Its start
separately opens Jump and Redirect before any damage request. These voluntary
inputs retire remaining Riposte requests. Each connected early hit adds
0.060 × (1 − 0.05) = 0.057 s once through
`GE_Player_Radio072_PerfectEvadeAttack_Damage.HitPauseData`. With all hits
connected the requests occur at 0.165839, 0.311858, 0.614775 and 1.271274 s.
The last GE supplies a 0.3 s duration with no resolved attack rate in
`GE_Radio_DamageBase` or `GE_DamageBase`. Recovery retains the fallback of
1.333560 s plus the earlier delays. The separate late `Melee1` transition
remains outside the modeled follow-up.
The front/back Critical Dodge acquisitions differ in section timing. The
simulation retains generic Dodge recovery and requires explicit successful
Critical Dodge for its Riposte input. Plain `Appear` and parry appearance
sections have separate selectors. Unqualified entry currently changes field
ownership directly and does not play those sections.

`GA_Radio072_QTE` uses `char_radio_skill_qte_Montage`. Its direct switch
restriction ends at 1.015911 s while the ordinary input gate opens at
1.044023 s. A connected hit at 0.817401 s delays both by 0.120000 s once.
The alternate `...qte_Montage1` belongs to `GA_Radio072_QTE_BackToLTE` and is
the separate native selection path. Its switch marker does not apply to
the qualified incoming Support. The ally selection in the simulator still
uses the modeled proxy timing described above.

Oversync's opening permits only its SubUltraSkill continuation at 2.800 s
and carries a switch prohibition. The finisher's prohibition notify ends
at 2.509208 s, but `Buff_Player_Radio072_SubUltalSkill_Limit` maintains
`CantChangePlayer` through the 2.566559 s cinematic release. Direct swap
uses that release after the scripted selections. A connected explosion
adds one 0.280000 s delay to the release and the ordinary gate, even with
multiple living targets hit. The switch cooldown on World time and the
incoming Support qualification apply separately. Oversync's field and
Xiaozhen's off-field cadence retain their owner and World deadlines.

Direct switches after grounded or held Normal, landing, Dodge, Riposte
and the Skill variants retain their completion fallback. The reached assets
provide no independent earliest direct switch for those modeled paths. Linko's Skill variants retain these rules under the shared provisional policy because they have distinct time-stop and interruption transitions.
The simulation retains its existing defeat handling and does not expose
a separate forced interruption for Linko.

### Incoming damage

The [simulator ignores these client immunity windows](../../shared/incoming-damage-harness.md#scope-of-scripted-hits).

`GA_Radio072_Evade` and `GA_Radio072_PerfectEvade` use the shared [Dodge windows](../../shared/incoming-damage-harness.md#immunity-and-field-exit). Riposte adds `Buff_ExtremeEvade_Property_Long` on `Melee.2` at `Atk` entry. Retiring the attack removes it.

`GA_Radio072_QTE` inherits `GA_QTEBase` immunity until `Common.EndAbilitySkill` at 1.002216 s (1.122216 s with contact). The same event ends `Skill_Throw_XiaoZhen` and `SubUltraSkill` immunity at cinematic release, including contact delays. Continuous protection from `UltraSkill` through the final release across ally handoffs remains unconfirmed. The Skill barrage grants none. Selected ally protection remains unknown.

## Resources and progression

Full-Frequency Pulse has a 12 s cooldown. Oversync costs 100 Ultimate Energy
and has a 20 s cooldown. Positive ordinary hits use the client's exact
`ChargeAdd`, `HeterochromeAdd` and `UnbalValue`. Area attacks apply Break
per target, with one opportunity for their Charge and Cycle.

| Full hit sequence | Raw Charge | Cycle | Break |
| --- | ---: | ---: | ---: |
| Five Normal stages | 21.602 | 35.903 | 4.301 |
| Held Normal | 5.000 | 8.300 | 1.000 |
| Plunge | 2.800 | 4.600 | 0.600 |
| Critical Riposte | 6.600 | 11.001 | 2.500 |
| Skill barrage | 8.400 | 14.099 | 1.700 |
| Spectral Cross | 5.200 | 0 | 2.500 |
| Standard ally Synced Strike | 0 | 0 | 2.500 |

An ambush mark gives 15 Cycle when consumed. Awake 6 can add Charge to a
selected ally's Synced Strike. Oversync's finishing sequence applies 1.425
Break per dummy. The regular pulse adds 0.074 Break. Awake 4 adds 1.500
more, for 1.574 Break and 73.5% + 100% = 173.5% ATK at Ultimate level 1.

`Player_072_radio.LinkoLogicObj.LinkoSyncFrequencyMaps` gives 16 Modulation for four Riposte hits, 34 per mark and `3.6399 + 2 × 1.2485 + 2.967 + 0.9788 + 2.1886 + 5 × 1.0187 + 2.525 + 5.433 = 25.3228` per Normal chain. English and Chinese `Linko_power_melee_num` display 25. The model credits each connected request once across targets and spends at selection. `LinkoSkill_DamageUp` gives `1.5 + 0.004 × 25.3228 = 160.12912%` before teammate and awakening effects. Native rounding and `Clean` timing remain uncertain.

`DT_CharacterAbilityConfig/1072/PassiveAbilityList[1]` uses [stages 2 and 4](../../shared/character-progression.md#character-passives) (caps 40/60, implicit levels 31/51). `DT_CharacterAbilityEffectConfig` maps them to `Buff_Radio072_Passive1` and `Buff_Radio072_Passive3` (`Con_1072_Pas3`). Spectral Rush requires neither.

| Effect | Modeled combat behavior |
| --- | --- |
| Weakness Radar | Hexed follow-up base increases from 20% to 30%. Follow-up attacks gain 10% damage bonus against Hexed targets. |
| Precision Tuning | A Synced Strike reduces the struck target's RES to the strike element by 8% for 12 battle seconds. Same-element applications refresh and different elements coexist. |
| Awake 1–3 | Spectral Rush interval falls to 6 s. Oversync's final explosion uses the 130% coefficient row at Awake 2. Oversync resets Skill cooldown at Awake 3. |
| Awake 4–6 | Awake 4 adds a second field pulse that can consume a mark. Awake 5 triggers the matching Esper Cycle with a Skill selection, or adds 50% damage bonus if the pair has no Cycle. Awake 6 gives Synced Strikes 25 percentage points of CRIT Rate and enables ally strike Charge. |
| Resonance at 3 and 6 | Three selections add 20% ATK and one level to Skill, Burst and Support. Six extend the field by 5 battle seconds and give the team 30% Anima and Incantation DMG during it. |

### Recovered Hexed extension inputs

`DT_ReactionExtendDataTable/1072` gives `ExtraDamageRatio`
0.10 and `ExtraFuWenDamageRatio` 0. Its description and both languages'
`GA_Linko_Passive_1_des` specify a 30% Hexed base and 10% follow-up bonus.
The historical 0.13 `LingZhou` packet is absent from that client's
`DT_SkillDamageData`. The simulator uses the shared Hexed calculation.

## Modeling limits

- Awake 6 uses the selected ally's primary Support Charge row. The client's exact mutation
  and Charge fanout for the copied strike are unverified.
- Per-ally animation lengths remain unverified. Manual Overdrive expiry and
  delayed detonation are unmodeled. The scripted sequence always uses the
  immediate finisher. Projectile travel, held-opener interruption and mark
  propagation on death remain unbound.
- Character-specific effects of other borrowed attacks remain unbound.

Sources include the installed client's `DT_SkillDamageData`,
`CoolDwonCurveTable`, `DT_LinkoEffectFigure`, `1072AwakenEffect`,
and the Radio Skill and Ultimate montages. See the [official combat
showcase](https://www.bilibili.com/video/BV1UU4C6kEam/), the [recorded Baicang
rotation](https://www.reddit.com/r/NevernessToEverness/comments/1wvkypn/baicang_linko_test_42s_d6_serenetti/)
and the [packet and source tests](../../../../crates/content/src/simulation/tests/linko_actions.rs).
