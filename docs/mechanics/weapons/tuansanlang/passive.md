# The Great Thief — Danzaburou

`weapon:fork_tuansanlang` is a purple Group Five Arc with no character exclusivity.

## Simulator behavior

`weapons.tuansanlang_v1` counts deployed roster slots of the carrier's native
Esper Type, including the carrier and defeated peers. At three matching slots,
the strongest living carrier of that type grants its rank's points once to
each living matching member, including off field. The shared [Break model](../../shared/content-break-model.md#live-break-hp-contributions)
captures that bonus for each new generation in `1 + total BI/300 + Break bonus`.
The roster count, living-carrier rule and capture timing are simulator choices.

## Open questions

Native handling of defeated slots and competing carriers remains unresolved.

## Refinement scaling

> Increases Break Intensity by `{0}` for all characters of the same Esper Type as the wearer (including the wearer) when the team has 3 or more such characters. This effect does not stack.

`DT_ForkUpgradeStarDataTable` binds `Buff_Fork_Tuansanlang2_Lv1` through `Lv5`
and the point-valued `CT_ForkBuff` curve `buff_tuansanlang_Unbal`.

| Rank | Break Intensity points |
| --- | --- |
| T1 | 70 |
| T2 | 84 |
| T3 | 98 |
| T4 | 112 |
| T5 | 126 |

## Base stats and scaling

At level 1 the Arc gives 31 base ATK and
48 Break Intensity points (`UnbalIntensityBase`).

| Stage | Level cap | Level ATK at cap | Breakthrough ATK | Total base ATK at cap | Break Intensity points |
| --- | --- | --- | --- | --- | --- |
| 0 | 20 | 108 | 0 | 108 | 48 |
| 1 | 30 | 149 | 21 | 170 | 60 |
| 2 | 40 | 189 | 41 | 230 | 72 |
| 3 | 50 | 230 | 62 | 292 | 84 |
| 4 | 60 | 270 | 82 | 352 | 96 |
| 5 | 70 | 311 | 103 | 414 | 108 |
| 6 | 80 | 351 | 124 | 475 | 120 |

## Client evidence

The shared `Buff_Fork_Tuansanlang2_Effect` adds to `UnbalIntensityBase` and has a one-stack
limit per target. Its calculator, `Cau_Fork_Tuansanlang2`, checks active rank
markers from Lv5 down to Lv1 on the supplied actor's ability system and reads
the corresponding curve value. Each rank marker removes the shared effect
on finish. The markers and shared effect reference the
`buff_haokewu_CD2` duration magnitude with no serialized duration policy.

English and Chinese `buff_fork_tuansanlang_effect` count the wearer toward the three required characters.
The bound `GC_Buff_Fork_Tuansanlang2` checks
`GetTeamOwnSameElementNum >= NeedChar`, with `NeedChar = 3`, on activation
and on equipment changes. Its authority branch uses `GetEquippedPlayers`.
`AddPassiveBuffer` removes the old effect and reapplies it to matching
elements, with the carrier as source. The rank and child inherit infinite
duration from `Buff_Fork_Base` and `Buff_Fork_Sub_Base`. The child's
`DeathCanBeAdded` flag alone cannot establish how the roster query counts
defeated members or which source wins.

## Checks and calculations

The [continuing script](../../../../examples/danzaburou-break-cycles.nte)
uses legal A0 Fadia/Danzaburou, Haniel, Aurelia and Mint builds. Three native
Haniel Normal hits cause three real Break generations/recoveries against an
authored capacity-1/10 dummy. The off-field carrier buffs the three Psyche
characters; Mint receives no aura. Companion cases replace Aurelia with Zero
to miss the roster gate. A legal Adler/Danzaburou, Sakiri, Baicang and Mint
party supplies the carrier-death counterexample at 5 s, removing the aura
from the next two generations. Fadia's full native incoming model preserves
her last HP while allies live, so that test does not disable her protection to
manufacture a death. All cases use live source scheduling. No resources or
clocks reset between generations.

Independent Rust checks use `3603 × (0.1/3) × (1 + BI/300)` for all five
refinements. Haniel and Aurelia each contribute 44437/300 HP damage at T1 and
170.542 at T5, versus 120.1 without the aura. Fadia includes her 120-point
secondary stat once, giving 58849/300 at T1 and 218.582 at T5.
