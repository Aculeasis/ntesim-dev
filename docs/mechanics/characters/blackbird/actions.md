# Blackbird — ordinary and transformed actions

[Combat reference](action-damage.md)

[Ordinary Support](#ordinary-support) · [Dodge intent](#dodge-intent) · [Ordinary secondary actions](#ordinary-secondary-actions) · [Primary form and Burst](#primary-form-and-burst) · [Transformed secondary actions and control events](#transformed-secondary-actions-and-control-events)

## Ordinary Support

`blackbird.qualified_support_v1` requires the ordinary clock and Malice models.
The existing shared switch qualifier supplies the actual full outgoing Cycle,
supported adjacent-element reaction, living locked target and incoming recovery.
It dispatches one native QTE AoE with invested Support talent, no Ultimate cost
and no added QTE cooldown beyond the disclosed qualification/recovery model.
Unimplemented shared reaction pairs remain a shared interaction acceptance gap.
The real switch owns its 100 Cycle spend and reaction; no free QTE input is added.

B4 QTE.2 grants 20 Malice at its own progress 1.002488 s, including on damage miss.
The same Rust caster clock projects this cue alongside the native contact, while
bird requests and world timers keep real time. Positive contact gives actual
marker 1.131188 s, attack recovery 1.461881 s and distinct switch lock 1.473209 s;
miss keeps marker 1.002488 s with no contact pause. A source death before the cue
cancels its grant, preserving damage/Charge already settled. Native QTE charge 7.56,
Cycle 0 and Break 2.5 remain separate from Malice and fanout never duplicates them.

Independent Rust cases check talent/recipient scope,99 versus 100 outgoing Cycle,
B4/miss/death, authored-QTE rejection and both one-microsecond admission boundaries.
The equipped A0 [native fixture](../../../../examples/blackbird-support-cycles.nte)
qualifies two entries using two actual outgoing pools without reset, retains
continuing Malice/Charge and checks aggregation plus seeded full-report replay.
During transformation the switch uses [evolved Support](#transformed-secondary-actions-and-control-events).

## Dodge intent

The October initial and expansion exports bind `GA_BlackBird_Evade` and
`GA_BlackBird_Evolve_Evade` to their respective `FrontEvade` and `BackEvade`
montages. Both forms share the ordinary front Jump gate at 82544 µs and completion
at 333716 µs, and ordinary back Jump/Skill at 164091 µs and completion at
329878 µs. A successful Critical Dodge selects the corresponding
`GA_BlackBird_PerfectEvade` montage. Critical front uses Jump at 83202 µs,
Skill at 333319 µs and completion at 1004760 µs. Critical back uses Jump at
0 µs, Skill at 531889 µs and ordinary/evolved completion at 1009134/1008023 µs.
Early controls use `blackbird.cancel_gates_v1`. Each dodge still costs 15 stamina
and uses the shared 0.9 s cooldown. Only the explicit successful Critical Dodge
grants Riposte. The perfect-evade montages have distinct buffered `Atk` section
requests with a 33 ms delay. Press timing and the delayed start of that route
remain unbound, so the existing finite next-Normal permission and completion
fallback still apply. The regular Evade and Riposte montages also have buffered
Normal section requests whose earliest legal press has not been established.

## Ordinary secondary actions

`blackbird.ordinary_secondary_v1` requires the ordinary clock and exact Malice
models. Each native plunge command supplies a fresh explicit airborne-entry
profile (`plunge_inputs`): positive landing time and final height bonus 0..1.
The native ATK coefficient multiplies by 1+h once, then fans out unchanged to
living dummies. It does not infer geometry, flight or a maximum height. A 600 ms
profile contacts at 653,784 µs and recovers at 1,009,949 µs on positive HP, or 881,249 µs
on miss. At 1000 ATK and half DEF, level 1/8/9 with h=.5 gives 357/612/660.75.

An admitted Critical Dodge pays the shared 15 stamina and .9 s cooldown, selects
front-dodge full recovery 1.004760 s, and grants exactly one next-Normal Riposte.
It retains the real Normal input, native PerfectEvade row/GAName, category Z and
invested Normal talent. Its .282278 s contact and .903675 s recovery gain one
.1287 s causal pause on positive HP, irrespective of recipients. Other admitted
inputs/actions or field exit clear unused permission; death cancels the pending
owned counter. Ordinary or rejected dodges never grant it, and no parry20 is
inferred. See [Dodge intent](#dodge-intent) for early cancels and directional selection.

Rust independently checks height/coefficient arithmetic, first-living/AoE
resource scopes, exact Malice, positive-HP hit-pause, one-microsecond recovery
boundaries, one-use/cancel/death semantics and failed stamina admission. A native
legal equipped two-cycle fixture checks aggregation, exact seeded replay and
exclusion of an early counter. Only the two consumed native packet rows and
Cycle fields were retained from cached `DT_SkillDamageData`; raw input remains
outside Git. Shared profile validation dispatches actual owner legality, while
primary coefficient scaling is a neutral runtime service also used by Baicang.
Public source lowering uses the selected native Blackbird form and plunge profile.

## Primary form and Burst

`blackbird.primary_form_v1` binds primary Blackbird transformation Burst to
the declared successful zero-delay mesh callback, native 100 Ultimate cost and
20 s real cooldown. It requires ordinary clock, exact Malice, coordinated bird,
secondary action and qualified Support models.

The non-hybrid 21.5 s on-field real form lifetime is captured at accepted commit;
its 9 primary contacts use native progress with .067 s/.3 owner pauses and
5.118154 s recovery progress (5.540254 s total uninterrupted recovery). The form
clock advances after the cinematic marker, stops off field, resumes remaining
time on entry and ends before equal-time ordinary admission. Cooldowns, team buffs, reactions,
bird requests and committed packets keep their own real policies. UltraSkill.3
at progress 3.166927 s applies the 15 s team base-ATK 20% buff, replaced by A4's
25 s plus general damage 12%; A6 independently grants own Psyche 25% for 25 s.
Already applied buffs persist source death. A2 adds 20% base DEF only while the
form lives. R3 commit grants 20 exact Malice once, while ordinary gains including
A6 birds are suppressed in form.

Natural or death cleanup retains resources/cooldowns and committed packet identity.
While the form is active, a qualified switch uses the evolved QTE. The [Support test](../../../../crates/content/src/simulation/tests/blackbird_evolved_secondary.rs) checks the selected packet and the absence of the ordinary B4 marker.

[Hotori's playback](../hotori/time-stop-resource-and-cooldown.md) keeps the recorded
evolved Skill or Support variant even after transformation ends. A replayed
Skill leaves any new permission available for the next player input.

Rust tests independently check timing coordinates, hit-pause, 100 energy spend,
A2/A4/A6/R3 effects, off-field pausing/resuming, and input/Support guards. The
native [fixture](../../../../examples/blackbird-form-cycles.nte) checks 9-hit
Burst execution, off-field pause, on-field resume and expiration with seeded replay.

## Transformed secondary actions and control events

All Malice-extra curves now use the shared effective Normal coordinate, including
count-based R3, independently of the primary action's invested talent. Individual
A3 adds only its separate curve. Independent rate checks use Normal8 and a
.541591 spend: A3 alone gives.389840451346; count 3 with A3 gives .42102742749;
count 3 without A3 gives .28068495166. Native transformed QTE keeps Support8 while
R3 advances purchased Normal1 to 2 for its extra, yielding coefficient .755894916.
Aggregation/replay retain both independent talent identities.

Malice extras retain the entire positively connected primary recipient set.
One atomic spend captures one coefficient and extra packet identity; each
connected recipient receives that coefficient at the original delayed deadline.
A same-time settlement callback releases the temporary capture after all parent
recipients settle. Later target death cancels only that recipient without refund
or retargeting; zero-HP recipients never join the captured set. Three-dummy
checks retain 69 extra deliveries from 20 paid Normal and 3 paid Skill groups,
including the last 1.500001 Malice shared across all 3 recipients. Those deliveries
leave total spend 20 and charge 26+.643, without multiplied resource grants.

`blackbird.evolved_secondary_v1` binds transformed plunge and the paid next-Normal
Critical Riposte to their native X/Z rows, exact charge/Cycle/Malice and owner
hit-pause. Plunge retains the explicit landing interval and height multiplier.
`blackbird.evolved_support_v1` selects transformed QTE only through a qualified
switch while form remains live; its H primary spends 1.666435 Malice and creates
one category-A extra. It has no ordinary B4 marker. Support uses its own talent,
while the extra reads Normal talent. Separate recovery and switch locks remain.

`blackbird.branches_v1` selects Roostcall after ordinary Normal1/2/3, Bestowed
Grace after transformed Normal2, and Tidings during Bestowed Grace or transformed
Skill. The canonical Normal command carries `hold_inputs[index]` with
`duration_us >= 200000` and `moving=false`; direct branch packet inputs reject.
The authored command must reach the previous montage's earliest cancel gate.
It replaces that montage immediately, pays the full hold interval on the real
axis, and starts branch progress after release. This release policy is inferred.
The evolved Skill's `BP_JumpSection` specifically requests Branch2 with
`HoldTime=0.3`, a 0.01 s trigger delay and a live evolved-Normal pressed predicate.
Its native press-to-transition arbitration is unresolved, as are the thresholds
and earliest recognized presses of the other evolved held routes. Primary damage uses invested
Normal talent, full AoE and source packet multiplicities, with exact Malice gains
or spends. Captured extras survive replacement.

`blackbird.cancel_gates_v1` resolves the listed Jump/Skill/Move gates through the
owner's hit-pause tracker, admitting the earlier of that gate and full recovery.
An admitted cancel removes pending montage-bound requests. Melee5's six-hit actor
continues once its spawn coordinate has elapsed, including when its first hit
applies zero HP. Field exit follows the same ownership policy. Dodge selects the
profile for the direction and critical outcome of the admitted input.

Typed request `parry_events` (`At` or `AfterAction`) declare successful owner parries under
`blackbird.explicit_parry_v1`. A living active Blackbird gains 20 Malice outside
form, or refreshes cap 1 thirty-second Skill permission in form. Neither damage
nor dodge success is inferred. Transformed Skill consumes permission once and
routes the A2 base-ATK heal through shared healing bonuses, MaxHP, HP callbacks
and a causal healing receipt; canceling into Tidings cannot repeat the heal.

Typed request `combat_transition_events` declare alternating leave/re-entry,
starting in combat, under `blackbird.combat_transitions_v1`. Leave schedules one
20-Malice grant after 4 seconds; re-entry invalidates it and grants a distinct20.
Both gains respect cap 60 and form suppression. Dead owners receive no pending
grant. These events do not infer enemy state or actions. Lists are monotonic,
owner/horizon validated, count against work limits and retain event indices in
typed report receipts. Equal-time actions run before these ProcCallback events;
the leave deadline's BuffTickOrExpiry runs before a same-time re-entry.

Independent Rust checks establish: stage 3 Jump admits at 1,977,027 µs after the
first contact's29,700 µs pause and cancels its other three contacts; Roostcall
released after a 200,000 µs hold hits at 614,725 µs and leaves 24.980996 Malice across
one or three dummies; chained evolved branches retain the canceled parent's
captured extra and leave 14.460769 Malice. A2 healing with baseATK 1000 and 50%
healing bonus supplies 6000 once. Native aggregation/replay retains two continuing
transformed branch/plunge/riposte cycles, absolute parry/combat events, seeded
streams and conserved resources on a legal A0 build. Shared source lowering,
periodic parry sampling and final browser parity remain their native/browser owners.
