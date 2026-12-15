# Hathor — Cyclone, field changes and alternate actions

[Combat reference](action-damage.md)

[Cyclone costs and stages](#cyclone-costs-and-stages) · [Combat exit and reentry](#combat-exit-and-reentry) · [Dodge, Riposte and Support](#dodge-riposte-and-support) · [AirAttack](#airattack) · [Held Branch and landing](#held-branch-and-landing)

## Cyclone costs and stages

`hathor.cyclone_v1` composes the Burst/Power clock with canonical Skill
replacement during live Emergency. Each stage input spends actual Power 1/2/3
at commitment, without refund. Ordinary Skill CD continues hidden underneath
and restores before equal-time ordinary admission at Emergency expiry. No
Power means a diagnosed input, never Tap fallback. The source-owned child
packets retain `GA_Hathor_Skill2`, E category and ordinary purchased Skill
talent plus resonance, rather than the grant's literal level 1.

Seven Skill5, Skill6/7/8 and Skill9/10 contacts use the selected source
coordinates and connected owner pauses above. Integer-microsecond transition
gates are 1.343016/1.450007 s; final stage recovery 1.627516 s gives a 4.420539 s
connected chain. Quantization explains the approximately1 µs difference from
the analytical source-coordinate total. A late input must remain inside the
projected source window; outside it, ordinary recovery applies.

Source Skill.1 notifies1.066650/1.366748 s occur after the first two packet
trains. Positive applied HP damage plus that marker increments A4 once per
stage, including AoE; stage 3 increments at successful completion. Each stage
uses its captured previous count at+.25 CR per success, with sampled probability
saturating at 100% and the source counter capped10. Receipts retain nominal
additive CR above 1; saturated hits consume no RNG draw. Zero-damage contacts cause no success or
pause; interruption before the success marker gives no increment. Actual
equal-time markers precede explicit SettlementAndDeath interruption.

An admitted stage installs+100% own base DEF until real completion or
interruption/field exit/death. Independent before-DEF incoming checks start
from base 1000, static+.50 and flat100: DEF 1600 yields 403 HP from raw 1000 at
dummy level 80; Cyclone DEF 2600 yields 293. An equal-time incoming hit precedes
an explicit interruption, while a recovery boundary removes DEF before that
time's hit. No outgoing scaling or immunity is inferred.

At Emergency expiry, state admission/A4/A6/R6 end immediately. If a Cyclone is
in progress, only its captured base-ATK modifier remains until the earlier of
real completion or two seconds; explicit interruption removes it sooner.
Connected pauses discovered after state expiry reproject pending ATK expiry
against that same original safety bound, rather than freezing an early finish.
`hathor_emergency_state_end` and `hathor_emergency_end` distinguish these
deadlines. Cooldown restoration occurs once and cannot overwrite a later
ordinary cast. Spending to zero leaves the admitted stage and ATK snapshot
intact. Gaze/world/resource timers continue throughout.

In each 100 s period of the [A0 rotation](checks.md#continuing-kit-checks), Cyclone starts its stages at 55, 56.343016 and 57.793023 s, followed by paid Dodge and Riposte at 75 and 76 s. Emergency raises ATK from 2974.5 to 4153.5. Raging Flames gives stage multipliers of 1.40/1.45/1.45 and 1.35 for Burst. Across both periods, Burst spends 200 Energy and Riposte lands four hits.

## Combat exit and reentry

`hathor.combat_lifecycle_v1` composes the Gaze/Power and Burst clocks with
explicit alternating combat leave/reentry. Exit cancels owner montage/mark
events, Emergency including pending ATK and Cyclone DEF, drains current Power
without a positive-delta award, and clears the A1 once-per-battle marker/A5
earned count. Power's exact simulation-wide ledger records that loss as a
spend with a distinct `hathor_power_combat_exit` reason. Energy, Cycle,
ordinary cooldowns and RNG continue. Exit before Tap's CD marker preserves
the actual 3 s cancellation cooldown; reentry does not reset it. No action or
Power generation is allowed outside combat, including a later equal-time
B4 reward callback queued by a hit before exit. Field exit/report boundaries
retain battle markers; defeat alone still preserves A1/A5 within that battle.

Reentry starts unmarked5 s proximity accumulation from the latest authored
dummy proximity value, including changes made while Hathor was out of combat.
It cannot replay a past attack or reset another party Hathor. Stored deadlines
and generation checks reject stale timers; exit/death removes pending owned
mark events. Every next Gaze deadline is retained even beyond the horizon and
reported as `hathor_gaze_deadline`; no background event beyond the horizon is
queued. The continuing main fixture explicitly checks95.5→100.5 and
195.5→200.5, preserving the phase across its 100 s reporting boundary.

Two full holds in separate A1/A5 battles give 54 contacts and 12 Power (6 lost on exit, 6 retained, no overflow). A5 gives +0.06 in each battle. At 1000 ATK, level 8 and DEF factor 0.5, each first Power tick deals 50509/100 noncritical damage. Power grants 60 Energy and packets grant 67 + 169/250, totaling 127 + 169/250 with 27 overflow at capacity 100.

The [A0 combat lifecycle example](checks.md#continuing-kit-checks) uses two battles with unchanged stat zones. The main rotation crosses the reporting boundary without a combat reset.

## Dodge, Riposte and Support

`hathor.secondary_actions_v1` requires the accepted combat lifecycle and
Cyclone models. Shared stamina pays 15 per front/back Dodge with its own
cooldown/recovery gate. One paid Critical Dodge or explicit parry during the
living active Dodge window arms one response; a canonical Normal consumes
that permission into two native Riposte contacts at 341403/649874 source us.
Their recovery is 1183548, with immediate Skill/Jump cancellation. No caller
can directly manufacture an unpaid response. The October expansion's
`GA_Hathor_Evade` montages supply front/back ordinary recovery at 380873/382399
µs, Skill at input commitment and Jump at 82544/164091 µs.
`GA_Hathor_PerfectEvade` uses separate front/back recovery at 996277/1009564 µs,
Skill at 267501/331208 µs and Jump at 82544/0 µs. The montage transition into
Riposte has a frame rule and a trigger delay with unresolved native
arbitration. A ready response follows selected Dodge recovery. The separate
`MeleePre` routes from Dodge and Riposte retain the ordinary Normal fallback
pending the native delay and buffer rule. `Falling` markers do not establish
an authored Plunge input gate.

Direct swap uses the explicit `BP_CantChangePlayerNS` durations for QTE and
Burst and the Branch rule below. Normal, AppearMelee, Dodge, Riposte and ordinary
Plunge keep the selected completion fallback. The provisional Tap switch coordinate is 1057816 µs. ShortEnd and PowerEnd use
the modeled hold release plus 766680 and 1833415 µs respectively. Cyclone 1–3 use
1582164, 1833353 and 1248400 µs. Each value comes from the variant's Jump marker
and projects through the original cast clock. Native switch timing remains unresolved. Switch cooldown and
cinematic release remain separate from these owner coordinates.

### Incoming damage windows

The [simulator ignores these client immunity windows](../../shared/incoming-damage-harness.md#scope-of-scripted-hits).

The `HTGAComponent_AddOrRemoveGE` bindings use [exclusive immunity deadlines](../../shared/incoming-damage-harness.md#immunity-and-field-exit).

- `GA_Hathor_Evade` and `GA_Hathor_PerfectEvade` preserve the standard Dodge timers through same-field cancels.
- `Hathor_PerfectEvadeAtk` grants `Buff_ExtremeEvade_Property_Long` on `Melee.3` at entry. Cancellation or `Common.EndAbilitySkill` at 1.133057 montage seconds removes it if still active. A Riposte at 1 s protects through 1.999999 s.
- `GA_Hathor_QTE` component 5 inherits `GA_QTEBase` component 8. Replacement or `Common.EndAbilitySkill` ends immunity at or before 1.549845 montage seconds (1.549845 + 0.32 + 0.033 = 1.902845 s with both pauses). `EndAbilitySkill1` at 1.4340619 s belongs to the actor handler.
- `GA_Hathor_UltraSkill` component 7 removes the same effect at interruption or [cinematic release](action-damage.md#relative-combat-timer-binding), 4.518597 s on a fresh cast, before switch at 4.522841 s and recovery at 4.530561 s.

### Riposte rewards and Support contacts

The first actual positive Riposte contact requests 1 Power and starts a
nonrefreshing5 s reward gate. Its second packet and AoE recipients cannot
repeat that reward. Gate admission precedes the deferred resource callback,
so A5 cannot change later recipients of that same packet; it can affect the
second packet. Emergency/cap rejection still consumes the reward gate.
Field exit clears response permission but retains that gate. Explicit combat
exit resets both. Deferred Riposte/B4 rewards capture battle identity and
cannot cross equal-time exit/reentry into a new battle.

Only an engine-qualified switch creates Support: two QTE contacts at 633462
and 824235 source us, recovery 1350067 and switch gate1210463. Native QTE1
preserves 400000 real us at rate .2, QTE2 preserves 33333 at rate .01: second
contact1144235, recovery 1703067 and switch 1563463 when connected. These
constant intervals are read from the cached native GE assets; they also transform later actions if
interrupted mid-pause. These are owner-local pauses. An ordinary unqualified
switch changes field control without starting an attack.
Riposte uses purchased Normal plus R3; purchased QTE is unchanged by R3.
Positive packets grant their own exact Charge/Cycle once per causal group.

At 1000 ATK the two [Riposte contacts](../../../../crates/content/src/simulation/tests/hathor_secondary.rs) deal 582.5/1114, or 629.5/1203 with R3. In the [Support example](checks.md#continuing-kit-checks), Psyche → Lakshana triggers Stain. The switch spends 100 outgoing Cycle and the two hits give 8.2 Charge. Off-field Bit Game adds 10% of base ATK to the active recipient, giving `2974.5 + 131 = 3105.5`.

## AirAttack

`hathor.airattack_v1` composes grounded secondary controls with the shared
explicit stamina account. A falling Normal requires positive current Strength;
this is an admission predicate, without an upfront ten-point payment. Authored
`plunge_inputs` provides real airborne time and normalized height h. The one
native X landing packet scales by 1+h, using Normal talent plus R3. Contact is
116417 source us after actual landing, recovery 584348 and Jump 484688; the
AirAttack.2 marker does not create another hit. Switch uses full landing
recovery. Inherited owner dilation transforms source costs/landing animation,
while the explicitly authored real landing time remains a world deadline.

The retained native `Hathor_AirAttack` and `Hathor_AirAttack1` sections both
have entry0..0.45 and a self-loop0.45..0.95. Thus the repeating span is 0.5 s,
while 0.95 s is the montage endpoint. `StrengthCost` sits at source 0.6166667:
costs execute at 616667+500000*n source us, rather than every0.95 s. This
clarifies the selected timing shorthand below. Branch's separate 1.5-origin loop has no
such stamina notify. No cosmetic transforms or source payload enter runtime.

Each actual loop callback spends up to 10×declared use efficiency and resets
the shared 2 s recovery gate, conserving the exact account even on exhaustion.
Strength<=10 enters landing immediately at airborne entry or after a cost.
Authored landing precedes an equal-time cost. Source 35 with zero recovery
therefore pays 10 at 616667/1116667/1616667, reaches 5, and lands early: its
single impact is 1733084. Initial 1..10 lands without cost; zero rejects before
admission mutation. At efficiency 2/current 15 the actual payment is 15, then
one landing. All unissued callbacks/impact cancel on interruption, field exit,
death or combat exit; actual spending remains. Pending costs are scheduled
one deadline at a time and bounded by landing and the scenario horizon.

At 1000 ATK, heights 0/0.5/1 give 1071/1606.5/2142 damage. R3 gives 1157 at height 0. A positive landing grants 6.3 Charge and 10.4 Cycle once across all targets. Zero damage grants neither. Interrupting QTE during its 0.2-rate interval delays the next cost to 1603437 µs while preserving landing at 1800001 µs and contact at 1916418 µs.

In the [A0 rotation](checks.md#continuing-kit-checks), each 15 s period includes one landing and 13 Normals. Neither Energy nor Cycle overflows. At 2974.5 ATK, height 0.5 and a 1.25 gear multiplier, noncritical damage is `5949 × 3213/4000 = 4778.53425`.

## Held Branch and landing

The public source binds these same typed inputs with
`hathor attack[hold=1.5s,launchable=true,landing=2s]`, or
`launchable=false,landing=3s,height_bonus%=0.5` for fallback. Height defaults to 0;
landing is a positive real duration from command admission, not a guessed motion
trajectory. Launchability is an explicit input assumption, not a target catalog
lookup. Both choices require the authored hold and the explicit shared stamina
profile. `hathor swap[hold=0.6s,launchable=true,landing=2s]` binds the entry
Branch to the real switch command; implicit switches preceding an ordinary
held Normal retain the hold/Branch on that Normal's actual index. Native owner
admission owns all reached-stage gates, costs and cancellation rules.

Source inputs use the same clocks and owner rules from initialization, including off-field Power, Gaze and Remora. Dummy observations and combat exits require explicit inputs.

- In the [two-dummy example](../../../../crates/content/src/simulation/tests/source_branch.rs), two launchable and fallback cycles give four BranchEnd and four fallback hits for 40 stamina. Normal first connects at 216746 µs and landing occurs at 2000000 µs. Two 5 s held Skills give 54 contacts each, with the second cast's first tick at 17936667 µs.
- [Two five-stage chains](../../../../crates/content/src/simulation/tests/source_directions.rs) give 26 contacts and 44 + 301/500 Energy. First impacts occur at 216746 and 5187188 µs. Front and back Critical Dodge responses share the five-second Power gate. A second reward requires waiting for expiry.
- At unit efficiency, QTE grants the owner 8.2 Energy and each living peer `8.2 × 3/5 = 4.92` once across recipients. Remora-end and timed Charge grants retain separate attribution with Chaos and Chiz.

`hathor.branch_v1` composes the ordinary Normal clock and the AirAttack
fallback with authored Normal/entry holds. A hold opens Branch only when its
declared duration strictly exceeds the source lower bound of the reached
stage:1.3 s for Melee1,0.5 s for Melee2/3,0.9 s for Melee4,0.6 s for Melee5 and
0.5 s for the automatic entry Normal. That lower bound is the causal gate. At
the gate, contacts of the interrupted stage that have not yet been delivered
are cancelled while already delivered contacts remain. The Branch lock starts
at admission, extends the owner lock to the gate when ordinary recovery ends
earlier, rejects Skill/Burst until it ends, and clears on every end/cancel.

A launchable dummy follows Branch/BranchLoop without a separate Branch stamina
cost until the authored real landing, then receives exactly one BranchEnd
contact at that instant with the Normal talent/R3 coefficient 4.113, category
A, Charge 12/Cycle 20/Break 2.4, recovery 737229 and Jump 549863 before its
connected owner pause over 83.333 ms (curve(0,.3),(.016666,.03),
(.1,.03),(.216666,1)). Integer deadlines round up: a continued Normal at
2815813 is accepted one microsecond after the 2.815812 s analytical boundary.
The gate and landing are reported as `hathor_branch_gate` and
`hathor_branch_landing`.

The retained October `Hathor_Branch` has a `BP_CantChangePlayerNS` state from
entry through the end of the repeating BranchLoop section at 1.633333 montage
seconds. The model forbids direct swap while either section is reached. The
authored launchable landing leaves that section and uses BranchEnd completion
as the swap fallback. The native handling of the lock at the repeat seam and
the 0.97 s `OnLanded` check remain unresolved. The 753203 µs BranchEnd marker
is `BreakSkill_Move`.

A non-launchable dummy transitions at branch progress 0.52 into the AirAttack1
fallback loop, reported as `hathor_branch_fallback`. The first
10×use-efficiency Strength cost is at fallback+616667 actor microseconds, then
every+500000. Strength<=10 lands immediately at entry or after a cost; an
authored real landing wins over an equal-time cost. Fallback landing emits one
AirAttack packet scaled by 1+declared height after 116417 actor microseconds,
recovery 584348 and Jump 484688. Direct swap is blocked until the fallback
transition leaves the Branch montage, then keeps the prior immediate swap
policy during the AirAttack1 loop. After fallback landing, swap uses ordinary
completion. Actual costs are capped by
available Strength and conserve the shared exact ledger with its 2 s recovery
gate; interrupt, switch, field exit, combat exit and death cancel unissued
Branch contacts or fallback costs and impacts without refunding actual spends.
Every packet settles once across all recipients, and no geometry, knockback
direction or automatic target motion is modeled.

Entry Branch binds the automatic owner entry Attack through the qualified
`SwitchActor` command index, not an `InvokeAbility`; the generic Baicang and
Blackbird hold validators skip that index so the owner-specific validation
still requires the SwitchActor targeting Hathor, its authored hold, a
stationary unreserved input, a positive landing time and height in0..1.

The [A0 Branch rotation](checks.md#continuing-kit-checks) pairs a launchable Normal Branch with a fallback landing in each of two 100 s periods. The separate entry Branch example reaches its gate at 0.533333 s. Delivered stage contacts persist through the stage-two gate. Equal-time landing takes precedence, and low Strength can force immediate landing.
