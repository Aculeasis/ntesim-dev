# Oraora!

`weapon:fork_oulaquantao` is a Purple group-three Arc. The retired
`DT_ForkItemData` row supplies the English identity and pack bindings.

## Simulator behavior

`weapons.oraora_v1` uses each connected native category-A packet per target
as the stack trigger proxy. The wearer keeps stacks across swaps, including
stacks earned through off-field delivery. Equal-time deliveries already
queued use the stack count before their callbacks, exact expiry precedes
damage, and further triggers at cap leave the ten deadlines intact.

## Open questions

Live packet multiplicity, cap behavior, and field-state rules remain unverified.

The compiled effects leave the native stack-admission hook unresolved.

## Refinement scaling

**Ora Puncher**

> Increases the wearer's Basic Attack DMG by `{1}` for `{0}`s after each Basic Attack, up to 1 stacks. Each stack lasts independently.

Parameters across refinement ranks T1 to T5 from `DT_ForkUpgradeStarDataTable` and `CT_ForkBuff`:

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

The PC 1.4.0 client exports bind each refinement to the wearer-only
`Buff_Fork_JieTi_<tier>_1`. Its finish event removes one stack of
`Buff_Fork_JieTi_1_3`. The tier effects inherit infinite duration from
`Buff_Fork_Base` and serialize a ten-second magnitude using
`buff_bogetedeliwu_CD`. The shared modifier has a ten-second duration from
`buff_wujinjieti_CD`, a per-source cap of ten, a `SingleTimeGEComponent`, and
the expiration policy `RemoveSingleStackAndRefreshDuration`. The tooltip
specifies independent ten-second stack lifetimes. `Buff_Fork_JieTi_CD` specifies 0.3
seconds and is checked by `Con_Fork_JieTi_1` in the separate
`Buff_Fork_yaodao_Effect` export. The five Oraora! effects provide no binding
to that cooldown.

`Buff_Fork_JieTi_1_3` adds `DamageUpGeneralBase` for source tag
`State.Damage.Melee`. `Cau_Fork_JieTi_1` checks the wearer's equipped tier
effects and reads the matching `buff_wujinjieti_Up` ratio. Oraora! and Us. share
the [packet eligibility rules](../fork_prokaryon/passive.md#native-buff-and-packet-eligibility)
for this modifier. Each stack adds one tier ratio to the regular damage bonus.

## Checks and calculations

The [continuing Nanally script](../../../../examples/oraora-puncher-cycles.nte)
checks every refinement at 1000 ATK through three wearer chains starting at
0, 14 and 35 seconds, two Mint chains and two automatic Supports. The 42
wearer packets produce 30 independent ten-second admissions and 12 capped
attempts. The first chain reaches ten at 5.217125 seconds. Five old stacks
remain at 14.191054 seconds, the first hit of the second visit. By 15.709023
seconds the second visit has only its first new stack. Both Support packets
deal 2000 damage and grant no stacks. The independent ChargeAdd oracle gives
Nanally `77 + 2979/5000` and Mint `61 + 1381/5000` energy, with zero spent.

At T1 and 1000 ATK, following one ordinary attack, Nanally's category-X
plunge deals `1000 × .50 × 1.02 = 510` and keeps the existing stack count.
Linko's category-A charged branch deals `1000 × 1.00 = 1000` and grants a
stack through the category-A trigger proxy.
