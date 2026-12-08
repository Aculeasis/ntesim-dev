# Ready-Ready — Commander Tiger Talisman

`weapon:fork_TigerTally` is an orange Group Three Arc. The item row names it
Ready-Ready, and the refinement rows call its passive Commander Tiger Talisman.

## Progression

`DT_ForkItemData/fork_TigerTally` joins `upgrade_pack_Fork_rank5_1` and
`Breakthrough_pack_fork_TigerTally` through `DT_ForkUpgradeData` and
`DT_ForkBreakthroughData` to `DT_ForkModifyData`. Level 1 starts at 37 base ATK
and 9.60% CRIT Rate. Each stage reaches the following stats at its level cap.

| Stage | Level cap | Level ATK | Stage ATK | Total base ATK | CRIT Rate (`CritBase`) |
|---|---:|---:|---:|---:|---:|
| 0 | 20 | 128 | 0 | 128 | 9.60% |
| 1 | 30 | 176 | 26 | 202 | 12.00% |
| 2 | 40 | 224 | 51 | 275 | 14.40% |
| 3 | 50 | 272 | 77 | 349 | 16.80% |
| 4 | 60 | 320 | 102 | 422 | 19.20% |
| 5 | 70 | 368 | 128 | 496 | 21.60% |
| 6 | 80 | 416 | 154 | 570 | 24.00% |

The six ordered tooltip bindings come from `DT_ForkUpgradeStarDataTable` and
`CT_ForkBuff`. `AtkUp`, `NormalUp` and `Qup` are ratios. `CD`, `CD4` and `CD3`
are seconds. The 20-second `CD2` row has no refinement or reached effect binding.

| Tier | ATK (`AtkUp`) | Basic Attack / Critical Riposte per stack (`NormalUp`) | Stack duration (`CD`) | Pairing window (`CD4`) | Arc Boss damage (`Qup`) | Arc duration (`CD3`) |
|---|---:|---:|---:|---:|---:|---:|
| T1 | 15% | 15% | 15 s | 15 s | 10% | 10 s |
| T2 | 18.75% | 18.75% | 15 s | 15 s | 12.50% | 10 s |
| T3 | 22.50% | 22.50% | 15 s | 15 s | 15% | 10 s |
| T4 | 26.25% | 26.25% | 15 s | 15 s | 17.50% | 10 s |
| T5 | 30% | 30% | 15 s | 15 s | 20% | 10 s |

## Client triggers and simulator behavior

The decoded PC 1.4.0 build 566459 assets are indexed in
`cache/acquisition/client-2026-10-16/bundle-v1/exports.zip`. All five
`Buff_Fork_TigerTally_Lv*` assets add `AtkUp` and use the same event routing.
Redirect Skill real finish applies Left and Ultimate begin applies Right.
`Buff_Fork_TigerTally_Effect` adds damage for `State.Damage.Melee` and
`State.Damage.PerfectEvadeDamage`. It aggregates by source with a cap of two
and `RemoveSingleStackAndRefreshDuration`. Each grant refreshes the 15-second
timer, including at the cap. At expiry one stack drops and a surviving stack
receives a fresh 15 seconds. The simulator uses verified Melee packet tags
and a category A or Z fallback, independently of the initiating input.
Hathor's Branch and AirAttack both carry `State.Damage.Melee`, although
AirAttack has category X. Unclassified packets diagnose when this bonus is reached.

The simulator grants both the associated stack and Left talisman at admitted
Redirect Skill as a fallback for the native real-finish event. Ultimate grants
at admission. A same-side grant resets the 15-second talisman window. An
opposite grant strictly before expiry consumes both talismans and opens Arc.
`Buff_Fork_TigerTally_ready` removes both talismans and grants
`GA_ForkTrigger_TigerTally_ready` on InputID 18. The ready effect inherits the
`Infinite` duration policy of `Buff_Fork_Sub_Base`, so the 15-second pairing
window ends when the pair forms and readiness persists until use. The pairing
rule comes from the tooltip and the talisman effects. The decoded bundle
does not expose the native cue implementation that creates the ready effect.

Use the explicit `hathor arc` input after the pair. The ready ability applies
`Buff_Fork_TigerTally_BossUp`, blocks its own activation while that effect lives
and references the one-second `CoolDwonCurveTable/GA_AbyssCard_CD_share` cooldown.
`Con_TigerTally_ReadySkill` rejects new talismans while ready, and BossUp's finish
removes the ready effect. The simulator therefore resumes talisman grants
after BossUp expires at ten world seconds. The ability also references the
three-second `CoolDownBreak` row for cancellation. The simulator models a
committed Arc input and its effect without a separate cancellation interval.

`Cau_Fork_TigerTally_Atk` scales from wearer base ATK. BossUp adds to
`DamageUpGeneralBase` under `Con_IsBoss`, which checks native Boss identity.
The simulator reads the delivered packet's target `boss=true` classification.
Both damage bonuses add in `M_bonus`. For T1 against a Boss and an independent
25% damage bonus, two live stacks and Arc give `1.25 + .30 + .10 = 1.65`.
The corresponding non-Boss multiplier is `1.55`, so the ratio is `33/31`.
Native Boss identity and character-specific Critical Riposte admission remain
separate from this equipment behavior.

The [continuing Hathor rotation](../../../../examples/tiger-tally-cycles.nte)
uses real connected-packet energy and two explicit Arc inputs. It probes Arc
expiry and the last stack's expiry on exact Normal contact times. The owner
checks cover both talisman orders, the strict pairing boundary, intermediate
stack expiry, the active Arc lockout and all five Boss damage refinements.
