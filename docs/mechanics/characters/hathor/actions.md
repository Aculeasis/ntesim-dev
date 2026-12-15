# Hathor — action sequences

[Combat reference](action-damage.md)

[Normal chain and contact pauses](#normal-chain-and-contact-pauses) · [Tap Skill and Power](#tap-skill-and-power) · [Gaze](#gaze) · [Held Skill](#held-skill) · [Burst and Emergency](#burst-and-emergency)

## Normal chain and contact pauses

The five stages of `hathor.ordinary_clock_v1` have 1/5/2/3/2 contacts. A packet that removes HP can generate resources and pause the owner once, regardless of recipient count. Later hits and recovery follow the same clock. Combat time, resource carry and world systems continue.

| Section | Pause duration | Rate |
| --- | ---: | --- |
| Melee1, Melee2, Melee3 | 33.333 ms | 0 after a 16.666 ms onset delay |
| Melee2_1 | 16.666 ms | 0 |
| Melee4, Melee4_1 | 33.333 ms | 0 |
| Melee4_2 | 50 ms | Near-zero native rate rounded to 0 integer PPM |
| Melee5 | 16.666 ms | .01 |
| Melee5_1 | 133.333 ms | Integrated native curve |

Each coordinate rounds to whole microseconds. Recovery occurs at the first representable deadline that reaches the projected offset. Connected stages recover after 1.134310, 1.517336, 1.317210, 1.867414 and 2.388345 s respectively, totaling 8.224615 s. See [input windows](action-damage.md#action-timing) for continuation. Field exit and interruption reset the chain and cancel unissued contacts.

### Normal chain checks

In the [continuing rotation](checks.md#continuing-kit-checks), A0 Hathor with Raging Flames T1 and four-piece Street Boxer has 5949/2 ATK and 49/100 CRIT Rate. Nine chains per 100 s period give 234 packets over two periods.

## Tap Skill and Power

`hathor.tap_power_v1` requests two Power at .283333 s and starts the 16 s cooldown at .300073 s. The three contacts use the following clocks on a fresh connected cast.

| Packet | Montage offset (s) | Actual impact (s) |
| --- | ---: | ---: |
| Skill1 | .516245 | .516245 |
| Skill1 | .699503 | .732420 |
| Skill11 | .916369 | .982202 |

Skill1 and Skill11 integrate their curves over 33.333 ms and 83.333 ms respectively. Projecting each coordinate in integer microseconds gives recovery at 1.577961 s. Interruption before the marker starts a three-second cooldown at interruption. At or after the marker the original cooldown continues. Interruption cancels unissued contacts and notifies. Earlier gains, Power and the running world cooldown persist across field exit.

Power is an exact 0..6 pool. Each actual accepted positive delta grants 5 direct
self energy per unit through `hathor_power` receipts, without Charge Efficiency
or teammate sharing. Excess requests remain in the Power overflow ledger and
pay 0. A5's separate lifetime earned counter increments only by accepted deltas,
cap 15; spending/loss cannot turn it into the current balance. Source death
drains current Power and retains that earned count; `hathor_power_death`
identifies this loss in trace, separately from any future Cyclone payment.
Breakthrough4 own applied-damage kills enqueue1 Power per real target death
after the causal AoE settles, so A5 cannot retroactively change sibling
recipients. Another owner's kill, a zero-loss packet and lower breakthrough
cannot pay this passive. The shared death observer includes owned Break damage
on and off field; another owner's reaction kill cannot credit Hathor.

Native source binds `start_power` to an integer0..6 preload (default 0),
before combat-entry effects. It sets the actual Power pool and Emergency
snapshot input without granting energy, incrementing A5 earned Power or using
A1's first-held reward. `.hathor.res.power` reads the settled pool;
`.hathor.emergency_delivery.active` uses the same native half-open admission
predicate as actions. `source_power` checks two continuing taps with Power 5/6:
only one accepted unit in the first case pays 5 direct energy, independent of
Charge Efficiency and teammate sharing; both later taps overflow at cap.
Queries preserve complete seeded reports and direct native replay. The live source runner reaches the selected held Skill and Cyclone paths.

Add taps at 0/20/40 s and start the nine chains at 2/11/22/31/42/51/60/69/78 s each period. Of 12 requested Power, only the first six fit, granting 30 direct Energy in the first period. See the [Normal and Tap totals](checks.md#continuing-kit-checks). The Burst/Emergency model binds A3 against each hit recipient.

## Gaze

`hathor.gaze_v1` composes the Tap/Power
model with intrinsic ordinary Gaze and selected A2. Each [selected dummy](action-damage.md#recipients)
accumulates five unmarked seconds of proximity, then carries a nonrefreshing
five-second generation. Consumption/expiry requires a fresh five-second accumulation;
field exit preserves both timers. Explicit proximity changes reset accumulation,
while an existing generation retains its original expiry. Source/target death clears
its generations without a natural-completion award. The timers use World time.
`Buff_Hathor_Gaze_AddSkill` starts a one-second periodic request
without an immediate tick. `Buff_HathorAnger_Gaze_Stack` triggers at five stacks
and removes one stack on its 1.2 s expiry. The continuous five-second interval
is a model for sustained proximity. Native polling alignment and partial stack
decay across a brief absence remain unresolved.

Typed `dummy_combat_events` declare anonymous-dummy `attack_start` observations,
with target and living party-recipient indices, or `proximity` eligibility changes.
An attack start consumes one ordinary generation for one requested Power even when
no damage event follows. A2 alone pays one on natural expiry. Expiry precedes a
same-time attack; a proximity change precedes accumulation completion. These inputs
contain no enemy identity, skill definition, damage producer or autonomous AI.

Adding attack starts at 9.9, 109.9 and 119.8 s to the [Normal and Tap rotation](#tap-skill-and-power) consumes Gaze only at 9.9 and 119.8 s. The mark has expired by 109.9 s. Of 14 Power requests, 6 fit and 8 overflow. Energy and Cycle totals stay unchanged. See [Held Skill](#held-skill) for Five-Star Tracking.

## Held Skill

`hathor.held_skill_v1` composes those
Normal/Tap/Power/Gaze models with canonical stationary unreserved Skill holds.
Below .22 s selects Tap; otherwise total hold caps at 5 s. Actual actor birth is
.686667 and real ticks begin.936667 every.25 s strictly before release. Full hold
emits17 ticks and 10 separate PowerEnd contacts. Release<=1 s uses ShortEnd's
three contacts and one tap2 request, including a release with no actor tick.
Release coincident with a would-be actor tick cancels that tick. No empty.5 s
actor-table entry adds another train.

Each retained packet row consumes only native thirteen-level ATK coefficients,
category/type, Charge/Cycle/Break and fixed-crit fields. Power ticks cause no
owner pause; the ten Skill2/3/4 End contacts each use 16.666 ms at .01. Under the
integer coordinate/curve model, full recovery is 7.214817 s; ShortEnd recovery is
release+1.294583. CD starts 16 s from .236652 if that held marker occurs before
release; otherwise ShortEnd supplies release+.016368. Once started it never
restarts at section transitions. Interruption cancels unissued ticks/contacts
and notifies, preserves actual rewards and retains the selected 3 s/started 16 s
CD rule. The first actual birth with selected A1 requests 6 once per battle,
marking it used even at cap; field exit/death/reporting periods do not reset it.
See [combat exit and reentry](transitions.md#combat-exit-and-reentry) for the reset rule.

Each actual actor tick applies enhanced Gaze even if its packet rounds to 0 HP
loss. It replaces ordinary Gaze without natural-completion rewards; repeated
ticks retain the first five-second expiry. Selected A2 alone pays 3 on that
natural expiry. A qualifying attack start or positive explicitly dummy-attributed
incoming HP/shield contact removes the enhanced generation before requesting3,
so a single attack-start/contact pair cannot pay 6. Zero/unattributed incoming
events and paid HP costs do not qualify. After consumption a later real actor
tick may create a new generation; after release no ghost timer can do so.
`incoming_dummy_sources` explicitly binds incoming event indices to anonymous
dummy indices, retaining separate incoming HP/shield receipts and replay inputs.

In each 100 s period, keep nine Normal chains, tap at 0/40 s, hold at 20 s and declare an attack start at 25.5 s. Across both periods, 6 of 14 Power requests fit. Energy ends at 100 + 9/100 with 433 overflow and Cycle at 100 + 227/500 with 737 overflow. See [combined actions](checks.md#continuing-kit-checks) for the packet breakdown.

## Burst and Emergency

`hathor.burst_emergency_v1` adds
canonical100-energy Burst/CD 15, with the state event at 1.499991, two collision
contacts 2.483287/2.883287 and landing 3.816348; recovery 4.530561. There is no
immediate collision tick. Emergency starts at the state event.
It captures actual then-current accepted Power n as+.15*n base-ATK%, and the same
owner stat provider supplies outgoing damage and live-source ATK queries. It never
multiplies compiled final ATK by 1+.15*n or recomputes after Power loss. A late gain
before the state marker counts; a rejected gain during Emergency cannot raise it.
Source field exit/death ends the snapshot immediately.

The simulator selects the hybrid duration from `Calc_Hathor_AngerActiveDuration`.
The five-second countdown starts at initial Burst recovery, or at an earlier
interruption after state application. A fresh uninterrupted cast therefore
expires at 4.530561 + 5 = 9.530561 s. The [shared cinematic pause](../../shared/clocks-and-action-timing.md)
also affects other World timers. The additional suspension through recovery
applies only to Emergency. Actual state expiry removes ATK/A6/R6 before
equal-time damage. An active Cyclone has a separate [ATK retention rule](transitions.md#cyclone-costs-and-stages).

Power-generation requirements reject before entering the pool during Emergency,
recording requested/accepted 0 as `hathor_power_rejected`, with no energy/A5 award
or deferred delivery. The actual Gaze generation is still consumed and ordinary
proximity continues. Pool `granted`/overflow describe admitted grant requests and
cap clipping; rejected state-ineligible attempts remain distinct in trace. A3
adds .15 damage bonus when the particular recipient is non-Boss. A6 adds .30 CRIT damage and R6 adds
.10 DEF ignore only while the state is live. Private owner admission receives
actual combat time, including at an equal-time expiry.

At 3,000 static ATK and 1,000 base ATK, two Power stacks give 3,300 ATK. At six Power and 1,310 base ATK, Emergency raises 2,974.5 to 4,153.5. Raging Flames applies a single 1.35 damage multiplier before DEF 0.5 and RES 0.8.

Without Cyclone spending, two consecutive 100 s periods at A0 (five Normal chains, taps at 0/20 s, hold at 40 s, explicit start at 45.5 s and Burst at 50 s per period) give 202 contacts. Of 14 Power requests, 8 overflow and 6 remain. Energy ends at 22 + 341/500 with 132 overflow and 200 spent. Cycle ends at 100 + 331/500 with 440 overflow.
