# Raging Flames

`DT_ForkItemData` identifies `weapon:fork_wushoutieyu` as an orange
Group Three Arc with an empty `ExclusiveCharacterIDArray`. The list’s native semantics remain unverified.

## Simulator behavior

The wearer gains Lakshana DMG, a 10-second Redirect Skill and Ultimate bonus after Ultimate, and up to two Redirect Skill stacks in that window. All three bonuses add in the ordinary damage zone. An admitted wearer
Ultimate opens the window before same-time hits. Another Ultimate during the
window preserves its original expiry and Skill stacks. Switching preserves the
window, and exact expiry removes both effects before same-time damage. The
simulator adds a Skill stack at successful Redirect Skill admission as a
fallback for wearers without a wired native finish event. Native finish
timing and ordering still need owner bindings.

Delivered packet eligibility uses Skill and Ultimate tags where bound and
native E/Q categories as a fallback. Linko's charged Branch asset
`GE_Player_Radio072_Branch_Damage` supplies `State.Damage.Skill` despite
category A. The A4 field pulse carries `State.Damage.Skill.LinkoBreakMark` and
`State.Damage.UltraSkill`. The current model treats it as an Ultimate packet
under the selected tag policy.

## Open questions

The effect of overlapping tag requirements remains unverified.

## Refinement scaling

**Headless Rider**

> Increases Lakshana DMG by `{3}`. Increases the wearer's Redirect Skill and Ultimate DMG by `{0}` for `{1}`s after casting Ultimate. Increases the wearer’s Redirect Skill DMG by `{2}` per cast while active, up to 2 stacks.

See [refinement parameters](../../shared/weapon-refinement-values.md) for the tier values.

## Client evidence

In the PC 1.4.0 build 566459 export, `Buff_Fork_wushoutieyu_Lv1..5` adds
`DamageUpLakshanaBase` and applies `Buff_Fork_wushoutieyu_Effect` to the
wearer on `BUFF_EVENT_Q_SKILL_BEGIN`. This ten-second effect has a one-stack
limit per source and `NeverRefresh` duration policy. It adds
`DamageUpGeneralBase` under the `State.Damage.Skill` and
`State.Damage.UltraSkill` requirements. Its
`BUFF_EVENT_SKILL_REALFINISH` handler adds the two-stack Skill-only effect
`Buff_Fork_wushoutieyu_Effect_AtkUp`, which the main effect removes when it
ends. The three calculation assets select the respective damage curve by the
wearer's installed rank buff.

## Checks and calculations

The [continuing shared script](../../../../examples/raging-flames-redirect-cycles.nte)
funds two Bursts from zero with Hathor's Normal chains and retains 200 spent
energy. Two actual zero-hold taps per period grant Power; its pool carries into
the next period. The selected hybrid Burst binds its post-recovery Emergency
window and snapshots Power 4 then 6, giving 60% then 90% of base ATK. Two completed
Cyclone inputs each start their first stage (seven contacts), costing one Power
each and building the first and second weapon stacks.

Twenty-eight native Skill contacts check the endpoint refinements, wearer
scope and the additive zone. With 1,000 base/static ATK and authored 25%
general damage, each level-one Cyclone contact uses 1,600 ATK in the first
period and 1,900 in the second. Its exact damage is
`ATK * 0.429 * (1.25 + Lakshana + window + n * stack)` with one or two active
stacks. A passive-free control uses the same ATK snapshots and timestamps.
Hathor's Normal packets receive only the permanent Lakshana bonus. Mint
receives no weapon bonus. Power grants 8, spends 4 and retains 4. Both windows
expire off field.
