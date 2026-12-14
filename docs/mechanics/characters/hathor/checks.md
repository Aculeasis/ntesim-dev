# Hathor — checks and continuing rotations

[Combat reference](action-damage.md)

[Continuing kit checks](#continuing-kit-checks) · [Caller-timed Normal fixture](#caller-timed-normal-fixture) · [Caller-timed packet fixture](#caller-timed-packet-fixture) · [Ordinary-hit Ultimate Energy](#ordinary-hit-ultimate-energy)

## Continuing kit checks

The selected Hathor owner model is fully executable: ordinary Normal, unheld and
held Skill, intrinsic Gaze/GazeEx, Burst/Emergency, Cyclone spending/DEF/A4/ATK
cleanup, explicit combat leave/reentry, paid Dodge/Critical Riposte/qualified
Support, authored plunge, held Branch with its launchable BranchEnd and its
AirAttack fallback, and the B2 Remora dependency. Model rows are selected by
exact description; strict scenarios name every prerequisite a fixture needs.
No accepted fixture resets resources, buffs, cooldowns or pending deadlines at a
reporting boundary, and every fixture retains native aggregation plus seeded
replay; the AirAttack, Branch, lifecycle and secondary fixtures also retain
bounded JSON/binary WASM transport.

Legal A0 evidence uses `fork_wushoutieyu` R1 T1 with four-piece Street Boxer,
`add stats atk=420 atk%=0.95 hp=5600 cr%=0.30 cd%=0.60`, a 24,000,000-HP dummy
with DEF 1080/RES .2 and two continuing 100 s periods unless a bullet notes a
different fixture:

- [Normal clock](actions.md#normal-chain-and-contact-pauses), 234 packets,
  energy 100+209/500 with 301 overflow, Cycle 100+391/500 with 567 overflow.
- Tap/Power, 252 packets, Power 6 from 12 requested with 6 overflow,
  energy 100+103/250 with 382 overflow, Cycle 100+122/125 with 652 overflow.
- Gaze, 252 packets with real proximity generations and attack starts,
  retaining next deadlines at 100.5/200.5 s beyond each reporting boundary.
- Held Skill, 300 packets including 34 finite actor ticks and 20 End contacts.
- Burst/Cyclone, 230 packets, Power 16 granted/12 spent/3 overflow/1 current,
  energy 57+239/500 with 191 overflow, Cycle 100+167/250 with 538 overflow,
  stamina30 spent/recovered, exact Raging Flames E/Q zones and the Power 6
  Emergency snapshot4153.5 ATK.
- [Branch/fallback](transitions.md#held-branch-and-landing), 14 packets, two
  BranchEnd4.113 landings and two fallback AirAttack3213/2 contacts at h.5,
  exact 45.814 Charge/76.126 Cycle, ten10-point Strength spends 100 spent and
  fully recovered, four gates and the exact damage ledger.
- [AirAttack](transitions.md#airattack), 28 packets, energy 57+101/500,
  Cycle 94+499/500 and 60 stamina spent/recovered.
- [Combat lifecycle](transitions.md#combat-exit-and-reentry), 112 packets over
  two explicit battle episodes,10 Power granted/5 lost/5 current,
  energy 100+439/500 with 123 overflow.
- [Support](transitions.md#dodge-riposte-and-support):two QTE contacts at
  633462/1144235 in a separate 5 s Haniel/Hathor party fixture, Cycle spend 100
  and 8.2 owner Charge.
- [B2 Remora](action-damage.md#executable-b2-remora-dependency):twelve packets across two
  target-conditioned generations in a separate Hotori/Hathor scenario with
  live crit/Cycle costs.

`hathor_native_branch_fallback_keeps_two_continuing_periods_and_exact_resources`
selects the Branch, AirAttack, Tap/Power, Gaze, Burst, Cyclone, combat lifecycle
and secondary models simultaneously; the held-actor, Support, lifecycle and B2
fixtures add their own compositions. Each checked receipt preserves its source
coefficient/category and live ATK/CR/CE/DEF/RES zones, and every fixture
reconciles the damage ledger, continuing resources and seeded replay. These
checks cover the selected simulator model. Measurements of live animation and
game damage remain open.

## Caller-timed Normal fixture
Five admitted ordinary Normal inputs advance stages Melee1 through Melee5 with multiplicities 1,5,2,3,2 (thirteen hits). The chain loops, retaining native effective talent projection including resonance_3. Stamina and positional movement are not inferred from ordinary input execution.

The original bounded model used a two-second input gap and coincident packets at the caller's impact timestamp. The [current Normal clock](actions.md#normal-chain-and-contact-pauses) uses separate contacts and projected recovery, with stage progression on a queued input. The historical receipt records the caller-timed path. [`hathor-normal-chain.json`](../../../../reviews/q10-game-action-binding/hathor-normal-chain.json)

## Caller-timed packet fixture

These notes describe the caller-timed path. See [full-kit acceptance](#continuing-kit-checks) for the standard script path and its held Skill, Cyclone, awakening, and recipient rules.

- GA_Hathor_Melee public primary packet is GE_Player_Hathor_Melee1_Damage. Native coefficients at Normal levels 1/8/9 are 0.243/0.416/0.450; category A/LAKSHANA metadata stays source-bound.
- The frozen GE_Player_Hathor_Branch_Damage row has Normal-coordinate rates 2.400/4.113/4.442 at levels 1/8/9, category A, and ChargeAdd 12.0. The frozen GE_Player_Hathor_AirAttack_Damage row has rates 1.250/2.142/2.314, category X, and ChargeAdd 6.3. An explicit GA_Hathor_Melee packet input accepts either exact ID as one packet at the caller-selected impact time and Normal coordinate and leaves the ordinary chain unchanged. These inputs do not use the ordinary Normal/Skill energy rule; positive target-zero HP loss can grant their exact ChargeAdd once under the separate `hathor.branch_airattack_direct_packet_energy_v1` hypothesis. Its source/ally distribution, efficiency, carry, capacity, overflow and delivery-time ownership reuse the tested shared policy; native eligibility remains unresolved. With an explicit target break_profile, the separate shared UnbalValue-to-gauge hypothesis may subtract the packet's native UnbalValue; this does not establish Hathor-specific Break rules. The Branch tips row binds its damage GE but has Name=None; AirAttack is named in its tips row. These mappings do not establish native dispatch.
- GA_Hathor_Skill public primary packet is GE_Player_Hathor_Skill1_Damage, delivering a 3-hit packet train (two GE_Player_Hathor_Skill1_Damage plus one GE_Player_Hathor_Skill11_Damage). Native coefficients at Skill levels 1/8/9 are 1.000/1.714/1.851 per hit; category E/LAKSHANA metadata stays source-bound. The bounded model treats an unheld cast outside Emergency Delivery as granting 2 Express Delivery Power before the packet train. It does not model the held variant or the A1 first-hold grant. During Emergency Delivery, the base Aerial Command input is rejected because the native slot exposes the separate Cyclone Strike action.
- GA_Hathor_Skill2 is the distinct Redirect Skill: Cyclone Strike, which spends Express Delivery Power during Emergency Delivery. It is rejected by the bounded model because its native packet train, exact cost, timing, and A4 crit consumption are unresolved.
- GA_Hathor_UltraSkill public primary packet is GE_Player_Hathor_UltraSkill1_Damage, delivering a 3-hit packet train (two GE_Player_Hathor_UltraSkill1_Damage plus one GE_Player_Hathor_UltraSkill2_Damage). Native coefficients at Burst levels 1/8/9 are 0.962/1.649/1.781 for UltraSkill1 and 5.076/8.699/9.395 for UltraSkill2; category Q/LAKSHANA metadata stays source-bound. The bounded model starts Emergency Delivery for the frozen 5 s duration (+15% ATK), retains existing Power, and prevents modeled Skill Power gains for the duration. Switching away ends Emergency Delivery immediately and retains Power.
- Resonance 3 activates at awakening >= 3 and adds +1 level to Melee, Skill, and UltraSkill without manual overrides.
- Awakening passive effects modeled: A3 grants +15% damage bonus to non-boss targets; A5 grants +1% damage per Express Delivery Power stack up to 15%; A6 grants +30% Crit DMG during Emergency Delivery; resonance_6 grants 10% DEF ignore during Emergency Delivery. The caller-timed fixture isolates ordinary casts. The native source paths own the A1 first-hold grant, A2 natural-expiry grant and A4 Cyclone bonus.

## Ordinary-hit Ultimate Energy

The `hathor.ordinary_hit_energy_v1` policy uses frozen per-packet ChargeAdd values; its independent packet totals are Melee 22.301, Skill 8.499 units for the listed modeled packet trains. The modeled distribution is 1/1 to the source and 3/5 to each eligible ally, with recipient Charge Efficiency, carry, capacity, and overflow applied separately. The direct Branch/AirAttack input has its own hypothesis and is excluded from those ordinary totals. Caller eligibility, positive-HP-loss gating, delivery-time recipients, and off-field continuation are tested hypotheses, not source-table facts.

Receipt: [`linko-skia-hathor-ordinary-hits.json`](../../../../reviews/q10-energy-ledger/linko-skia-hathor-ordinary-hits.json).

Direct-input energy receipt: [`hathor-direct-packet-energy.json`](../../../../reviews/q10-energy-ledger/hathor-direct-packet-energy.json).

### Zero-start continuing rotation

The checked A0 slice uses four five-input Normal chains, two unheld Skills, one 100-energy Burst, then a fifth Normal chain after the spend. All 74 damage packets are checked in order; the 71 ordinary Normal/Skill packets use the existing energy hypothesis. With 1000 ATK, zero bonuses, and a 0.5 defense multiplier, the independent total is 31,110.275 (five Normal chains 19,070; two Skills 5,142; Burst 6,898.275). Burst damage samples the modeled Emergency Delivery +15% ATK; this field expires before the continuation. ChargeAdd reaches 106.202 before Burst: 106 whole energy is generated, 6 overflows at capacity 100, and the Burst spends 100. The continuation ends at 22 energy with 503/1000 carry; each other living recipient ends at 77 with 509/5000 carry.

Inputs use the tested 800 ms Normal recovery, 1.2 s Skill recovery/6 s cooldown, and 2 s Burst recovery. The 36 s NTE rotation, Rust request, source/ally packet ledgers, observations, aggregation/replay and native/WASM/Worker output are checked together. This establishes only the named ordinary chain/unheld Skill/Burst sequence and existing energy, packet, and Emergency Delivery hypotheses; natural alternate Skill/held modes, native eligibility, packet timing, readiness waiting and other kit gaps remain open. Receipt: [`hathor-continuing-energy.json`](../../../../reviews/q10-energy-ledger/hathor-continuing-energy.json).
