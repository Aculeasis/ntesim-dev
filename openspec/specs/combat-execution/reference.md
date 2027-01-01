# Combat requests and reports

`run-game SCENARIO.json` executes a [structured scenario](../../../examples/game-scenario.json). [Live scripts](../script-execution/reference.md) and their native replays share the [combat engine](../../../crates/content/src/simulation/) and [settlement rules](spec.md).

`game_dps_computed=true` requires modeled quality, successful complete execution, passing invariants and positive relative elapsed time. Scheduled research fixtures and caller metadata overrides are ineligible for source DPS.

## Request boundary

[GameScenarioRequest](../../../crates/content/src/simulation/model/request.rs) requires schema 1, `content_id="ntesim-current"`, `clock_contract="relative-combat-v1"` and `timer_policy="paused-world-v1"`. Reports retain the requested `relative_duration_us`, independent `absolute_limit_us` and actual `relative_elapsed_us` and `absolute_elapsed_us`.

The [stop policy](../../../crates/content/src/simulation/runtime/stopping.rs) defaults to `time`. Live scripts and their replays finish at the relative limit or all-target defeat. An earlier end of the rotation fails with `rotation_ended` and preserves the settled prefix. In `victory`, all-target defeat or the end of a finite live rotation completes execution. On replay, `source_exhausted` preserves the final command or input-context endpoint, whichever is later. A scheduled victory request without that marker needs all targets defeated. Queue exhaustion with surviving targets and a safety stop before completion both leave it incomplete.

The absolute scheduler observes actual generation-owned pauses and recomputes its provisional endpoint when a pause opens, releases or changes kind. At observation A, R + P = A, where P is the clipped union of half-open pause intervals. Independently, `[1,4)` and `[2,5)` have union `[1,5)` of length four; at A=7, R=3. A 120-relative-second run with twenty seconds of actual pause ends at absolute 140 seconds. Already scheduled endpoint work and equal-time children remain included; new endpoint input cannot open another pause. Later damage remains pending.

Detailed samples record each pause's owner, generation, kind and absolute bounds in `timer_pauses`. `timer_bindings` stores release provenance and `timer_catalog` defines timer coordinates. Compact batches keep elapsed totals. See the [clock matrix](../../../docs/mechanics/shared/clocks-and-action-timing.md) for ordinary timers, object lifetimes, action contexts and local hitlag.

Typed `action_admission_order` distinguishes ordinary `scheduled` inputs
(the default) from `after_settled_events` inputs exported by native live source.
The latter use the shared Observation boundary so due hits/callbacks/death
settle before an authored same-time input. This field is retained for native
replay; no timestamp offset, retry or second combat engine is introduced.
See [sequential admission replay](../../../docs/decisions/0017-sequential-admission-replay.md).

Executed source exports retain optional typed `source_halt` for evaluation,
early rotation completion, work/action-budget failures and unresolved source waits. It binds the real
settled time, failed/pending classification, diagnostic range and occurrence
context. Native replay executes the prefix on the same seed, then stops without
draining later combat effects or inventing another input. Invalid boundaries,
exhausted-source contradictions and mixed live-program wrappers reject.
Ordinary admission failures remain native rejected commands. An `event_limit`
halt additionally binds the actual event cap. Replay reruns that cap and checks
the resulting limit, time and diagnostic; it never copies a reported combat
state. A stricter caller limit cannot be bypassed. The cap can interrupt an
input or autonomous work during an explicit wait.

Preflight checks 1–4 actors, at least one target up to `max_events`, valid indices, monotonic command times, capacities, limits and at most 64 action metadata declarations. Actors carry canonical build IDs, progression, static stats, initial and maximum HP, energy and gear effects. Targets declare combat stats and mechanic assumptions.

Commands include ability invocations, switches, waits, player inputs and explicit gauge changes. Ability commands carry packet IDs, curve index, scaling stat and rate, cost and timing. Content owners resolve packet trains and follow-ups. `aim_targets` maps combat command indices to dummy indices. A missing map entry encodes index zero. Live scripts [resolve automatic aim](../../../docs/NTE_DSL.md#aim-and-switching) before recording the command.

Without `stochastic_crit`, ordinary action packets settle as noncritical. Enabling the policy requires explicit eligible effects, matching actor streams and representable rates. Script compilation defaults to `crit=random`. [Scorch](../../../docs/mechanics/shared/cycles-and-break.md#selected-adler-scorch-dependency) uses a separate reaction stream in either case.

Optional `dummy_combat_events` declare anonymous-dummy `attack_start` observations
(timestamp, target and party-recipient indices) and `proximity` eligibility changes
(timestamp, target and boolean). They require a supported content observer and
ordered in-horizon declarations, never schedule damage, and preserve declaration
indices in trace/replay. Expiry precedes an equal-time attack start; proximity
changes precede accumulation completion. See the [shared observation boundary](../../../docs/mechanics/shared/incoming-damage-harness.md#explicit-dummy-combat-observations)
and Hathor's selected Gaze models. Optional `incoming_dummy_sources` binds incoming
event indices to anonymous dummy instigators; actual HP loss/shield contact can
consume the reached owner's enhanced mark without creating an attack-start or
another damage settlement. `incoming_damage_basis` optionally selects the explicit
`before_defense` fixture stage for an event and requires a dummy source with a
declared level. Omission or `externally_mitigated` uses the declared amount
directly. The root retains pre-DEF/sample provenance in `defense_mitigation`
while `delivered_damage` remains the conserved amount passed to shares/shields/HP.
Public source lowering uses supported owner profiles and diagnoses unsupported reached inputs.

### Required dummy target semantics

All eligible [anonymous dummies](../../../docs/mechanics/shared/dummy-targets.md) are in range. Apply the [owner selection, cap and distribution rules](../product-scope/reference.md#dps-relevance-and-modeling-boundary) per hit. Reject structured `position_mm` and script `pos` inputs.

## Execution and checked arithmetic

Field ownership, energy, locks and cooldowns govern admission. Check invariants at initialization and after causal transitions. [Advance directly](../script-execution/reference.md#event-driven-time-advancement) to eligible events and deadlines. Checked arithmetic accepts representable u64 endpoints and rejects overflow in reached recovery, cooldown, hit and effect deadlines.

[Energy accounting](../../../docs/mechanics/shared/energy-accounting.md) governs spending, grants, efficiency and carry. Trace records distinguish two forms.

| Receipt | Contents |
| --- | --- |
| `energy_change` | One recipient, typed source and actor, optional `hit_basis`, pool and carry before and after, gross, retained and overflow amounts. |
| `energy_fanout` | Shared source, source actor and optional `base` once per hit. Each recipient keeps its own index, distribution, pool, carry and grant amounts. |

Efficiency-scaled grants retain exact unscaled `charge_basis` per recipient. Flat restorations omit it and preserve carry, as do admitted costs. Omitted carry means `0/1`. Initial energy is excluded from grants. Rust validates owner gates, [direct packet provenance](../../../crates/content/src/simulation/tests/direct_packet_energy.rs) and [ledger conservation](../../../crates/content/src/simulation/tests/energy_observations.rs). Aggregation and replay reconcile all recipients, including off-field actors. Invalid or missing receipts fail validation.

## Explicit HP consumption

Research scenarios may declare `hp_cost_events: [{timestamp_us, actor_index, source, amount}]`. The integer amount is an explicit scenario input, separate from incoming damage and ability admission. Events must be ordered, inside the horizon, within the event budget, and reference a configured actor and a nonempty source of at most 256 bytes. They do not shift with live action waits. No DSL syntax or native ability cost is inferred.

Each event consumes at most current HP minus one; zero/dead/clamped-zero payments grant nothing. Consumption bypasses shields, incoming-damage absorption and damage-received callbacks. At equal time, prequeued incoming damage settles first, followed by HP costs in authored order, then newly queued admitted hit deliveries. Positive payments dispatch the [Silent Garden](../../../docs/mechanics/weapons/jingmotingyuan/passive.md) consumption callback before those hits. This ordering and nonlethal floor are explicit fixture hypotheses; owner adapters must separately supply native cost, affordability and timing policies.

Reports retain `hp_cost_receipts` with event index, combat time, actor, source, requested HP, HP before, actual HP loss and HP after, plus `actor_hp_cost` trace entries. Native, WASM binary/JSON and Worker consumers preserve these fields; aggregation validates their declaration identity.

## Waiting and idle diagnostics

The executor partitions `absolute_elapsed_us` into exclusive half-open `input_time` intervals. Record actor, cause, start, end and duration with optional command index, source and energy data. Export `input_time_contexts` with resolved boundaries and occurrence identities for replay. These annotations schedule no work.

- Action and switch recovery take precedence over `wait`, `wait_until`, energy gates, input delays, scheduled gaps and script exhaustion. Split intervals when the cause or observed energy changes. Retain the energy threshold and available amount. Off-field damage can continue during idle time.
- The [warning ledger](../../../crates/content/src/simulation/model/time.rs) combines contiguous intervals for the same actor and idle cause across occurrence and energy changes. Episodes of at least 5,000,000 µs contribute to one warning per actor and cause with count, total, longest duration and first start. Action and switch recovery produce no idle warning.
- Strict admission halts immediately. [Relaxed rotation inputs](../script-execution/spec.md#requirement-relaxed-rotation-inputs) retain failed presses in the command stream. The replay request indexes `rotation_blocks` by command, and the report lists them in order alongside grouped `rotation_warnings`. Automatic waits use the input delay context. A false readiness guard adds no idle interval by itself. `failure_context` identifies the dynamic occurrence and any rejected command, including an implicit switch.
- In scheduled programs, suffix timestamps use the `wait_if_below_us` baseline. Branch deltas and energy delays shift queued inputs and wait annotations. A time endpoint clips ordinary and branch waits. Unresolved energy gates remain incomplete after all in-horizon effects settle.

## Reports, failures and horizon

Reports separate success and completion from model quality. They retain hit receipts, exact damage, event counts and trace, final actor and target state, pending events, halt cause, invariants, seed, RNG policy and state, and engine identity.

The live-program API accepts a separate typed wrapper around a stable scenario request. Each live HP or active-actor-energy branch reports an Observation-barrier receipt with its observed value, threshold, selected and baseline waits, action boundary and source location. Ordered live energy waits report their caller threshold, source-selected actor, settled energy at start/resume, action boundary and source location; an unresolved wait makes execution incomplete. The selected branch wait or actual accumulated energy delay shifts only the later action schedule; action indices and packet provenance remain stable for rejection, damage and energy validation. Energy threshold is not evidence of native Burst cost or admission readiness. `run-game-program` accepts this wrapper through the same content runtime; it does not parse NTE source.

Browser validation settles each packet's exact damage under the [shared quantization policy](../../../docs/mechanics/shared/damage-and-stat-zones.md#6-implementation-and-verification-boundaries), caps applied HP loss to the target's remaining HP, and reconciles every final target HP/capacity with the receipt ledger. Unsafe-sized packet integers retain their lossless string representation. This validates implemented settlement consistency, not native rounding evidence.

Structural MaxHP changes serialize in `structural_hp_changes`, with source actor, actor/target recipient, cause, time and before/after MaxHP/currentHP. Target changes use `transfer` for extraction, `nightmare` for [proportional HP reduction](../../../docs/mechanics/characters/lacrimosa/nightmare-damage-and-duration.md#modeled-settlement) and `combat_exit` for rollback. Each Nightmare change must follow a positive Blood hit on the same target from the same actor at the same timestamp. Extraction clamps current HP to the new cap. Reversal restores only the departing source's contribution to MaxHP without healing. Structural changes contribute no packet damage, healing, resource grant or combat-loss callback.

Every primary and owner child hit retains its real origin, including delayed callbacks. Authored inputs retain `command_index`; autonomous owner activations instead retain `autonomous_event_index` into `autonomous_events`, with exactly one origin on newly produced hits and controls. The ledger records owner, active recipient, time, resolved ability or entry-effect class in `ability_id`, and the actual initial/field-entry/action/HP/MaxHP/deadline cause; coordinated activations retain both their controller cast and an earlier positive applied-HP hit by the active ally; it never inserts a synthetic input. Children and Break contributions retain this origin independently of damage attribution. An autonomous healing settlement records captured recipient, exact live-stat basis, gross/applied/excess amounts and HP before/after. See [ADR 0014](../../../docs/decisions/0014-autonomous-owner-event-identity.md). Character-specific child packet eligibility and rationale belong to [character dossiers](../../../docs/mechanics/characters/README.md), including [Zero](../../../docs/mechanics/characters/zero/action-damage.md).

Normalized provenance and receipt catalogs deduplicate static metadata across hits and commands. `evidence_catalog` stores unique `NativeEvidence` entries. `metadata_catalog` stores normalized `(action, packet, binding)` templates. Native provenance references `evidence_id` and owner interpretations use modeled provenance. Hits and action metadata occurrences reference `metadata_id` and an optional execution-local `energy_group_id`. Identical static entries in `action_metadata_ledger` and `talent_projection_receipts` group their initiating commands into `command_indices`.

Detailed replay frames include a per-slot `inspection` snapshot at the initial boundary. Later frames, including the final frame, carry only replacements for changed slots. These observations contain general ATK, DEF when resolved, CRIT Rate, CRIT DMG bonus and damage bonus before packet-specific modifiers. Owner counters without a pool ledger use the same live values as the script resource fields. Times between observations retain the last committed balances.

An inspection's optional `effects` list attributes bonuses computed outside managed buff modifiers. The enclosing slot identifies the source; each entry records its recipient and exact total benefits, with an optional deadline in its declared clock. A `buff_instance_id` supplements that managed effect's description rather than creating another effect. These are read-only descriptions, not additional modifiers or universal actor/target stats. Between observations, effect descriptions expire on their own clocks while numerical stats retain their recorded values and identify the snapshot time.

A `self_actor` effect with `condition.against` describes a personal damage bonus against the zero-based `target_index` only. Its `reason` identifies the qualifying state. The modifier key specifies general or elemental damage. A linked line has its own expiration even when the managed effect lasts longer. These observations describe eligibility at the committed boundary. Consult the hit calculation for damage already dealt.

`fang_thrust.marked` counts the owner's living marked targets at the boundary. When only one unexpired mark remains, its `single_damage_bonus` applies. Each `debuff` contribution carries the total number counted for that target after the cap. Contributions expire individually, including during idle gaps. Exe A2 likewise reports the retained ATK bonus and each temporary tier increment separately.

An observation linked to a target status may contain only an earlier deadline and an empty modifier map. This shortens the displayed countdown for a pending removal such as Rose Pact after Bud consumption. For Warrant, `condition.warrant_single_after` supplies the World time `at_us` and the total `damage_bonus` that applies when the other marks expire. A later observation replaces this projection, including on transfer or death.

`fractional_resources` maps canonical owner resource IDs to exact capacity, initial, current, granted, spent and overflow amounts. Rust checks conservation independently of Charge and Cycle carry. Empty maps are omitted.

### State timeline

[GameStateFrame](../../../crates/content/src/simulation/model/timeline.rs) records committed boundaries in settlement order. Exclusive `hits_end`, `healing_end` and `trace_end` delimit each receipt prefix. Intermediate callback states are unavailable.

- `Initial` supplies actors, targets, buffs and initial Cycle pools.
- `Event` carries changed actor fields, target slots, stamina and `buff_diff` operations. Omitted fields persist, explicit null clears `charge_remainder` or `cycle`, and empty collections clear shields or resources. Buff `upsert` and `remove` use positive monotonic instance IDs and catalog references.
- `Final` uses the report's final actor, target and buff summaries. It retains its own prefix bounds, inspection changes, timer and stamina observations. Expiry deadlines remain exact through idle gaps. `validate_state_timeline` checks reconstruction against the final ledgers.

Trace rows carry time, phase, event kind, active actor, applicable hit and actor references, energy changes and typed payloads. The UI resolves localized text and hit damage from these records.

### Damage and support metrics

`healing_receipts` preserve exact bases/bonuses, source/recipient and gross,
applied/excess HP, including zero-application settlements. Each hit captures
`active_actor_index` at contact. Delayed damage keeps its original owner.

Rust `damage_analysis()` groups actual actor/target/ability/effect/field damage,
reconciling checked integer sums of per-packet rounded damage, applied HP loss
and overkill. Primary Damage includes overkill, while applied HP loss is capped
by the target's remaining HP. The exact total is an integer rational `N/1`;
raw per-hit formula fractions remain diagnostic. Two 100.4 hits give 200 Damage,
two 100.5 hits give 202, and a 100 hit against 30 HP gives 100 Damage, 30 HP loss
and 70 overkill. Contributions, bins and both DPS bases use this common total;
DPS itself remains fractional.
Exact canonical DPS uses actual `relative_elapsed_us` only for assessed completed runs; zero relative duration leaves the rate unavailable. Partial
contributions remain visible without DPS. See [ADR 0019](../../../docs/decisions/0019-causal-state-observations.md).

Rust calculates each rate using the trial’s positive elapsed duration $T_b$ on the selected clock.

- $\text{DPS}_b = \text{settled damage} / T_b$
- $\text{EPS}_b = \text{retained energy} / T_b$
- $\text{granted EPS}_b = \text{granted energy} / T_b$
- $\text{HPS}_b = \text{gross healing} / T_b$

Available shield HP (SHP) averages the active living actor’s absorbable capacity $C(a)$ over each clock’s advancing time.

- $\text{SHP}_{\text{absolute}} = \frac{\int C(a)\,da}{\text{absolute\_elapsed}}$
- $\text{SHP}_{\text{relative}} = \frac{\int C(a)\,dR(a)}{\text{relative\_elapsed}}$

During a timer pause `dR(a) = 0`. Capacity present only during pauses contributes zero relative HP-microseconds. A zero duration makes that basis's rates and SHP unavailable (`null`). Comparisons and rankings require defined relative DPS.

### Owner-specific receipt fields

An owner-captured full damage-base replacement appears on its hit as optional
`damage_base_override`. It replaces the entire stat/coefficient product before
live damage, DEF/RES and critical zones. `scaling_stat`/`scaling_rate` and native
metadata still identify the source fallback and must not be multiplied into
that replacement again. Ordinary hits omit the field. [Chiz's Coin1](../../../docs/mechanics/characters/chiz/action-damage.md) records the amount captured and rounded down by Rust. Clients retain that amount without recomputing it.

[Exact fraction encoding](../wasm-transport/reference.md#json-integer-preservation) applies to requests, buffs, stamina, damage, resource ledgers and replay. Preserve all digits of `ResourcePoolSummary`, including compounding resources using the bounded wide ledger.

An owner may expose separate conserved ledgers for savings and drawn debt.
For [Chiz loans](../../../docs/mechanics/characters/chiz/grain-and-market-source-findings.md), `chiz.grain.spent` counts own Grain consumption. In `chiz.loan_debt`, `granted` counts principal drawn, `spent` counts principal repaid, capacity is the explicit credit limit and current is outstanding principal. Keep these separate from Ultimate Energy, Cycle, stocks and Fons. Period boundaries preserve debt.

`hold_inputs` accepts optional `reserved_stocks` only for owners that support it. Chiz accepts two or three on a positive Skill hold. Three requires the held Full Grain model. Omission retains the owner default and wire representation. A reservation pays the stock cost. If a later Skill command reserves the third stock, delayed Full packets retain that command origin.

### Partial results

Admission, invariant and event-limit halts retain available reports. Preflight or arithmetic errors may return only a diagnostic. Preserve the failure and withhold successful aggregates.

A pending hit beyond a completed time boundary contributes no damage and does not invalidate completion. An energy gate starting beyond the horizon or still unresolved there retains `LIVE_ENERGY_WAIT_PENDING`. Other work blocking completion can produce `SCENARIO_HORIZON_PENDING` with the next timestamp and horizon. Preserve any more specific stopping cause.
