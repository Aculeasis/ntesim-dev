# Declared incoming damage, dodge and parry

The DPS simulator accepts explicit incoming-damage, Critical Dodge and parry assumptions to reach character/gear mechanics. Targets remain anonymous stationary dummies. There are no enemy catalogs, native monster stats, attack lists, movement scripts, boss phases or encounter simulation.

## Scope of scripted hits

Dummies never attack on their own. A scripted hit represents damage the author
wants delivered to a named character. **The simulator omits all player damage
immunity windows.** They serve no purpose in ordinary DPS rotations and would
require tracking timers and cancellations for every character. A scripted hit
during a Dodge, Riposte, Skill, Support or Ultimate follows the same settlement
rules as any other hit. Omit a hit from the script to represent an avoided attack.

Dodge costs, Critical Dodge triggers, parries, action locks and cinematic pauses
still apply. Damage sharing, DEF, shields, HP floors and fatal-hit interception
still resolve. For example, Baicang can survive one lethal hit at 1 HP and incur
debt, but a second hit can immediately defeat him. Dummy control resistance and
interrupt handling are independent of player damage immunity.

Keep the following evidence and the character-specific windows for reference.
Missing immunity timers are intentional. No further extraction or implementation
is needed for DPS simulation.

## Timing and ownership

Incoming damage follows the [World clock](clocks-and-action-timing.md) through pauses. Explicit HP cost and parry events use absolute time. Declared recipient selection, mitigation, shield and HP settlement, survival and callbacks use the state at delivery. Ordinary source inputs must diagnose unsupported or invalid assumptions. A failed or incomplete run cannot enter a successful comparison.

## Native evidence and limits

[Scripted damage](../../NTE_DSL.md#scenario-damage-fixed-incoming-and-periodic-hurt-every) can exercise [shield and HP settlement](damage-and-stat-zones.md#5-break-healing-and-shields). Enemy skill tables alone cannot establish which mitigation channels apply or when a Critical Dodge, Riposte or cancellation succeeds. Check owner evidence for triggers on absorption, overheal, exact depletion and death. Distinguish those cases with independent HP, shield, expiry and callback calculations before generalizing a rule.

### Immunity and field exit

These are client effects only. See [scope of scripted hits](#scope-of-scripted-hits).

Three Dodge effects grant `State.Property.ImmuneDamage`. All request removal on field exit (`BuffEventEffectData`, `BUFF_EVENT_CHANGE_ROLE_OUT`). A parry alone grants no shared immunity.

| Effect | World duration | Trigger |
| --- | ---: | --- |
| `Buff_CommonEvade_Property` | 0.35 s | Ordinary Dodge |
| `Buff_ExtremeEvade_Property` | 0.8 s | Critical Dodge success |
| `Buff_ExtremeEvade_Property_Long` | 1 s | Owner-specific Riposte event, subject to early removal |

`GA_QTEBase.HTGAComponent_AddOrRemoveGE_0` adds `Buff_UltraSkill_ImmuneDamage` on activation and requests removal on ability end via `Event.Montage.Player.Common.EndAbilitySkill`. Infinite duration overrides the serialized 0.22 s magnitude. Haniel inherits the grant. Protection excludes the end instant.

### Additional client observations

- Adler, Akane, Aurelia, Blackbird and Chiz have Dodge and Critical Dodge components. Chaos and Baicang also have the Critical Dodge property. The common removal request applies on early switches, including Jiuyuan and Baicang.
- The inherited Support grant has an end marker at 1.3327268 s for ordinary Blackbird, 1.2959665 s for Chaos and 1.5349779 s for Chiz, before pauses or cancellation. Evolved Blackbird lacks that marker.
- Some abilities both grant immunity and list it in `ActivatedRemoveGEs` at activation. The order is unknown for the client entries `Sagiri`, `Lacrimosa`, `Skia`, `Nanally`, `Mint019`, `Edgar`, `Cang`, `Adler`, `Fadia`, `Jin`, `Daffodill`, `Akane`, `Mitsuki` and `Oneiroi`. Edgar's 1.378057 s end marker plus pauses is specific to him. Resolving the order requires new evidence of a hit during the window.

## Fixed incoming source declarations

The Rust source compiler binds `incoming actor at=seconds damage=integer;`
to the existing named-recipient incoming event list. Constants/exact time
expressions settle once to whole microseconds and nonnegative safe integer
damage. Missing/unknown/duplicate fields, fractional damage, negative values,
sub-microsecond times, undeclared recipients, post-rotation declarations and
events beyond the horizon diagnose at source locations. Zero damage is retained.
A stable timestamp sort preserves declaration order at equal times; sorted
`incomingDamageLocations` map event indices to the authored declaration.
Report `incoming_damage_receipts[].event_index` and replay retain that identity.
Supplied damage is externally mitigated by default. The optional [incoming DEF stage](#explicit-incoming-def-stage) applies when the author selects it.

In the [two-cycle shield script](../../../examples/incoming-shield-cycles.nte), Righteous Heart raises Adler's DEF from 994 to 1,192.8. Level 1 Blessing grants `round(1,000 + 0.8 × 1,192.8) = 1,954` shield HP. Mint's equal-time hits of 1,000 and 5,000 consume 1,000 and 954 shield HP, leaving 4,046 HP loss. The renewed party shield absorbs 1,000 on Mint. A named off-field hit costs Adler 1,000 HP without touching Mint's shield. Zero damage remains visible.

[Periodic damage](../../NTE_DSL.md#scenario-damage-fixed-incoming-and-periodic-hurt-every) selects the active recipient at delivery. Fixed declarations consume no RNG.

## Captured nonrecursive incoming shares

The registry asks a reached content owner for one conserved incoming plan before
recipient shields. The root retains its authored event index, recipient and full
delivered amount; optional `redirected` receipts contain each child's own amount,
shields, actual HP loss, effect absorption, survival prevention and overflow.
Children settle directly and cannot request another distribution plan. Summing
the root's local settlement and each child's local settlement reproduces the
original delivered amount. Shields absorb oldest first. Only a transition from
positive HP to zero dispatches defeat callbacks. A second hit of 30 against an
already defeated actor records 30 overflow and zero HP loss. A paid HP cost
bypasses shields and can spend only the HP above one.

`fadia.incoming_share_v1` binds Fadia's selected interception/reverse-share and
captured living-ally floor. A dead original recipient skips redistribution.
A Dodge leaves the split unchanged. A whole-HP redirected pool floors once; the root retains its
remainder, and equal reverse shares assign integer remainders by party slot.
This explicit quantization matches the integer incoming/shield/HP transport; it
does not imply measured native rounding or a second mitigation pass.

Damage and paid HP-cost primitives also record each actual applied loss and its
loss-time MaxHP. The existing vitals observer drains those records independently
of net HP/MaxHP changes: healing in the same event cannot erase an actual loss,
and structural MaxHP clamps create no loss-triggered resource/reflection event.
Edgar's R6 ledger and Fadia's threshold and mark handlers consume those records.
See [Fadia's sharing and mark rules](../characters/fadia/action-damage.md#sharing-and-destructive-experience).

## Explicit dummy combat observations

The structured Rust request optionally accepts ordered `dummy_combat_events`.
`attack_start` supplies `timestamp_us`, anonymous `target_index` and party
`actor_index`; it declares one qualifying party-directed skill-begin observation,
without scheduling damage or identifying an enemy/skill. `proximity` supplies
the timestamp, target index and `in_proximity` eligibility. Default owner proximity
is true in the stationary all-in-range profile. Indices, monotonic time, horizon,
event work limits and a supported content observer are validated before execution.

Proximity changes settle at ModePause; owner mark application/expiry settles at
BuffTickOrExpiry; attack starts settle at ProcCallback, after equal-time HP loss
and death. An expired mark cannot pay again for that attack, and an already dead
recipient/source/target cannot qualify it. Repeated equal eligibility does not
restart an accumulating timer. Declaration index and typed contents remain visible
in `dummy_combat` trace events and the replay request.

Hathor's ordinary Gaze is the first consumer. Its owner model declares all selected
mark/rearm/award rules; the shared event layer contains no character logic, enemy
catalog, attack automation or damage arithmetic. The source compiler lowers authored dummy observations. An unrelated incoming HP event does not imply a dummy attack start.

`incoming_dummy_sources` optionally maps each incoming-event index to its explicitly
declared anonymous dummy damage instigator. Both indices validate before execution.
The binding can supply a level for DEF mitigation even without a Gaze observer. This binding neither schedules damage
nor infers an attack-start event. After normal incoming/share/shield settlement,
positive actual HP loss or shield absorption on any captured recipient supplies one
contact observation. Zero delivery, full prevention and overflow on a dead
recipient do not qualify. Paid HP costs use their separate path. Source bindings
remain in the replay request, alongside the unchanged incoming event/receipts.

Hathor's held model consumes only enhanced Gaze through this route, removing its
generation before any accepted Power delta. Repeated observers and a same-time
explicit attack start cannot pay again; expiry still precedes a same-time contact.
Ordinary Gaze remains attack-start-only. No mitigation is applied a second time to
the declared externally mitigated incoming amount.

## Explicit incoming DEF stage

In structured requests, `incoming_damage_basis` maps event indices to `before_defense` or the default `externally_mitigated`. For `before_defense`, the event's declared amount is after all externally
chosen modifiers except DEF. An explicit `incoming_dummy_sources` binding supplies
the anonymous dummy's authored positive level. No attack/skill catalog, autonomous
attack, elemental/RES/crit assumption or extra source ATK is inferred.

At delivery sample the original recipient's exact base/static/live DEF, including
living-source buffs and supported conditional gear. Apply the shared core factor
`A/(A+DEF)`, `A=600+6*source_level`, with no inferred shred/ignore, then round once
to whole HP using nearest/ties-up. The resulting delivered amount enters the
nonrecursive sharing, shield and HP settlement steps.
Children do not apply DEF again. Unflagged externally mitigated inputs never
receive this additional stage.

The root's optional `defense_mitigation` receipt retains `damage_before_defense`,
`source_target_index`, `source_level` and exact `recipient_defense`; its existing
`delivered_damage` remains the conserved post-DEF total. Children omit the basis.
This records the chosen assumptions and actual live sample without treating the
fixture formula as measured native incoming behavior for every attack kind.

With base DEF 1,000, a 50% bonus and 100 flat DEF, the total is 1,600. Against a level 80 source, `1,000 × 1,080 / 2,680` rounds to 403. A live +100% adds another 1,000 DEF, reducing the damage to 293. After a 200 shield, HP loss is 93. Exact expiry restores 403. A one-HP packet at factor 0.5 rounds upward. Fadia shares the mitigated pool once, even if the child has higher DEF.

Add `source=t0 basis=before_defense` to each `incoming` declaration in the shield example. Against the level 80 dummy, Mint's 872.4 DEF reduces the first two hits to 553 and 2,766. The shield absorbs `553 + 1,401`, leaving 1,365 HP loss. The renewed shield absorbs 553. Adler's own 1,192.8 DEF reduces the off-field hit to 475.
