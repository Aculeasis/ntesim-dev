# Hotori Energy and replay

[Combat reference](action-damage.md) · [Limits](#evidence-and-limits)

## Energy and recording

Hotori's Energy starts at its 120 cap and recovers 6 per world second, including off field. Rewind, Burst setup and Time Stop suspend recovery. Normal and allied damage, Charge Efficiency and ordinary skill or gear energy grants do not fill it. Use `start_energy` to set an exact starting balance and `.hotori.energy` to read it. Playback rounds down to the whole energy available. The native name is Non-Closed Timepiece.

[Charge](../../shared/cycles-and-break.md#remora-and-charge) and [Shinku's Back Charge](../shinku/action-damage.md#combat-state-and-effects) restore the Timepiece directly. Energy by source credits the whole units completed by each grant. For example, a grant of 10 at 119.5 raises usable Energy from 119 to 120, so the chart counts 1 retained and 9 overflow. The event shows the fractional amounts of 0.5 retained and 9.5 overflow. Recovery accounts for the remaining whole units in the final ledger.

| Action | Energy and timing |
| --- | --- |
| Present Replay | Requires >60 and spends 60 at input. Clears old records. Recording begins at +0.167475 s and closes at +5.167475 s. Passive recovery resumes at that deadline. A forced interruption before recording opens keeps the cost and rewind, cancels remaining hits, and prevents recording and A3. |
| World's Tide | Requires 120 and spends 120 at input. Enters Time Stop at +2.183333 s. Replay dispatches at +4.216431 s. The mode ends at the finisher hit, defeat, forced cancellation or the +14.183333 s deadline. It locks party switching through the mode and its modeled recovery. |

Passive recovery, recording, Skill rewind settlement and the A3 refund and cooldown use paused World time. A four-second allied cinematic leaves three remaining recording seconds unchanged. During Time Stop the reserved drain continues through local hitlag and stops at finisher delivery. A Charge reaction during the stop grants no energy immediately or on release. See the [clock rules](../../../../openspec/specs/combat-execution/spec.md#requirement-resource-clocks-during-time-stop).

Recording accepts committed Support and Redirect actions from up to three distinct living teammates, including when Hotori is off field. The closing timestamp is excluded. World's Tide consumes the list once in recorded order. Each living recorded ally executes its stored action using its live stats and source effects. Playback bypasses the real ally's original cost, cooldown and switch payment. The original owner receives the resulting eligible packet resources. Replays cannot record themselves.

Replay runs the owner's skill effects, including applicable buffs, debuffs, healing and summons. Each replay counts as a new cast for once-per-cast effects. Its packets retain the original command index for attribution. Each effect still checks its normal conditions against live combat state. The saved client data provides the ghost spawn points and replay trigger. The native decision of which branch to replay sits outside the export. A guide reports that enhanced Daffodill and held Hathor or Sakiri replay as the basic version, and that some skills record at animation end. The simulator currently records at admission and passes the stored action and input context to the owner implementation. [Guide observations](https://mobalytics.gg/neverness-to-everness/characters/hotori-build-guide)

## Passives, awakenings and resonance

| Unlock | Simulated effect |
| --- | --- |
| B2 Ghost Orchid Crest | Vita Buds keep firing in active Time Stop. Attacks consume the normal volley count and bud lifetime continues. |
| B4 All Treasures Under Heaven | Selects the empowered finisher coefficient row. |
| A1 Flourish | Hotori gains +12% general damage per record during Time Stop, using the count at Burst commitment. |
| A2 Distant Memories | Hotori gains +20% general damage during Time Stop. |
| A3 Momentary Gaze | After a completed rewind, refunds up to 60 at +6 units/s for 10 world seconds alongside ordinary recovery. Its 60 s cooldown starts with the refund. Spending Energy interrupts the refund. |
| A4 Scattered Relics | Eligible team kills give +10 Energy, up to three per actual Burst. Rewind, setup and active Time Stop suppress grants. |
| A5 All-Seeing | Living party members gain +15% damage against the sole living target while Hotori lives. |
| A6 Time Takes Away | Hotori ignores 30% DEF during Time Stop. |
| R3 Eternity Shattered | Three selected awakenings add one effective talent level to Normal, Skill and Burst. |
| R6 | Six selected awakenings add 30% of each living ally's own base ATK while Hotori lives. |

## Evidence and limits

- The Global client export binds the capacity, recovery, costs and active drain through `DT_JinEffectFigure` and `JinRecordSkillLogicObj`. Its two HP recovery rows are zero. [English kit text](https://www.neverness.app/characters/jin) · [Chinese kit text](https://www.ntestation.com/%E6%B5%94)
- Eligible Charge grants to Hotori restore Energy directly. The base grant is 10, with supported reaction bonuses applied before the cap. Charge Efficiency does not multiply the grant. Active Time Stop suppresses Charge energy. The client export gives the base amount while native `ChargeExecution` owns recipient routing. [Charge guide](https://mobalytics.gg/neverness-to-everness/characters/hotori-build-guide)
- A3's rate and the treatment of an empty recording window are model choices. A rewind that reaches its normal end qualifies even with zero entries. [A3 description](https://www.neverness.app/characters/jin)
- The B2 model follows live-release observations on volley consumption. [Chinese live-release observation](https://news.17173.com/content/05082026/094844983.shtml)

## Reached native cost and pause boundary

Both `HTAbilityJinTimeValueCost` components use the Timepiece logic. On `player_052_Jin`, `JinRecordSkillLogicObj` references the cost and drain rows, three ghost placements and a ten-marker Katana limit. A full 120-unit budget divided by 10 units/s gives 12 seconds after entry. The English and Chinese `Jin_SkillDes` keys `GA_Jin_Skill1_des` and `GA_Jin_UtraSkill_des` specify no cooldown. The Skill also references a one-second `CoolDwonCurveTable.GA_Jin_Skill` row. The model follows the descriptions for playable Hotori and enforces the full rewind lock. Native cooldown routing, deduction and refund callback timings remain unverified. [Implementation](../../../../crates/content/src/characters/hotori/timepiece.rs)
