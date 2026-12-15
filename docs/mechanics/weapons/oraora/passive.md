# Oraora!

`weapon:fork_oulaquantao` is a Purple group-three Arc.

## Simulator behavior

Each connected Melee packet can grant the wearer one stack after damage.
All targets share one 0.3-second cooldown per wearer. The same packet rule
determines whether existing stacks boost the damage and whether the hit
can start the cooldown. The simulator falls back to native category A
where the asset tags are unknown.

Swapping preserves stacks and cooldown, including off-field grants. Already
queued equal-time hits use the pre-callback count. Each stack expires after
ten world seconds, before equal-time damage. At ten stacks an eligible
attempt starts the cooldown without moving the deadlines.

## Open questions

The cooldown carries `State.Common.IgnoreTimePause`. Its native relationship
to cinematics and Time Stop remains unverified, so the simulator uses the
[world clock](../../shared/clocks-and-action-timing.md) for this cooldown.
Server dispatch, off-field delivery and stack replacement at cap still need
live confirmation.

## Refinement scaling

**Ora Puncher**

> Increases the wearer's Basic Attack DMG by `{1}` for `{0}`s after each Basic Attack, up to 10 stacks. Each stack's duration is calculated independently, and is not reset when new stacks are gained.

| Rank | buff_wujinjieti_CD | buff_wujinjieti_Up |
| --- | --- | --- |
| T1 | 10.00 | 2.00% |
| T2 | 10.00 | 2.40% |
| T3 | 10.00 | 2.80% |
| T4 | 10.00 | 3.20% |
| T5 | 10.00 | 3.60% |

## Base stats and scaling

`DT_ForkUpgradeData` binds levels 1–80 to the `Fork_rank4_3` ATK curve in
`DT_ForkModifyData`. `DT_ForkBreakthroughData` binds the seven cap rows to
`fork_oulaquantao_rank4` modifiers. At level 1, the weapon supplies 25 base
ATK and 15% ATK.

| Breakthrough | Level cap | Curve ATK at cap | Breakthrough ATK | Base ATK at cap | ATK bonus |
| --- | ---: | ---: | ---: | ---: | ---: |
| 0 | 20 | 88 | 0 | 88 | 15% |
| 1 | 30 | 121 | 18 | 139 | 18.75% |
| 2 | 40 | 154 | 36 | 190 | 22.5% |
| 3 | 50 | 187 | 54 | 241 | 26.25% |
| 4 | 60 | 220 | 72 | 292 | 30% |
| 5 | 70 | 253 | 90 | 343 | 33.75% |
| 6 | 80 | 286 | 109 | 395 | 37.5% |

At level 80, a character with 600 base ATK reaches 995 combined base ATK.
The 37.5% secondary stat joins the regular `AtkUp` sum applied to that base.

## Client evidence

Each tier grants the wearer `Buff_Fork_JieTi_<tier>_1`. It inherits infinite duration from `Buff_Fork_Base` and removes `Buff_Fork_JieTi_1_3` on finish. The latter has a ten-second duration (`buff_wujinjieti_CD`), cap ten per source, `SingleTimeGEComponent` and `RemoveSingleStackAndRefreshDuration`. Both languages specify independent lifetimes.

A `State.Damage.Melee` hit outside cooldown attempts to add a stack and starts the 0.3 s cooldown even at the stack cap.

Each stack adds the equipped `buff_wujinjieti_Up` ratio via `Cau_Fork_JieTi_1` to `DamageUpGeneralBase` for `State.Damage.Melee`. [Us.](../fork_prokaryon/passive.md#native-buff-and-packet-eligibility) uses the same eligibility rule.

### Xiaozhen's off-field hit

Xiaozhen's category A hit carries `State.Damage` and `Ability.Player.Radio` but lacks `State.Damage.Melee`. This hit neither grants a stack nor receives a Basic Attack bonus
from Oraora!, Us. or Ready-Ready.

## Checks and calculations

In [Nanally's rotation](../../../../examples/oraora-puncher-cycles.nte), Normal 3 hits at 232926, 316815 and 508139 µs. Without pauses, the later hits at +83889 and +275213 µs benefit from the first stack but cannot grant another until +300000 µs.

At T1 and 1000 ATK, following one ordinary attack and a two-second wait,
Nanally's category-X Melee plunge deals `1000 × .50 × 1.02 = 510` and then
grants a second stack. Linko's category-A charged branch carries Skill
instead of Melee. It deals `1000 × 1.00 = 1000` and grants no stack.
