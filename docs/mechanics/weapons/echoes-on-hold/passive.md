# Echoes on Hold — Voicemail #Redial

Echoes on Hold (`weapon:fork_elyms`) is an S-rank Solid Arc released in Global 1.5 on November 11, 2026. Compatible Solid wearers can equip it. [Official release notice](https://nte.perfectworld.com/en/article/news/gamenews/20261109/264948.html) · [Arc reference](https://nte-db.pages.dev/en/forks/fork_elyms/)

## Simulator behavior

- **Combat Start (t = 0)**:
  - Both 20-world-second windows activate immediately upon entering combat:
    1. Team DEF Ignore (`echoes_on_hold.team_def_ignore`, `BuffRecipient::TeamAll`) + activating Wearer DEF Ignore (`echoes_on_hold.wearer_def_ignore`, `BuffRecipient::SelfActor`).
    2. Team Cosmos Resistance Penetration (`echoes_on_hold.cosmos_penetration`, `BuffRecipient::TeamAll`).
- **Cosmos Resistance Penetration Window**:
  - Refreshes for 20 seconds whenever the wearer casts a Redirect Skill (`InputActionRole::RedirectSkill`).
  - Scheduled in the cast buff phase before same-time hits (`CausalPriority::BuffTickOrExpiry`).
  - Live source modifiers apply the penetration to Cosmos hits and Cosmos Break contributions.
- **DEF Ignore Window**:
  - Armed by an admitted Ultimate cast (`InputActionRole::Ultimate`).
  - The counter advances when the wearer delivers qualifying Follow-up Attack packets (`State.Damage.Followup`) causing positive HP loss (`applied_hp_loss > 0`), including off-field attacks.
  - Multi-target hits share one causal packet group and count once across all targets. Separate packets at the same time count independently.
  - On the 3rd qualifying packet, the counter disarms and DEF Ignore refreshes for 20 seconds after damage settlement (`CausalPriority::ProcCallback`).
  - An admitted replacement Ultimate resets the counter and arms a fresh count.
- **Stacking and Shared Expiry**:
  - Both windows use `BuffStackingScope::Shared`. Reapplication replaces the previous snapshot and resets its deadline. The wearer bonus moves with the DEF Ignore window.
  - Each window expires independently at its world-time deadline before damage.

## Open questions

A controlled client observation is still needed for positive-HP-loss gating, packet fan-out, counter reset and consumption, same-time ordering and replacement between copies.

## Refinement scaling

The English client key `buff_fork_elyms_effect` describes permanent wearer ATK and two independently refreshed effects that are unique within the team. Both effects activate on combat entry. The wearer refreshes DEF Ignore through three Follow-up Attack hits after their Ultimate and Cosmos Resistance Penetration through a Redirect Skill. [Release tooltip transcription](https://nte-db.pages.dev/en/forks/fork_elyms/)

All five `DT_ForkUpgradeStarDataTable.upgradestar_pack_fork_elyms` rows use the same six `CT_ForkBuff` curves in the order shown below. Values are exact linear evaluations at the five legal integer refinements.

| Rank | `buff_Elyms_AtkUp` | `buff_Elyms_DefIgnore` (team) | `buff_Elyms_DefIgnore2` (wearer) | `buff_Elyms_Up_Dur` | `buff_Elyms_Penetrate` | `buff_Elyms_Penetrate_Dur` |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| T1 | 15% | 12% | 10% | 20 s | 8% | 20 s |
| T2 | 18.75% | 14% | 12.5% | 20 s | 11% | 20 s |
| T3 | 22.5% | 16% | 15% | 20 s | 14% | 20 s |
| T4 | 26.25% | 18% | 17.5% | 20 s | 17% | 20 s |
| T5 | 30% | 20% | 20% | 20 s | 20% | 20 s |

## Base stats and scaling

Level 1 at stage 0 contributes 37 base ATK and 9.60% CRIT Rate. [Progression cross-check](https://gachafans.com/nte/weapons/echoes-on-hold)

| Breakthrough Stage | Max Level | Curve ATK at Max Level | Breakthrough ATK Add | CRIT Rate |
| --- | ---: | ---: | ---: | ---: |
| 0 | 20 | 128 | +0 | 9.60% |
| 1 | 30 | 176 | +26 | 12.00% |
| 2 | 40 | 224 | +51 | 14.40% |
| 3 | 50 | 272 | +77 | 16.80% |
| 4 | 60 | 320 | +102 | 19.20% |
| 5 | 70 | 368 | +128 | 21.60% |
| 6 | 80 | 416 | +154 | 24.00% |

Level 80 at stage 6 contributes **570 base ATK** (416 + 154) and **24 percentage points of CRIT Rate** (`CritBase`) before the passive.

## Client evidence

Combat entry grants both DEF Ignore effects and Penetration. Redirect also grants Penetration. Ultimate start adds `Effect_Condition`. Its `GC_Buff_Fork_Elyms1` cue initializes a counter at zero and filters damage effects by `Ability.Player.Nanally.XieTongDamage`. Both [Remembrance variants](../../characters/elyms/action-damage.md) carry this Follow-up Attack tag. The first two qualifying callbacks increment the counter. The third applies both DEF Ignore effects and removes the condition.

## Checks and calculations

With 1,000 combined base ATK and no other bonuses, T1 contributes 150 ATK. The active T1 DEF Ignore window contributes 22 percentage points to the activating wearer (12 + 10) and 12 points to each teammate.
