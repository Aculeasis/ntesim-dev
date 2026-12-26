# Fadia

`character:1039` · Psyche · Lilith and damage sharing

[Damage](#damage-and-resources) · [Timing](#action-timing) · [Effects](#destructive-threshold-and-lilith) · [Limits](#model-limits)

The native build binds `fadia.full_kit_v1` for `character:1039`, including off-field party effects. Packet coefficients and resource values come from the installed client's `DT_SkillDamageData`. The two breakthrough passives, awakening nodes and resonance bonuses are separate from the innate All Eyes on Me mechanic.

## Damage and resources

Direct packets use the [primary-first box limit](../../shared/dummy-targets.md#recipient-caps). Destructive Experience selects marks separately.

Energy and Esper Cycle accrue once per connected packet with positive HP loss. Break accrues on each eligible target with a Break bar. [Typed packet rows](../../../../crates/data/src/native_damage/fadia.rs) contain all talent levels. [Energy and gauges](../../shared/energy-and-gauges.md) describes carry, efficiency and distribution.

| Action | Packets |
| --- | ---: |
| Five Basic inputs | 8 |
| Plunge | 1 |
| Critical Riposte | 1 |
| Qualified Support | 1 |
| Existence | 3 |
| Agony to Euphoria | 6 |
| Five Lilith follow-ups | 13 |
| Destructive Experience | per transfer |

Ultimate costs 120 Energy and starts a 20 s cooldown at commitment. Existence starts a 16 s cooldown at its montage notify (0.198376 s). An explicit interruption before that notify, including [an early Ultimate](../../shared/action-timing.md#protection-and-deliberate-interruption), starts a 3 s cooldown. Support uses the shared qualifying switch at 100 Esper Cycle. Skill's `Cau_Fadia039SkillAddCharge` reads `FadiaESkillAddEnergy = 0` for its separate Cycle callback.

Existence scales from live MaxHP and deals Psyche damage. Ultimate and Lilith hits also use live MaxHP, but deal Mental damage, using Mental RES and bypassing DEF. They use ordinary critical hits and eligible damage bonuses. Plunge takes one explicit landing and a height bonus in [0, 1].

## Action timing

October montage gates advance Basic at 590396, 849392, 982877 and 756600 µs, and Lilith at 275209, 528804, 715339 and 1031741 µs, plus reached contact pause. Form expiry and terminal stages use completion. The native Lilith prefix delay remains unresolved.

Exact montage coordinates, recovery and hitpause are in the [main timing profile](../../../../crates/content/src/characters/fadia/clock/profile.rs) and the [Plunge, Riposte and Support bindings](../../../../crates/content/src/characters/fadia/secondary.rs). Ordinary Basic resumes its chain within the modeled 2 s idle window after recovery. Contact hitpause delays the owner's pending notifies and input windows. A later pause leaves already delivered events intact.

The grounded Basic and Lilith sections supply their own Jump and Skill gates through `BP_CanBreakSkill`. Existence requests its mark at a [separate notify](../../../../crates/content/src/characters/fadia/clock.rs) after the final strike and can Jump after both. Plunge uses separate Jump and ordinary ability gates, both measured from landing. Voluntary input cancels remove pending montage requests. Existence's committed cooldown and applied World-clock marks survive field exit.

The [directional Dodge profiles](../../../../crates/content/src/characters/fadia/clock/controls.rs) distinguish Jump, Skill and general ability gates. Ordinary Dodge allows Skill immediately. Critical back Dodge allows Jump immediately, and either Critical Dodge arms one Riposte. Skill or Jump can cancel Riposte from the start of `Fadia_PerfectEvadeAtk`, before its damage request. The directional Dodge sections offer dedicated Normal and Riposte transitions, and Riposte can queue `Melee1`. These section changes serialize both a frame predicate and a trigger delay. Their exact interaction remains open, so the model uses ordinary recovery for those transitions.

`GA_Fadia_QTE` selects `Fadia_QTE` and inherits `StartLimitChangePlayer` for `QTE` from `GA_QTEBase`. The retained October and installed Global PC exports put `BP_CantChangePlayerNS` release at 1.433797 s, after the 1.396777 s `Common.EndAbilitySkill` event and before the 1.476672 s ordinary input gate. Direct swap uses the switch release projected through the Action clock. A connected Support adds one 0.250 s pause regardless of recipient count, giving a 1.683797 s switch deadline before any shared switch restrictions. The Support packet has already settled by that boundary. The installed export's exact hotfix is unknown.

Direct switches from Basic, Lilith, Dodge, Riposte and Plunge use ordinary recovery as a fallback. Existence follows the [shared Skill switch rule](../../shared/action-timing.md#redirect-skill-swaps). Native direct swap admission remains unresolved.

### Relative combat timer binding

`Fadia_UltraSkill` Common.EndAbilitySkill at 4.417366 montage seconds is the selected [cinematic release](../../shared/clocks-and-action-timing.md). Its switch-specific `BP_CantChangePlayerNS` interval ends at 4.400132 s. The later cinematic release governs live and source replay inputs. Native wall-clock pause and form duration require live measurement.

## Destructive Threshold and Lilith

`DT_GlobalCommonData.FadiaQLimitHp` gives 705 / 2,340 / 4,596 / 6,852 / 8,544 at character levels 1 / 20 / 40 / 60 / 80. Actual combat HP loss crossing from below the threshold to at least the threshold fills Fadia's Ultimate Energy to 120 and preserves fractional carry. Healing below it allows another crossing.

The Ultimate ability graph uses missing HP **strictly greater** than the threshold for enhancement, although the client description includes equality. The simulator follows the graph and samples the branch before self-healing. Activation heals once for 15% MaxHP or 30% if enhanced. A4 raises these to 30% and 60%. Enhanced initial Ultimate and Lilith packets gain +30 percentage points of general damage bonus.

Lilith changes Basic inputs into five ordered stages with 1 / 2 / 3 / 6 / 1 packets. `Buff_Fadia_GiveUltraMelee` uses `Cau_Fadia_ChangeDuration`, which selects `DT_FadiaEffectFigure.FadiaUltraSkillDur` (5 s) when `IsOnlyStandalone` or `IsHybridMode` is true. The model uses this branch and freezes its World timer during the Ultimate cinematic. The other branch reads `FadiaUltraSkillDur_ol` (9.42 s). The fifth commitment, qualifying form-exit action, field exit or death removes permission. A stage committed before expiry keeps its captured damage and crit eligibility for its remaining packets.

## Sharing and Destructive Experience

### Incoming damage immunity

The [simulator ignores these client immunity windows](../../shared/incoming-damage-harness.md#scope-of-scripted-hits).

The client property `State.Property.ImmuneDamage` can affect both the original hit and redirected damage. Scripted damage still splits and settles against each recipient’s shields and HP.

- `GA_Fadia_Evade` and `GA_Fadia_PerfectEvade` use the shared [Dodge windows](../../shared/incoming-damage-harness.md#immunity-and-field-exit). Neither `EndAbilityRemoveGEs` list clears these effects, so Jump and Skill preserve the timers.
- At the start of `Fadia_PerfectEvadeAtk`, `Event.Montage.Player.Melee.2` applies `Buff_ExtremeEvade_Property_Long` to Fadia. The grant lasts up to 1 World second. Cancellation or `Common.EndAbilitySkill` at 0.954909 montage seconds removes it earlier. A connected Riposte adds 0.300 × (1 − 0.01) = 0.297 s to the notify deadline, so the 1 s cap wins. The model uses the section start for the opening notify and the component's explicit end tag for removal. The earlier `BP_TriggerEndAbilityEffect` at 0.874800 s has no confirmed removal binding.
- `GA_Fadia_UltraSkill` applies `Buff_UltraSkill_ImmuneDamage` with infinite duration. The ability component removes it on cancellation or at the 4.417366 s cinematic release. Lilith follow-ups have no separate grant.

`GA_Fadia_QTE.ActivatedRemoveGEs` conflicts with the inherited `GA_QTEBase` grant. The activation order is unknown. A surviving grant would end at 1.396777 montage seconds (1.646777 s with contact).

### Sharing and mark settlement

All Eyes on Me intercepts 50% of a teammate's incoming damage while a living Fadia is above 1 HP. A1 raises this to 75%. Sharing occurs after the original target's mitigation and before each recipient's shields. Fadia has a 1 HP floor while another ally lives. At 1 HP, her own incoming hits instead distribute the same share pool evenly among surviving allies in the model. Redirected shares settle once.

After Existence's third hit, its mark notify selects the living target with the highest effective MaxHP. A6 marks up to ten in descending MaxHP order, with target index breaking ties. Each mark lasts 15 World seconds and snapshots a separate capacity of 8% of Fadia's MaxHP. An actual HP loss `d` on Fadia deals up to `3 × d` to each marked target, clipped to remaining capacity and target HP. The transfer settles as fixed HP loss with Skill attribution. It bypasses crit and ordinary damage multipliers.

A2 uses `6 × d`, a 25% capacity and a single payout of unused capacity on eligible removal. The model pays it on expiry, replacement or living-source combat exit. Marks survive field switches. Death stops future transfers. Player MaxHP clamps produce no combat HP-loss event.

## Passives, awakenings and resonance

| Unlock | Simulated effect |
| --- | --- |
| Breakthrough 2 · Furnace of Guilt | Capped structural MaxHP extraction at Nova end, described below. |
| Breakthrough 4 · Denial and Plunder | +10% MaxHP to the party, including Fadia. |
| A1 · A2 | Stronger incoming share and stronger mark transfer, respectively. |
| A3 | +30% to Fadia's base MaxHP in combat. |
| A4 · A5 | Stronger Ultimate heal and +50 percentage points of Crit Rate during Lilith, respectively. A5 applies to Fadia's crit-eligible damage, including weapon attacks. |
| A6 | Up to ten independent marks. |
| Resonance 3 | +1 to Basic, Skill and Ultimate talents, including their dependent attacks. Support retains its own level. |
| Resonance 6 · The Unified Saint | +10% MaxHP to the party. It adds to Breakthrough 4 for +20% with both unlocked. |

The two MaxHP bonuses add to each recipient's HP% zone and remain active with Fadia off field. Increasing the cap leaves current HP unchanged. Combat teardown removes the bonuses and clamps HP.

Some guides repeat the English client's +10% ATK translation error for R6. The Chinese client text gives +10% MaxHP, and `Buff_Fadia039_LevelExtra` uses `HPMaxUp` with `FadiaHpUpLvExtra = 0.10`. [Example English guide](https://www.neverness.app/characters/fadia#awakening).

### Nova MaxHP extraction

When the [last Nova expires naturally](../../shared/cycles-and-break.md) on a living enemy, the model grants each party member flat MaxHP of 10% of Fadia's combat base MaxHP, including A3. Each accepted grant `a` lowers the target's MaxHP by `20 × a` once. Each party member's cumulative gain from this Fadia is capped at 50% of her combat base MaxHP. The target's 1 MaxHP floor can reduce the grant proportionally.

This changes stat caps and may clamp the target's current HP. It creates no ordinary damage or healing packet. The modeled ledger survives Fadia's defeat and rolls back on combat exit. The ratio and cap interpretation uses the client extraction curves and the end-trigger description. Native cap aggregation, target limits and extraction behavior on refresh or dispel remain unmeasured.

## Model limits

- Reverse sharing at 1 HP uses the ordinary share ratio over living allies. The native reverse ratio, rounding and per-recipient split remain unverified.
- Transfer capacity capture, rounding and removal ordering follow the fixed-HP settlement model above. The model credits the transfer to Skill without consuming [Xiaozhen's mark](../linko/action-damage.md) as a new Redirect Skill hit. The native transfer executor, mark interaction and exceptional removal cases remain unmeasured.
- Conditional early cancel on Lilith expiry and entry/approach attack variants are outside the current timing profile. Their admission conditions remain open.
