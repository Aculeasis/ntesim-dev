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

The legal A0 native fixture now adds a full chain at 55/56.343016/57.793023 s
in each of two 100 s periods, plus paid Dodge/Riposte at 75/76 s:230 total contacts,
exact compiled ATK 2974.5 and
Emergency ATK 4153.5. Raging Flames stages use additive zones1.40/1.45/1.45
versus Burst1.35, independently checked per packet. Power requests 16, spends 12,
clips3 and finishes 1; final energy 57+239/500 with 191 overflow and 200 spent,
Cycle 100+167/250 with 538 overflow. Paid Dodge spends/replenishes 30 stamina.
Native aggregation/seeded replay and JSON/
binary adapter checks preserve the continuing ledgers. Rust checks also cover
insufficient/zero Power, three-dummy A4 deduplication, zero rounded damage,
late-state ATK-only retention and its 2 s safety bound. See [combined checks](checks.md#continuing-kit-checks) for the full rotation.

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

Independent A1/A5 checks use two full holds in two battles:54 contacts,
12 Power granted,6 lost at exit and 6 current, without overflow. A5 is+.06
in each battle, never+.12; each first Power tick is 50509/100 noncrit at
ATK 1000/level 8 and DEF .5. Total energy 127+169/250 conserves60 direct Power
energy plus 67+169/250 packet energy, with 27 overflow at capacity100.
Separate checks cover canceled early Tap, out-of-combat admission, exact
cooldown restoration, pending-Cyclone cancellation and mark rearm/proximity.

The legal A0 native lifecycle fixture has112 Normal/Tap/held contacts over
two explicit battle episodes. It reconciles 10 Power granted/5 lost/5 current,
energy 100+439/500 with 123 overflow, unchanged live stat zones and exact native
aggregation/seeded replay. JSON/binary WASM preserves combat receipts and
future Gaze deadlines. This reset fixture supplements the main two continuing
periods, which deliberately contain no combat reset. See [combined checks](checks.md#continuing-kit-checks) for the full rotation.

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

Independent Rust checks cover two-contact damage 582.5/1114 at ATK 1000,
R3 values629.5/1203, AoE-before-A5 settlement, exact 5 s eligibility, rejected
Emergency awards, zero rounded damage, paid cancellation, source control
boundaries, continuing dilation and stale battle callbacks. Legal native
Support checks both packets,8.2 Charge, outgoing 100 Cycle spend, live
Psyche→Lakshana Stain and off-field Bit Game's+.10 baseATK for the active
recipient (2974.5+131=3105.5). The main two-period native fixture includes four
Riposte contacts and continuing ledgers; native aggregation/seeded replay
and bounded JSON/binary WASM transport retain the same causal result.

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

Independent Rust checks bind damage 1071/1606.5/2142 at ATK 1000 and h0/.5/1,
R3 damage 1157 at h0, actual causal costs, exact early recovery, equal-time
landing, AoE resource deduplication and zero rounded damage. A QTE interrupted
inside its .2-rate interval delays the next source cost to 1603437 while keeping
the authored real landing 1800001 and contact1916418. Positive connected
landing grants 6.3 Charge and 10.4 Cycle once; zero damage grants neither.

Legal A0 native acceptance supplements the main 230-contact scenario with two
continuing 15 s periods:28 contacts (two landings plus 26 Normals), energy 57+101/500,
Cycle 94+499/500, zero overflow and 60 actual stamina spent/recovered. Compiled
ATK 2974.5 and the additive 1.25 gear zone give AirAttack h.5 noncrit
5949×3213/4000=4778.53425. Native aggregation/seeded replay and bounded WASM
JSON/binary transport preserve the result. See [Held Branch](#held-branch-and-landing) for the fallback.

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

The source party projection selects native clock, Power, Gaze, held Skill,
hybrid Burst, combat, Cyclone, secondary and Remora dependencies before any
owner instruction, including off-field initialization. Ordinary inputs use the
same clocks; Branch additionally selects AirAttack and Branch. This does not synthesize dummy observations or
combat exits. [Rust source checks](../../../../crates/content/src/simulation/tests/source_branch.rs)
retain two launchable/fallback cycles across two dummies (four BranchEnd and
four fallback receipts,40 actual stamina spent), first Normal contact216746 µs,
first landing 2000000 µs, explicit/implicit switch indexing, reached-gate failure
and native replay. Two finite5 s held Skills retain 54 contacts per cast across
two targets, with the second first tick at 17936667 µs and no resource reset.
Ordinary source checks in `simulation/tests/source_directions.rs` retain two
five-stage Normal chains/26 contacts, first impacts216746/5187188 µs, energy 44
plus 301/500 carry and native replay. Front/Back paid Critical Dodge/Riposte
cycles retain the separate five-second Power-reward carrier: short-spaced
cycles grant one Power, while longer explicit waits admit the second reward.
At unit Charge Efficiency, qualified native Support keeps both QTE contacts and 8.2 owner packet energy;
each living peer receives `8.2*3/5=4.92`, once across AoE recipients. Native
Chaos/Chiz CLI checks retain these packets/ledgers alongside their independent
Remora-end and timed Charge channels, with independent report attribution.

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

Independent Rust checks cover the stage contact plus one BranchEnd, deliveredcontact retention at a stage-two gate, fallback authored landing/height,
equal-time landing precedence, immediate low-Strength landing, the entry
0.533333 s gate, reached-stage hold validation, switch/interrupt/death
cancellation, fallback interruption keeping only actual spends, three-dummy
resource deduplication and two continuing cycles without reset. The legal A0
native fixture below executes two 100 s periods with a launchable Normal Branch
and a non-launchable fallback: fourteen connected packets, exact
45.814 Charge/76.126 Cycle, ten actual 10-point fallback spends (100 spent and
fully recovered) and four gates. Native aggregation and seeded replay reconcile
the same receipts and continuing resources.
