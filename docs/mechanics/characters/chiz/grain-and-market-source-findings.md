# Chiz Grain, loans and market

[Combat reference](action-damage.md) · [Limits](#outside-the-model)

Chiz uses exact own Grain, outstanding loan principal and a temporary invested balance. The client stores their parameters in `ChiiChanLogicObj`, `DT_GlobalCommonData` and `DT_ChiichanEffectFigure`. [Actions and awakenings](action-damage.md)

## Grain and loans

Outside market, positive own Grain defines Surplus and zero own Grain defines Debt. Drawn loan principal is a separate balance. A2 and R3 apply from battle entry, including in scripts that only use Normal attacks. Level-selected own and loan capacities match, from 500 at level 1 to 15,000 at level 80. The source skips level 2, which uses level 1 under constant-left-key sampling. A1 multiplies both capacities by 1.1. [Typed level records](../../../../crates/content/src/characters/chiz/values.rs)

- `DamageGENameAddCoinKeyMap` binds the five Normal effects, plunge, Barren and both Riposte effects. The mapped curves all give 450 at level 80. The simulator grants on first positive HP loss once per Normal input, Barren input and plunge, and separately for each Riposte hit. Skill, Burst and Support do not generate Grain.
- A4 and Debt-only R3 apply additively before deposit. At level 80 the fully boosted deposit is 450 × 1.7 = 765. Outside market, deposits repay outstanding principal first and put the rest in capped own savings. A5 uses the same route with one capacity per battle entry and no efficiency multiplier. Switching field actors does not count as a battle entry.
- A2 credits 10% of the live positive balance every World second from the start of living Surplus. An empty wallet has no scheduled interest. A credit that restores positive Grain starts a fresh interval. Market starts its own forced-Surplus interval. Loan interest is zero. The client exposes a .5 s bookkeeping interval and describes interest per second, so the exact native phase remains unverified.

`start_grains` and `start_loans` seed own Grain and drawn principal before A5. `.chiz.res.grains` reads the current own or invested balance, and `.chiz.res.loans` reads drawn principal. `.chiz.debt.active`, `.chiz.surplus.active`, `.chiz.market.active` and `.chiz.mods.market` expose the live mode and remaining market time.

## Skill settlement and damage

Pressed Skill outside market snapshots the Surplus wallet for Coin1 without spending it. Held No Grain can use the same snapshot. Half Grain's held loop captures `(own Grain + unused loan capacity) / 16` once at loop entry. During market only the invested balance is available. Each pulse spends up to that captured cost, using own Grain before drawing additional principal outside market. Ordinary loop release or natural completion spends any remainder once. An early paid third press skips the terminal spend.

| Coin packet | Captured base | Critical rule |
| --- | --- | --- |
| Coin1 settlement | `floor(settled Grain)` | The first positive settlement damage in a market uses one guaranteed crit shared across the request's targets. |
| Coin2 loop or terminal | `3 × floor(actual spend)` | Noncritical. |

Both replace the damage base and use live damage and target mitigation zones. A6 adds .15 to their general damage zone. Balances keep fractions. `BP_ChiiChanExtraDamExecution` reads `LastSettleStockResult`. `BP_ChiiChanCostCoinDamExecution` reads `CurCoinDamValue` and floors the amount before multiplying. The native financial writers that populate those fields remain unresolved.

## Market lifecycle

Burst converts unused credit into invested Grain and sets drawn principal to its cap. The simulator combines the converted credit with own savings in a wallet capped at the sum of both capacities. Acquisitions and interest credit the market wallet while the market is active. At expiry, the wallet repays principal first, then returns any remainder to capped own savings. Residual principal carries forward.

The market carrier `Buff_Chiichan073_UltraSkill_BigA` lasts 7 World seconds. The distinct `UltraSkill_TimeSlomo` carrier has an explicit field-exit removal rule. In the simulator switching leaves the financial carrier and committed afterimage active. Expiry closes the market to new inputs and lets reserved settlements finish before repayment. Defeat cancels unresolved transactions and repays from the current wallet. Native switch/death ordering has not been measured.

Each eligible press captures the current return, while a hold captures only its entry return. The simulator settles at input +.2 s, based on the Blueprint settlement guard. It revalues the live market wallet by `1 + return`, caps it, and uses the capped proceeds as Coin1's base. The market's first-crit token is consumed by a positive HP-loss Coin1. Native timing, cap application, proceeds versus profit, and token behavior on zero/immune targets remain unverified.

The simulated chart has 14 half-second entries. The values come from `DT_ChiichanEffectFigurePseudorandom.Para` and are sampled by sign with a seeded stream, retaining duplicate values. A3 selects normalized weights 75:50 instead of 50:50. The raw entries are +25, −8, +38, +50, +14, −29, +19, +6, −28, +32, +25, −8, −32 and +23 percent. They supply the generator's values and duplicate weights. The client glossary describes a chart forecast and prices relative to the previous price. Native chart generation, correlation and settlement interpretation are unresolved, so the simulator uses signed returns per settlement.

## Outside the model

- Barren's account Fons rewards depend on target eligibility, daily/total rewards and Tycoon progression. The dummy model uses the `fons` authored on [Contemplative Cat](../../weapons/mamen/passive.md) to evaluate its damage bonus. A live reward crossing one of its 100,000-Fons thresholds could change damage.
- The client describes Burst access in Debt with unused loans. The modeled Burst can still start a market after all credit is drawn because the decoded Burst ability exposes no verified admission gate for that case.
- TimeSlomo enemy dilation is outside the stationary-target model. Incoming events use authored times.
