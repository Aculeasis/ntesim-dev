# Shinku

`character:1076` · Cosmos · Rage and Surging Crimson

[Damage](#damage-packets) · [Timing](#action-timing) · [Effects](#combat-state-and-effects) · [Limits](#open-questions)

[Client evidence](evidence.md)

The original Global snapshot dates to 2026-10-04.

## Simulator behavior

| Action | Binding |
| --- | --- |
| Normal and Tidal Assault | `Melee1_1..1_5` and `Melee1_Rage..Melee5_Rage` |
| Ordinary Skill | `Skill1_1..1_3` with a 3.0 s cooldown |
| Scarlet Descent | `Skill1_Rage` / `Skill2_Rage`, 3.0 s cooldown and 12 Fading Reason |
| Support | `QTE_Damage` |
| Crimson Fury | Spends `60` Defiant Spirit (`ShinkuQEnergy`) and zero ordinary Ultimate Energy |
| Crimson Judgment | `UltraSkillPre_Rage` |
| Dragonflame Verdict | `UltraSkill_Rage` / `UltraSkill2_Rage` clear `Surging Crimson` after hits settle |

The [combat effects](#combat-state-and-effects) cover Lone Stride, Wrathscale, Menacing Gaze, A1–A6 and R3/R6. The packet inventory also includes client rows outside the playable model. These include `Branch`, `AirAttack`, `PerfectEvadeAttack` and the single-hit Boss `UltraSkill7`.

## Damage packets

The October 20 model combines source values and tested assumptions. Source inputs: `DT_SkillDamageData`, `DT_ShinkuEffectFigure`, `1076AwakenEffect.json`, `DT_CharacterAbilityConfig.json`, permanent owner inputs (optional `shinku.json`), and verification cases in [owning Rust checks](../../../../crates/content/src/simulation/tests/shinku_actions.rs). All selected outgoing damage is **Cosmos** (`CHARACTER_ELEMENT_TYPE_COSMOS`), scales with Shinku's **live ATK**, and evaluates standard crit, DEF, and RES multipliers within each source category. Native 13-coordinate talent arrays are retained; sampled below at **levels 1 / 8 / 9** (coordinate = effective talent minus one). Category A represents Normal/hold/branch/switch, E represents Skill, Q represents Burst, H represents Support QTE, X represents plunge, and Z represents Critical Riposte.

| Suffix after `GE_Player_Shinku_` | Action multiplicity and category | Coefficient 1 / 8 / 9 | Raw energy / Cycle / Break per packet |
| --- | --- | --- | --- |
| `Melee1_1_Damage` | 1 stage 1 slash / A | .182 / .312 / .337 | 0.760 / 1.266 / 0.151 |
| `Melee1_2_Damage` | 1 stage 2 first slash / A | .308 / .528 / .570 | 1.285 / 2.140 / 0.256 |
| `Melee1_2_1_Damage` | 1 stage 2 follow-up slash / A | .205 / .351 / .379 | 0.853 / 1.419 / 0.170 |
| `Melee1_3_Damage` | 1 stage 3 flurry 1 / A | .294 / .504 / .544 | 1.225 / 2.039 / 0.244 |
| `Melee1_3_1_Damage` | 1 stage 3 flurry 2 / A | .174 / .298 / .322 | 0.724 / 1.206 / 0.144 |
| `Melee1_3_2_Damage` | 1 stage 3 flurry 3 / A | .197 / .338 / .365 | 0.820 / 1.365 / 0.163 |
| `Melee1_3_3_Damage` | 1 stage 3 flurry 4 / A | .421 / .722 / .779 | 1.753 / 2.918 / 0.349 |
| `Melee1_4_Damage` | 1 stage 4 dual strike 1 / A | .815 / 1.397 / 1.509 | 3.399 / 5.658 / 0.676 |
| `Melee1_4_1_Damage` | 1 stage 4 dual strike 2 / A | .498 / .853 / .922 | 2.075 / 3.454 / 0.413 |
| `Melee1_5_Damage` | 1 stage 5 heavy finish / A | 1.129 / 1.935 / 2.090 | 4.706 / 7.834 / 0.936 |
| `Melee1_Rage_Damage` | 1 Rage stage 1 opening strike / A | .350 / .600 / .648 | 1.349 / 2.242 / 0.270 |
| `Melee1_1_Rage_Damage` | 1 Rage stage 1 follow-up strike / A | .276 / .473 / .511 | 1.066 / 1.771 / 0.213 |
| `Melee2_Rage_Damage` | 1 Rage stage 2 strike / A | .408 / .699 / .755 | 1.573 / 2.614 / 0.315 |
| `Melee3_Rage_Damage` | 1 Rage stage 3 sweep / A | .254 / .435 / .470 | 0.981 / 1.629 / 0.196 |
| `Melee3_1_Rage_Damage` | 5 Rage stage 3 slices / A | .078 / .134 / .144 | 0.302 / 0.502 / 0.060 |
| `Melee4_Rage_Damage` | 1 Rage stage 4 burst 1 / A | .536 / .919 / .992 | 2.069 / 3.438 / 0.414 |
| `Melee4_1_Rage_Damage` | 1 Rage stage 4 burst 2 / A | .687 / 1.177 / 1.272 | 2.654 / 4.410 / 0.531 |
| `Melee5_Rage_Damage` | 1 Rage stage 5 finisher / A | .465 / .797 / .861 | 1.796 / 2.984 / 0.359 |
| `Watch_Damage` | 1 Menacing Gaze Instant Strike / A | 1.000 / 1.714 / 1.851 per stack | 3.750 Charge and 6.250 Cycle per stack / 0.500 modeled Break per hit |
| `WatchEx_Damage` | 1 A4 16-stack Instant Strike bonus (scaled by 16) / A | .200 / .343 / .370 | 0.000 / 0.000 / 0.000 |
| `ReactionAOE_Damage` | 1 Passive 1 Lone Stride Cosmos AoE / A | 4.000 / 6.855 / 7.404 | 10.000 / 0.000 / 0.000 |
| `Skill1_1_Damage` | 1 ordinary Skill opening / E | .173 / .296 / .320 | 0.750 / 1.255 / 0.144 |
| `Skill1_2_Damage` | 1 ordinary Skill mid slash / E | .231 / .396 / .428 | 1.000 / 1.673 / 0.192 |
| `Skill1_3_Damage` | 1 ordinary Skill finisher / E | .796 / 1.364 / 1.473 | 3.450 / 5.772 / 0.663 |
| `Skill1_Rage_Damage` | 1 Rage Skill strike 1 / E | .224 / .384 / .415 | 0.000 / 0.832 / 0.103 |
| `Skill2_Rage_Damage` | 1 Rage Skill strike 2 / E | 2.176 / 3.729 / 4.028 | 0.000 / 8.068 / 0.997 |
| `UltraSkill1_Damage` | 1 Burst initial slash / Q | .185 / .317 / .342 | 0.000 / 0.000 / 0.046 |
| `UltraSkill2_Damage` | 1 Burst second cut / Q | 1.200 / 2.057 / 2.221 | 0.000 / 0.000 / 0.300 |
| `UltraSkill3_Damage` | 5 Burst rapid slashes / Q | .550 / .943 / 1.018 each | 0.000 / 0.000 / 0.138 each |
| `UltraSkill4_Damage` | 1 Burst heavy cleave / Q | 1.440 / 2.468 / 2.665 | 0.000 / 0.000 / 0.360 |
| `UltraSkill5_Damage` | 1 Burst ground slam / Q | .425 / .728 / .787 | 0.000 / 0.000 / 0.106 |
| `UltraSkillPre_Rage_Damage` | 4 Crimson Judgment hits / Q | .600 / 1.028 / 1.111 | 0.000 / 3.333 / 0.125 |
| `UltraSkill_Rage_Damage` | 10 Dragonflame Verdict hits / Q | .200 / .343 / .370 | 0.000 / 0.000 / 0.050 |
| `UltraSkill2_Rage_Damage` | 1 Dragonflame Verdict finisher / Q | 4.000 / 6.855 / 7.404 | 0.000 / 0.000 / 1.000 |
| `QTE_Damage` | 1 Support QTE strike / H | 2.000 / 3.428 / 3.702 | 5.300 / 0.000 / 2.500 |
| `PerfectEvadeAttack_Damage` | 1 Critical Riposte slash / Z | 1.425 / 2.442 / 2.638 | 2.900 / 4.800 / 2.500 |
| `PerfectEvadeAttack_Rage_Damage` | 1 Rage Critical Riposte / Z | 1.675 / 2.871 / 3.100 | 3.400 / 5.600 / 2.500 |
| `AirAttack1_Damage` | 1 air plunge landing / X | .770 / 1.320 / 1.425 | 1.560 / 2.560 / 0.800 |
| `AirAttack_Rage_Damage` | 1 Rage air plunge / X | .600 / 1.028 / 1.111 | 1.200 / 2.000 / 0.600 |

**Action packet totals:** Normal 5-input chain (10 packets: 1 + 2 + 4 + 2 + 1) delivers **7.238 ATK / 17.600 ChargeAdd / 29.299 Cycle / 3.502 Break** at Level 8. Modeled ordinary Skill (3 packets: Skill1_1 + Skill1_2 + Skill1_3) delivers **2.056 ATK / 5.200 ChargeAdd / 8.700 Cycle / 0.999 Break**. Modeled direct Burst (9 packets: 1x 1, 1x 2, 5x 3, 1x 4, 1x 5) delivers **10.285 ATK / 0 ChargeAdd / 0 Cycle / 1.502 Break**. Scarlet Descent (`Skill1_Rage` + `Skill2_Rage`) delivers **4.113 ATK / 0 ChargeAdd / 8.900 Cycle / 1.100 Break**. Critical Riposte delivers **2.442 ATK / 2.900 ChargeAdd / 4.800 Cycle / 2.500 Break**. Support QTE delivers **3.428 ATK / 5.300 ChargeAdd / 0.000 Cycle / 2.500 Break**.

## Action timing

The November 27, 2026 client export binds the following gates to the action and selected montage section. The positive-contact QTE slowdown uses the Action clock. Shared cinematic release and switch cooldown also apply. The paid Burst cooldown follows the World clock. Normal and Skill still use their bounded coincident packets, so the model does not infer a montage hitstop schedule from their damage-row curves.

- **Grounded Normal continuation:** `GA_Shinku_Melee` and `GA_Shinku_Melee_Rage` bind `Melee1` through `Melee4` to the next section at 299995, 500002, 900002 and 783342 µs in ordinary form and 333329, 550002, 1333528 and 766589 µs in Rage. The model adds the serialized `nFrame` at nominal 60 Hz to each `BP_JumpSection` start. These deadlines can exceed the old general fallback. The fifth stage restarts at its 966858 µs `AnySkill` gate. A form change uses completion and begins the new grounded chain from its first stage.
- **Skill into grounded Normal:** `Shinku_Skill` and `Shinku_Skill_Rage` name the matching Melee ability and `MeleePre` in `BP_JumpSection`. Immediate rotation timing uses the notify starts at 842716 and 766776 µs in the matching form. The native interpretation of `fDelayTriggerTime=0.01` and buffered press arbitration remain unresolved. Within the selected section window, `MeleePre` continues to `Melee2` at 299995 µs in ordinary form and 383513 µs in Rage. The existing Normal packet model supplies its matching contact tags. The first-press gate falls back to completion if the stance changes or the script requests full recovery.
- **Skill and Burst follow-ups:** The two Skill montages use the `AnySkill` gates at 949872 and 983251 µs for general ability admission. Each Normal stage likewise uses its own `AnySkill` coordinate for general abilities. The outgoing gate and the next ability's cooldown, resources and form requirements are evaluated separately. Source timing provisionally binds ordinary and Surging Skill switches to the matched Jump coordinates at 849972 and 816811 µs before local pause. Normal switches and Dash keep their existing fallbacks. Both fifth-stage montages carry a no-switch state through 649876 µs, earlier than that stage's fallback.
- **Direct switch after Burst variants:** The default and Boss Burst montages and Dragonflame Verdict carry finite switch prohibitions that end before their cinematic release. Keep the corresponding completion and cinematic gate. The Default and Combo Judgment montages prohibit changing players through their pose ends at 2916667 and 3083333 µs. Use those ends as conservative switch completion if the action has not already been replaced. Their `EndAbilitySkill` events remove the specified effects earlier, but the reached effect component does not establish when the native switch prohibition clears early. The `InputID_UltSkill` JumpSections open at about 0.250 s and 0.416 s. Native re-press buffering, the separate `Combo1` handoff, and authority to end existing actors during a section transition remain unresolved. The current model keeps its distinct Judgment ability-input gate and existing phase admissions.
- **Secondary and entry paths:** `GA_Shinku_Evade` and its Rage variant distinguish forward and back via joystick selection. Their equivalent form-specific `MeleePre`, Jump and Skill or `AnySkill` notifies do not establish the client dispatch from the simulator's generic dash. Critical evade front/back and Riposte `Atk` select separate sections. Held Branch, `Melee5b`, airborne start/loop/landing, native `Appear` and `AppearMelee`, and on-field Riposte have no equivalent source action path in this model. Their notify data do not establish a general next input or direct switch policy for the modeled sequence.

- **Ordinary Skill (`GA_Shinku_Skill`):** Client `CoolDwonCurveTable` cooldown is **3.0 s** (`GA_Shinku_Skill: 3.0`, `GA_Shinku_Skill_Rage: 3.0`). Montage asset notifies start hit 1 (`Skill1_1`) at **0.150 s**, hit 2 (`Skill1_2`) at **0.350 s**, hit 3 (`Skill1_3`) at **0.742 s**, and cancel windows from **0.850 s–1.234 s** (`shinku.skill_animation_profile_v1`). Does **not** enter Surging Crimson. In Surging Crimson, Skill redirects to **Scarlet Descent (`GA_Shinku_Skill_Rage`)** on its own **3.0 s** cooldown, spending **12 Fading Reason**, granting +1 **Crimson Judgment** stack (cap 3, up to 5 casts per stance), and at A5 healing `3.0 * BaseATK`.
- **Burst (`GA_Shinku_UltraSkill`):** Client `CoolDwonCurveTable` cooldown is **20.0 s** (`GA_Shinku_UltraSkill_Rage: 15.0`). `GA_Shinku_UltraSkill` has **`GACost = 0.0`** ordinary `Ultimate Energy` and requires **60.0 `Defiant Spirit`** (`ShinkuQEnergy`, `ShinkuUltraEnergyMax = 60.0`). The 20 s paid cooldown starts on commitment and overlaps Surging Crimson, leaving 7 World seconds at natural expiry. Crimson Judgment and Dragonflame Verdict have their own phase permissions and preserve that deadline. The default montage's nine direct hits span **3.283 s–6.433 s**. The Boss montage has a separate notify train. The simulator uses the same nine-packet damage train for both and selects their recovery clocks separately.
- **Normal Attack chain (`GA_Shinku_Melee`):** Five ordinary stages progress with 10 hits (`Melee1_1..1_5`). During **Surging Crimson**, Normal attacks execute 5-stage **Tidal Assault** (`Melee1_Rage..Melee5_Rage`, 2 + 1 + 6 + 2 + 1 = 12 hits), building **Fading Reason** (`13 * ChargeAdd / 12.998`, capped at `12`). Branch attacks (`Branch1_1..1_4`, `Branch1..5_Rage`) and plunge attacks are not yet routed.
- **QTE (`GA_Shinku_QTE`):** The reached `Shinku_QTE` montage emits the hit at 749846 µs, opens its `AnySkill` gate at 1000094 µs, and ends its `BP_CantChangePlayerNS` at 1033039 µs. The damage effect supplies 0.4 seconds at 0.2× Action rate. Both gates lie beyond the slowed interval on a positive HP-loss hit, so the bounded Support adapter adds 320000 µs once to each gate. The Linko-specific check and the native QTE camera/time-stop effects do not supply a modeled timing change. The packet grants 5.300 `ChargeAdd`, 0.000 Cycle, and 2.500 `UnbalValue`. A qualified reaction switch still admits this Support with no independent cooldown.
- **Critical Riposte (`GA_Shinku_Dodge` / `PerfectEvadeAttack`):** Client packet data gives 2.900 `ChargeAdd` / 4.800 Cycle / 2.500 Break (3.400 / 5.600 / 2.500 in Rage); unmodeled in `ntesim`.

## Relative combat timer binding

Shinku's Ultimate cinematic pause uses the selected montage's end marker, approximately 7.250 s for default entry, 6.050 s for Boss entry, and 5.300 s for Dragonflame Verdict. Crimson Judgment has no separate cinematic pause. Successful commitment opens a generation-owned pause and cancellation or defeat clips it. Global timer composition and the source/assumption boundary are defined in [shared clocks](../../shared/clocks-and-action-timing.md).

## Combat state and effects

### Burst decisions during Surging Crimson

Each stance permits up to five Scarlet Descents. Only the first three grant one Crimson Judgment each. Spending a charge before the fourth Descent leaves it spent. The Burst follow-up opens with four seconds left in the 13-second stance. While the stance is live, each press spends one available Judgment on a four-hit dash. With none left, Burst selects Dragonflame Verdict. Its ten hits and finisher preserve the original Crimson Fury cooldown. Expiry ends the stance permission.

[Stance checks](../../../../crates/content/src/simulation/tests/shinku_actions/full_kit.rs) cover the five-cast limit, Judgment spending, Menacing Gaze and Charge. [Continuing rotations](../../../../crates/content/src/simulation/tests/shinku_actions.rs) preserve live gauges and timers between cycles.

### Live Surging Crimson binding

Source `.shinku.mods.surging_crimson` reads the native damage modifier's remaining World seconds; `.shinku.surging_crimson.active` reads whether that deadline is strictly after the settled combat time. `.shinku.energy`, `.shinku.res.fading_reason`, `.shinku.res.crimson_judgment`, `.shinku.res.menacing_gaze`, and `.shinku.menacing_gaze.active` expose Shinku's exact gauges and stacks. The native Burst callback (`GA_Shinku_UltraSkill`) spends **60 Defiant Spirit** (via `.energy`, default `start_energy=60`), enters Surging Crimson for 13 s, and clears Surging Crimson immediately on field exit (`CHANGE_ROLE_OUT`) or after **Dragonflame Verdict**'s hits settle. [Rust source checks](../../../../crates/content/src/simulation/tests/source_forms.rs) check continuing Burst cycles, field-exit expiry, one microsecond before expiry, exact expiry, native replay, and unknown-name diagnostics.

**Mixed source facts and checked gameplay rules:** Resources, status effects, passives, and forms are modeled as an integrated state machine:

- **Energy and gauges:** Defiant Spirit has capacity 60. A complete ordinary Normal chain gives 18, High-Speed Breach gives 5, and Support QTE gives 5.3. In Surging Crimson, a complete Tidal Assault chain supplies 13 before the 12-point Fading Reason cap. The simulator allocates the Normal and Skill totals proportionally from packet `ChargeAdd`. The current 35 modeled damage rows agree with the November 27 client export for all 13 talent coefficients, ChargeAdd, HeterochromeAdd, Break, and fixed crit. The separate 18, 5, and 13 totals come from `Shinku_Melee_AddQEnergy`, `Shinku_Skill_AddQEnergy`, and `Shinku_RangeMelee_AddQEnergy`.
- **Menacing Gaze grants:** The client description's 100% per stack is the base additional damage coefficient, scaling with Basic Attack talent. The simulator applies the consumed stack count once to `Watch_Damage`. Each stack grants 3.75 Defiant Spirit outside Surging Crimson or 3.75 Fading Reason inside it, plus 6.25 Cycle. The same raw 3.75 per stack feeds the ordinary teammate Ultimate Energy distribution. `WatchEx_Damage` grants zero energy and Cycle. The exported row provides 3.75 ChargeAdd, 6.25 HeterochromeAdd, and 0.5 UnbalValue. The stack rule for the energy gauges is based on observed gameplay and the client's Watch effect setup. Directly scaling Break by consumed stacks remains unverified.
- **Cycle check:** Starting from zero at standard Cycle efficiency, eight stacks plus one ordinary Skill produce 58.70 Cycle. A second Skill at four or five stacks raises the total to 92.40 or 98.65. A Normal stage 1 adds 1.266 and stage 2 adds 3.559. The pair of Skills at eight plus five stacks gives 58.75 Defiant Spirit before additional hits.
- **Charge interaction:** A connected Lone Stride AoE supplies the selected model's 10 Defiant Spirit or 10 Fading Reason once for the whole emission, before clamping. This uses the packet's raw 10 ChargeAdd. A player measured the Fading Reason refill at about 80%. Ten points are 83⅓% of the 12-point gauge. The simulator excludes Shinku from the reaction's ordinary Ultimate Energy grant. Hathor's BT2 Delay Warning extends Remora from 5 s to 12 s, giving Blossom more time to trigger Charge. Iroi's Mirror Image adds a separate Vita Bud Copy after three seconds with its own 0.5-second pistil interval. [Charge observation](https://www.taptap.cn/moment/823316795594114448), [Mirror Image](../iroi/action-damage.md#combat-state-and-effects)
- **Iroi off-field charging:** The October 21 game update confirms that attacks by off-field Iroi can charge Shinku's Ultimate. Player testing links the floating guns from Iroi's held-attack sequence to about 20 Defiant Spirit and a full Fading Reason bar after the sequence. The client identifies the 35-shot Lucid Dream packet as `GE_Player_Oneiroi_Branch5_Damage`, with 0.766 ChargeAdd per shot. Its 35 hits yield 26.81 raw and an ordinary teammate share would be 16.086. The reported bar readings leave the eligible per-hit rule, exact amount, and Fading Reason attribution unresolved. The simulator currently excludes Shinku from ordinary teammate hit-energy grants. [October 21 maintenance notice](https://nte.perfectworld.com/en/article/news/gamenews/20261019/264675.html), [Held-attack measurement](https://www.taptap.cn/moment/833098504992720948)
- **Surging Crimson / Rage State (`Shinku_Rage_Duration` = 13.0 s):** Activated by committing Ultimate (`GA_Shinku_UltraSkill`); cleared on field exit (`CHANGE_ROLE_OUT`) or after `Dragonflame Verdict`'s hits settle (`GA_Shinku_UltraSkill_Rage.EndAbilityRemoveGEs`). Grants base +30% DMG (`Shinku_Rage_DmgUp = 0.30`) and +30% additional DMG at R3 (`Shinku_Rage_DmgUpEx_L3 = 0.30`); `Watch`, `WatchEx`, and `ReactionAOE` receive `+0%` base Rage DMG and `+30%` at R3 (`Calc_Shinku_RageDmgUp`).
- **A1:** Ignores 12% of the target's DEF (`Shinku_DefIgnore_L1` = 0.12). Modeled.
- **A2:** Reduces the target's Cosmos RES by 10% (`Shinku_DmgResistDownCosmo` = -0.10) for 20.0 s (`Shinku_DmgResistDownCosmo_Dur`) after Ultimate hits. Modeled.
- **A3:** Retains Menacing Gaze stacks and continues ticking off-field across actor switches (`Con_Shinku_NoLevel3` bypassed). Modeled.
- **A4:** Increases Menacing Gaze max stacks to 16 (`Shinku_WatchExStackL4 = 16.0`) and triggers `GE_Player_Shinku_WatchEx_Damage` (`0.2 * Watch`, `0` Charge/Cycle/Break) when Instant Strike fires at 16 stacks. Modeled.
- **A5:** Increases Shinku's DEF by +50% (`Shinku_RageDefUpL5 = 0.5`) during Surging Crimson and heals `3.0 * BaseATK` (`Shinku_DmgRecoverHpL5`) after Scarlet Descent. Modeled.
- **A6:** Increases skill damage ratio by +30% (`Shinku_RageSkillDmgCoefL6` = 0.30) for Scarlet Descent, Crimson Judgment, and Dragonflame Verdict packets only (with vacuum pull). Modeled.
- **Resonance 3 / 6:** Resonance 3 grants +1 talent level to Melee/Skill/Burst and +30% DMG bonus in Surging Crimson; Resonance 6 grants +15% DEF ignore (`Shinku_DefIgnore_L6Extra` = 0.15, total 27%) and +10% Crit Rate (`Shinku_CritUp_L6Ex` = 0.10). Modeled.
- **Passives 1 / 2 / 3 (`Lone Stride` BT2 / `Wrathscale` BT4 / `Menacing Gaze`):**
  - **Passive 1 (`Lone Stride`, BT >= 2):** While Shinku is alive, `BackChargeMul = 1.0` passes the full raw Charge reaction amount to each living off-field teammate. Each uses their own Charge policy, including Hotori's direct Timepiece restoration. When Shinku is the active Charge recipient (`1.0s` ICD), emits `GE_Player_Shinku_ReactionAOE_Damage` across all living targets (Basic talent + R3; 10 raw `ChargeAdd` gives each eligible teammate a separate 6 before efficiency, once per connected emission) and applies `shinku.lone_stride_atk` (`+5% ATK` per stack, `30.0s`, max 10 stacks). Modeled.
  - **Passive 2 (`Wrathscale`, BT >= 4):** Grants `+50%` DMG (`Shinku_DmgUp_Pas2 = 0.50`) on `UltraSkill` packets against non-boss targets (`!is_boss`). Modeled.
  - **Passive 3 (`Menacing Gaze`):** After `2.0s` without active Shinku attacks (`UnAttackDuration = 2.0`), enters Menacing Gaze and gains `+1` stack/s (cap 8, 16 at A4) and `+1` on Critical Dodge; cleared off-field unless A3. The next eligible connected hit while Shinku is active consumes all stacks and emits `Watch_Damage`. The November 11 update starts Beyond the Rails stages at maximum stacks. Scripts can set the opening stacks with `set shinku.res.menacing_gaze = 8;`. [Version 1.5 patch notes](https://nte.perfectworld.com/en/article/news/gamenews/20261109/264948.html)

## Recipients

- **Normal and Tidal Assault** hit the aimed living dummy.
- **Skill and Burst** deliver their trains to all living dummies. The aimed dummy receives its packets first, followed by the remaining dummies in ascending index order. High-Speed Breach hits three times per target and Crimson Fury hits nine times. Scarlet Descent hits twice, Crimson Judgment four times and Dragonflame Verdict eleven times including its finisher.
- **A2 Resistance Shred:** Applied to the target struck by Burst; persists for 20.0 s.

## Ordinary Normal chain

Five admitted ordinary Normal inputs advance stages Melee1 through Melee5 with multiplicities 1,2,4,2,1 (ten hits). The chain loops after stage five. While Surging Crimson is active, Normal inputs select Tidal Assault instead.

### Caller-timed research scenario

A different admitted ability or field exit resets the chain. A same-actor switch preserves it. A gap greater than 2 seconds between input starts still resets the bounded chain. Native late-press behavior and packet spacing remain unresolved. Each stage delivers ordered coincident packets at the research primary impact timestamp. The selected timing specification above owns the source continuation gates. See [`shinku-normal-chain.json`](../../../../reviews/q10-game-action-binding/shinku-normal-chain.json).

## Modeled input and recipient policies

- **Action timing profiles (`shinku.skill_animation_profile_v1`, `shinku.burst_animation_profile_v1`):** Action timing uses asset notify coordinates. For Skill (`Shinku_Skill`), `AnimNotify_TriggerCooldown` is at 0.133 s, Hit 1 (Skill1_1) is at 0.150 s (`Event.Montage.Player.Skill.1`), Hit 2 (Skill1_2) at 0.350 s (`Event.Montage.Player.Skill.2`), and Hit 3 (Skill1_3) at 0.742 s (`Event.Montage.Player.Skill.3`); cancel windows activate at 0.850 s (`BreakSkill_Jump`), 0.950 s (`BreakSkill_AnySkill`), and 1.234 s (`BreakSkill_Move`). For Burst (`Shinku_UltraSkill`), direct hits: Hit 1 (UltraSkill1) at 3.283 s (`Event.Montage.Player.UltraSkill.1`), Hit 2 (UltraSkill2) at 3.933 s (`Event.Montage.Player.UltraSkill.2`), Hits 3 (UltraSkill3 x5) at 4.433 s, 4.683 s, 4.900 s, 5.184 s, 5.417 s (`Event.Montage.Player.UltraSkill.3`), Hit 4 (UltraSkill4) at 6.199 s (`Event.Montage.Player.UltraSkill.4`), and Hit 5 (UltraSkill5) at 6.433 s (`Event.Montage.Player.UltraSkill.5`); cancel windows for Move, AnySkill, and Jump activate simultaneously at 7.254 s (`BP_CanBreakSkill_C`). Follow-up Rage actions: Crimson Judgment (`Shinku_UltraSkillPre_Rage`) requests its damage actor at 0.167 s and a gather at 0.267 s, with cancel grants at 0.517 s (AnySkill) and 0.701 s (Move/Jump); Dragonflame Verdict (`Shinku_UltraSkill_Rage`) requests its damage actors at 3.450 s and 4.450 s, with cancel grants at 5.300 s (Move/AnySkill/Jump).
- **Multi-target AoE (`shinku.aoe_all_in_range_dummy_v1`):** Shinku High-Speed Breach and Crimson Fury deliver their full packet trains to all living scenario-declared dummies under the all-in-range dummy contract: by scenario definition all declared dummies are in range. See [recipients](#recipients) for delivery order. Spatial geometry, recipient caps, distribution and falloff remain unresolved.

## Action packets and owner effects

- GA_Shinku_Melee public primary packet is GE_Player_Shinku_Melee1_1_Damage. Native coefficients at Normal levels 1/8/9 are 0.182/0.312/0.337; category A/COSMOS metadata stays source-bound. Normal attacks do not activate Surging Crimson.
- GA_Shinku_Skill public primary packet is GE_Player_Shinku_Skill1_1_Damage. Native coefficients at Skill levels 1/8/9 are 0.173/0.296/0.320; category E/COSMOS metadata stays source-bound. Does not activate Surging Crimson; Rage Skill packets (`Skill1_Rage`, `Skill2_Rage`) are separate.
- GA_Shinku_UltraSkill public primary packet is GE_Player_Shinku_UltraSkill1_Damage. Native coefficients at Burst levels 1/8/9 are 0.185/0.317/0.342; category Q/COSMOS metadata stays source-bound. on_cast activates Surging Crimson (13 s duration) granting +30% DMG bonus (+60% at three-selection resonance_3), and +30% ratio at A6 applies to Scarlet Descent / Crimson Judgment / Dragonflame Verdict packets only.
- Ordinary GA_Shinku_Skill delivers Skill1_1, Skill1_2, Skill1_3 once each in listed order; native coefficients at Skill levels 1/8/9 are 0.173/0.231/0.796, 0.296/0.396/1.364, and 0.320/0.428/1.473. Child packets use the cast's effective talent coordinate and primary impact time as a tested timing hypothesis; animation intervals and travel are unresolved. Rage Skill packets remain separate.
- Initial Crimson Fury uses `UltraSkill1`, `UltraSkill2`, five `UltraSkill3` hits, `UltraSkill4` and `UltraSkill5`. The ATK ratios sum to 6.000/10.285/11.105 at levels 1/8/9. `GA_Shinku_UltraSkill.GALevelUpArray[0].LevelUpData.DamageGEList` supplies the order and the coefficient string gives the fivefold multiplier. The model uses the cast's effective talent and primary impact time for all nine packets.
- The description keys `GA_Shinku_UltraSkill2_des` and `GA_Shinku_UltraSkill3_des` refer to Crimson Judgment and Dragonflame Verdict. Both use `GA_Shinku_UltraSkill` as their native ability. In live scripts, each additional Burst input selects a follow-up during the [stance window](#burst-decisions-during-surging-crimson). Outside the corresponding phase, a [structured request](../../../../crates/content/src/simulation/tests/shinku_actions.rs) can select `UltraSkillPre_Rage_Damage` or `UltraSkill_Rage_Damage` as one direct packet. This does not emit the initial Burst train or refresh Surging Crimson.
- Resonance 3 activates at awakening >= 3 and adds +1 level to Melee, Skill, and UltraSkill, selecting native coordinate level + 1 without manual overrides.
- Canonical arbitrary awakening selections: Effect1 supplies 12% DEF ignore and Effect6 supplies the modeled ratio addition independently. Resonance_6 adds 15% DEF ignore and 10% crit at six selections; resonance_3 Surging damage and skill-level bonuses use count. Effect2 target resistance uses identity. Existing unsupported owner mechanics remain pending.

## Configured Rage ability grants

**Serialized source facts, not natural Rage admission.** The compact effect table (effect_parameters.jsonl) retains three native `AbilitiesGameplayEffectComponent` declarations. Every listed grant explicitly serializes `LevelScalableFloat.Value=1`:

| Carrier / component pointer | Ordered ability and InputID entries | Removal-policy label |
| --- | --- | --- |
| `Buff_Shinku_Rage` / `/3/Properties` | `GA_Shinku_Melee_Rage`: 0; `GA_Shinku_Evade_Rage`: 1; `GA_Shinku_Skill_Rage`: 2; `GA_Shinku_PerfectEvade_Rage`: **-1** | `CancelAbilityImmediately` for all four |
| `Buff_Shinku_UltraRage` / `/4/Properties` | `GA_Shinku_UltraSkill_Rage`: 3 | `RemoveAbilityOnEnd` |
| `Buff_Shinku_UltraRagePre` / `/3/Properties` | `GA_Shinku_UltraSkill_Rage_Pre`: 3 | `RemoveAbilityOnEnd` |

InputID -1 is a literal configured value, not a certified public input or a missing field. The regular Rage grants and the two Ultimate grants have different removal labels. Source availability does not settle input arbitration, effective levels, Rage spending, prerequisites, use limits, cancellation/removal delivery or packet timing. These remain in [unknown](#open-questions), independently of the existing direct follow-up packet hypothesis.

## Ordinary-hit Ultimate Energy

The current `shinku.ordinary_hit_energy_v1` adapter uses frozen per-packet ChargeAdd values; its independent packet totals are Melee 17.6, Skill 5.2 units for the listed modeled packet trains. Shinku uses the personal gauge rules above. Ordinary hit energy uses the shared peer distribution and recipient Charge Efficiency, carry, capacity, and overflow applied separately. Caller eligibility, positive-HP-loss gating, delivery-time recipients, and off-field continuation are tested hypotheses, not source-table facts. The two explicit follow-up packet rows have frozen ChargeAdd 0 and remain outside this ordinary-hit adapter.

Receipt: [`shinku-ordinary-hits.json`](../../../../reviews/q10-energy-ledger/shinku-ordinary-hits.json).

The [historical continuing-energy receipt](../../../../reviews/q10-energy-ledger/shinku-continuing-energy.json) records the former 100-energy model. The [current rotation test](../../../../crates/content/src/simulation/tests/ordinary_hit_energy/owner_rotations.rs) checks the 60-point Burst cost, stack-scaled Watch energy, ally distribution, and the post-Burst Tidal Assault sequence.

## Implementation boundary

[`shinku/parameters.rs`](../../../../crates/content/src/characters/shinku/parameters.rs) supplies the consumed EffectFigure values.

- The live model selects Crimson Judgment and Dragonflame Verdict from Rage state. Native input arbitration remains unresolved. Branch1–Branch5 and Evade attacks are outside live dispatch.

## Open questions

- Native RageMove input arbitration, form-grant removal during an active action and charge or bean timer lifetimes remain unresolved. [Rage ability grants](#configured-rage-ability-grants)
- The public model binds the shown Normal, Skill, Burst and QTE gates. Native buffering, exact contact-pause composition, early direct swaps on ordinary actions and independently spawned actor behavior after cancellation remain unverified.
- Native Charge reaction predicates and packet eligibility remain separate from the ordinary-hit energy model.
