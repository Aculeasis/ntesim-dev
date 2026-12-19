# Ready-Ready — Commander Tiger Talisman

`weapon:fork_TigerTally` is an orange Group Three Arc. The item row names it
Ready-Ready, and the refinement rows call its passive Commander Tiger Talisman.

## Simulator behavior

Redirect Skill grants a damage stack and the Left talisman. Ultimate grants a stack and the Right talisman. Both grants occur on admission. For Redirect Skill this approximates the native finish event. A same-side grant resets the 15-second talisman window. An
opposite grant strictly before expiry consumes both talismans and opens Arc.
`Buff_Fork_TigerTally_ready` removes both talismans and grants
`GA_ForkTrigger_TigerTally_ready` on InputID 18. The ready effect inherits the
`Infinite` duration policy of `Buff_Fork_Sub_Base`, so the 15-second pairing
window ends when the pair forms and readiness persists until use. The wearer becomes ready as soon as both talismans are active.

Use the explicit `hathor arc` input after the pair. The ready ability applies
`Buff_Fork_TigerTally_BossUp`, blocks its own activation while that effect lives
and references the one-second `CoolDwonCurveTable/GA_AbyssCard_CD_share` cooldown.
`Con_TigerTally_ReadySkill` rejects new talismans while ready, and BossUp's finish
removes the ready effect. The simulator therefore resumes talisman grants
after BossUp expires at ten world seconds. The ability also references the
three-second `CoolDownBreak` row for cancellation. The simulator models a
committed Arc input and its effect without a separate cancellation interval.

## Open questions

`Buff_Fork_TigerTally_Effect` contains a
`SingleTimeGEComponent` alongside `RemoveSingleStackAndRefreshDuration`.
The English and Chinese `ST_Buffdes` entry
`Buff_Fork_TigerTally_Effect_des` specifies independent stack lifetimes.
The component's native effect on the expiration policy remains unresolved.
For grants at 0 and 1 seconds, independent stacks would expire at 15 and
16 seconds. The simulator's shared timer expires them at 16 and 31 seconds.
A live hit between 15 and 16 seconds would distinguish these cases.

## Refinement scaling

The six ordered tooltip bindings come from `DT_ForkUpgradeStarDataTable` and
`CT_ForkBuff`. `AtkUp`, `NormalUp` and `Qup` are ratios. `CD`, `CD4` and `CD3`
are seconds. The 20-second `CD2` row has no refinement or reached effect binding.

See [refinement parameters](../../shared/weapon-refinement-values.md) for the tier values.

## Client evidence

All five
`Buff_Fork_TigerTally_Lv*` assets add `AtkUp` and use the same event routing.
Redirect Skill real finish applies Left and Ultimate begin applies Right.
`Buff_Fork_TigerTally_Effect` adds damage for `State.Damage.Melee` and
`State.Damage.PerfectEvadeDamage`. It aggregates by source with a cap of two
and `RemoveSingleStackAndRefreshDuration`. The simulator refreshes the
15-second timer on each grant, including at the cap. At expiry one stack
drops and a surviving stack receives a fresh 15 seconds. The simulator uses verified Melee packet tags
and a category A or Z fallback, independently of the initiating input.
Hathor's Branch and AirAttack both carry `State.Damage.Melee`, although
AirAttack has category X. [Xiaozhen's off-field hit](../oraora/passive.md#xiaozhens-off-field-hit)
has category A but lacks both tags. Unclassified packets diagnose when this bonus is reached.

`Cau_Fork_TigerTally_Atk` scales from wearer base ATK. BossUp adds to
`DamageUpGeneralBase` under `Con_IsBoss`, which checks native Boss identity.
The simulator reads the delivered packet's target `boss=true` classification.
Both damage bonuses add in `M_bonus`. For T1 against a Boss and an independent
25% damage bonus, two live stacks and Arc give `1.25 + .30 + .10 = 1.65`.
The corresponding non-Boss multiplier is `1.55`, so the ratio is `33/31`.
Native Boss identity and character-specific Critical Riposte admission remain
separate from this equipment behavior.

## Checks and calculations

The [continuing Hathor rotation](../../../../examples/tiger-tally-cycles.nte)
uses real connected-packet energy and two explicit Arc inputs. It probes Arc
expiry and the last stack's expiry on exact Normal contact times.
