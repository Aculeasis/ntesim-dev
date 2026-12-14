# DSL execution contract

[Syntax](../../../docs/NTE_DSL.md) · [Inspection and diagnostics](../script-inspection/reference.md) · [Requirements](spec.md)

Native `run-script` and WASM `run_script` execute live control flow through `PreparedSourceScenario`. Each trial starts with fresh lexical and combat state. [Studio](../../../web/src/infrastructure/worker/runner.ts) uses `compile_source`, the live counterpart of CLI `compile-script`. Both retain the program and initial scenario without executing the rotation. The separate [scheduled WASM API](../../../crates/wasm/src/source_api.rs) uses `compile_script` and `validate_script`.

Cast continuation/cancellation after switching and automatic eligible Support Skills on field entry are **native combat mechanics**, owned by shared action and field services and character owners. Their [mechanics contract](../../../docs/mechanics/shared/actor-lifecycle.md#combat-switching-mechanics) applies to all engine consumers.

## Translation

[Native cancellation and resume](../../../docs/RUNBOOK.md#cancellation-and-resume) operate at complete source input boundaries.

Native source canonical and executed requests declare typed
`action_admission_order=after_settled_events`. Their inputs follow the already
settled events at the same real timestamp, using the shared Observation
boundary. Native replay retains this field, including before failed admissions.
Ordinary pre-scheduled native requests use `scheduled` admission; this remains
a separate supported timing policy. Neither policy inserts elapsed time or
changes owner callback phases. Owner generation identities must not depend on
how many future authored inputs were prequeued. See
[ADR 0017](../../../docs/decisions/0017-sequential-admission-replay.md).

- Public scripts describe builds and sequential player inputs. [Runtime content](../runtime-content/spec.md) owns packet identities, coefficients, costs, equipment handlers and continuing effects. Diagnose reached unsupported damage dependencies. Keep [DPS-irrelevant omissions](../product-scope/reference.md#dps-relevance-and-modeling-boundary) explicit.
- Integer awakening selects the first N effects. Brackets select distinct nodes. Requests carry sorted indices. For every released character, selected identities gate node effects and count gates resonance. Reject unknown owners before projection.
- Repeated `add stats` rows sum contributions. Each key may appear once per row. Preserve innate stats and independently derived weapon/set contributions. General and all six elemental bonuses retain separate native identities and select matching packet elements at delivery.
- Manual target resistance overrides are optional exact ratios keyed by native `NATURE`, `CHAOS`, `COSMOS`, `INCANTATION`, `LAKSHANA` or `PSYCHE`; public `anima` maps to native `NATURE`. Each delivered packet selects its own element override, while physical and mental packets use common `resist`. Resistance-reduction buffs continue to apply to the selected base through the core damage formula.
- [Target flags](../../../docs/NTE_DSL.md#targets) `boss` and `control_immune` default independently to false. Boss status is an authored assumption, including for Justice Executioner.
- Supply `break_gauge`, `max_break_gauge` and `broken_duration` together or omit the profile. A breakable target needs `discord_fraction%` when Discord triggers. Rust validates exact gauge ratios and duration. Target `pack` lookups fail.
- Declared sets apply their two- and four-piece effects once. Author console stats via `add stats`. The compiler adds no module geometry or specialization stats.
- Bounded exact decimal and rational arithmetic carries through projection and live evaluation. For example, `0.1+0.2==0.3` holds and zero is false. Typed flags accept booleans and documented exact numeric 0/1 choices.
- `mental%` and `shield%` compile through the native projector to `DamageUpPsychicallyBase` and `ShieldEfficiency`, adding declared contributions to equipment bonuses. Eligible Mental packets read the static bonus at delivery; implemented shields read the granter's outgoing bonus at grant before final rounding. The bindings preserve source declarations and nonnegative finite validation; they do not expose arbitrary buff or shield-capacity overrides. Unsupported producers remain unsupported.
- Contemplative Cat reads the fixed weapon parameter `fons` from the wearer's projected effect. It accepts a nonnegative exact safe integer, including zero. A missing input produces a diagnostic when a reached passive needs it.

## Execution

- `content::dsl::live::Rotation` preserves variables, loop continuations and captured repeat counts across yields. Each occurrence has a trial-local index and original UTF-16 range. Cumulative budgets bound empty loops, zero-time yields and implicit switches. Recheck recovery deadlines after intervening events.
- `run-script` executes one declared seed. The response retains source, executed request before talent projection, occurrence command indices, times, ranges, diagnostics and the native report. Potential input models initialize the required clocks before any input. Only reached actions contribute resolved provenance. See the [continuing rotation](../../../presets/native/live-control.nte).
- The scheduled `compile_script` adapter supports one HP/energy conditional whose two arms contain positive waits, or ordered integer energy gates. Its branch/gate receipts and timestamp shifts remain specific to that adapter. CLI and Studio live execution compose general conditions and loops. Both paths retain explicit caller energy thresholds and immediate native admission failure; neither infers thresholds from ability costs.
- Failed ordinary input admission stops the run immediately with its source line/column and typed energy/recovery/cooldown/state cause. Do not insert a wait, retry later, skip the input or execute it for free. A false authored readiness condition may skip its body. Explicit waits remain event-driven; an unresolved explicit energy gate at the horizon is incomplete execution. Executor/report waiting and idle diagnostics belong to the [runner contract](../combat-execution/reference.md#waiting-and-idle-diagnostics), not DSL syntax.
- Native source `parry=true` binds an assumed success to the actual admitted paid Dodge or eligible charged entry under the selected character’s rules. The request retains `parry_events` as typed `at {timestamp_us,actor_index}` or `after_action {command_index}` events. Action-bound events derive time/owner from their canonical input, validate the supported family and uniqueness, and enqueue only after successful admission at ProcCallback priority before the next sequential input. Rejected inputs schedule no parry. Source ranges follow the referenced command, including implicit switches and repeated occurrences. Existing owner effects, costs/windows, conditional finishers, charge consumption and recovery stay native; Critical Dodge and incoming HP damage remain separate assumptions. See [ADR0017](../../../docs/decisions/0017-sequential-admission-replay.md).
- Ordinary repeated attack inputs advance/reset the native chain. Comma lists and :N repeat inputs, not packets. Same-character swap is a no-op. There are no caller chain-index overrides, try/assert, generic cancellation controls or priority lists. Pending read-only readiness/resource/state/modifier/next-normal fields use current engine state, never raw request property access.
- For an implicit switch, resolve the outgoing switch gate before entry. Write a following Skill or Ultimate as an ordinary input. `window=skill` produces a located diagnostic.
- Eligible [Redirect Skill switches](../../../docs/mechanics/shared/action-timing.md#redirect-skill-swaps) use the same owner deadline for explicit and implicit entry. Normal rotation timing permits the outgoing cast to overlap the incoming character's actions. Full recovery mode uses ordinary completion for automatic follow-ups, with explicit windows and input delays retaining their defined behavior.
- `special`, `dash`, `arc` and `jump` lower to typed player inputs. Admitted `player_input_receipts` bind command, owner, time, input, critical success and attack modes before and after the press. Rejected inputs have no admission receipt. Pending hits retain their original packet identities.
- `relative-combat-v1` and `paused-world-v1` govern source execution. `.time` and canonical DPS use relative elapsed time. Waits, trace and playback use absolute timestamps. [Scenario clocks](../../../docs/NTE_DSL.md#combat-clocks) determine which events move when World time pauses. See the [clock matrix](../../../docs/mechanics/shared/clocks-and-action-timing.md) for timer and action exemptions.
- Automatic Break and authored `target tN break`/`break_gauge=expression` share one native lifecycle. Manual inputs lower an explicitly modeled live gauge without actor admission, elapsed recovery, efficiency scaling or attack proc callbacks. Zero triggers the same Broken/team callbacks, captured living-party contributions and recovery generation. Dead/already Broken targets and live gauge increases reject immediately. Source occurrences retain `kind=target_gauge`, zero-time completion, source ranges and the canonical native command for replay. Target selection does not replace area-hit rules.

See [stop policies](spec.md#requirement-flexible-stop-policy) for settlement at the endpoint and [live fields](../../../docs/NTE_DSL.md#global-fields) for the meaning of `.duration`.

## Event-driven time advancement

Advance to the earliest eligible event, relevant state transition, wait endpoint or stop boundary. Recheck explicit waits after equal-time callbacks and expiry settle. An energy wait resumes on a grant or modeled threshold crossing. If no wake-up is possible, report the unresolved condition.

Compute continuous changes directly or schedule threshold events. Preserve actual periodic hits, regeneration and proc ticks. A longer empty interval adds no polling work. Loops without actions or waits still consume script work.

## Live inputs and scenario integration

- [Arc inputs](../../../docs/NTE_DSL.md#actions) use the equipped weapon's active ability, as defined by its [weapon card](../../../docs/mechanics/weapons/README.md). Check active actor, life, recovery and cooldown before costs, seeded selection or field creation. Eclipse requires its own press.
- Readiness checks use the same native ability, packet and resource guards as admission. Off-field inspection leaves field and recovery locks in force. Admission rechecks after implicit switches and intervening events, including death during automatic Support recovery. Cooldowns return exact remaining seconds.
- Queries read settled Rust state, including off-field recipients and equal-time expiry. Unknown or unsupported names fail. Known inactive timers return zero. Reads preserve combat state and RNG.
- [Live fields](../../../docs/NTE_DSL.md#live-fields) expose HP, effective Max HP, exact HP ratio, Energy and capacity, field control and Cycle. Stamina queries require a complete stamina profile.
- `.normal` reads the next input index for the current form under the same idle-gap, wrap and field-exit rules as admission. `.support.ready` checks automatic Support availability on switch without spending resources or dispatching effects.

- `dash` uses the owner's dodge rules. Submit implicit and explicit switches through the same admission path. A prohibited switch fails immediately. Field control, cancellation, refunds and automatic Support belong to the owner.
- `plunge[airtime=800ms,height_bonus%=1/2]` binds `plunge_inputs` to each actual command index across swaps, repeats and timing shifts. Airtime must be positive and the height bonus must be in [0, 1]. Each owner defines airborne entry, landing recovery, contact pauses and landing packets.

- Optional `window=attack|hold|jump|dash|swap` yields a montage-producing action at its native family gate, under [ADR 0018](../../../docs/decisions/0018-authored-input-windows.md). Advance to queued events and deadlines, recalculating after hitlag or owner transitions. Source occurrences retain the typed `action_window` and actual yield time. Pending montage and spawned effects can outlive an occurrence. Source admission still governs cancellation, costs and permissions. An explicit Dodge window uses the ordinary direction. Scheduled export rejects explicit windows.
- At candidate gates, settle scheduled events before evaluating an immediate `if` or `while` choice. Use the selected input's gate or ordinary completion for a wait, state write or observation-only path. Explicit windows take precedence. Cinematic release constrains every input. Speculative reads preserve lexical state, RNG and diagnostics. Record attempted commands for replay, including failed admissions.
- `attack[approach=boolean]` records an explicit approach choice on each actual command after implicit switches and repetition. [Mint's input windows](../../../docs/mechanics/characters/mint/action-damage.md) govern Jump, Plunge and held landing. Default completion follows a pending landing hold through the remaining contact pause. An explicit window still requires the corresponding native cancel gate.

- `hold=seconds` produces a `hold_inputs` entry for the actual command, including a supported entry Branch. Reject booleans, negatives and fractional microseconds. The scheduled adapter uses the larger of nominal duration and declared hold. Live owners resolve stages, movement, stock costs, stamina, branches and recovery. Replay uses the resolved profiles and timestamps.
- [Critical Dodge and parry](../../../docs/NTE_DSL.md#dodges-and-counters) are separate assumptions. Bind each success to its admitted command and owner model. A Critical Dodge opens a Riposte only where that owner defines the window and packet.
- Resolve [aim](../../../docs/NTE_DSL.md#aim-and-switching) per command, including implicit switches and repetitions. Support readiness uses the automatic rule at query time. Replay keeps each resolved aim. Owner rules govern area hits, caps and autonomous retargeting.
- Preserve source locations for [incoming events](../../../docs/mechanics/shared/incoming-damage-harness.md#fixed-incoming-source-declarations) after sorting. Sample periodic ranges on a separate seeded stream. Scheduled damage settles independently of command admission.

Party projection initializes owner state before the first action. Use the [DSL field list](../../../docs/NTE_DSL.md#character-specific-fields) for query names and the [character cards](../../../docs/mechanics/characters/README.md) for capture and expiry rules.

## Source and replay

[Studio](../studio-application/spec.md) preserves authored text, including loops, comments and swaps. Export the executed source alongside the request. Engine JSON alone cannot reconstruct the original script.

For the scheduled program adapter, match branch and gate receipts one-to-one with Observation markers. Reconcile energy at gate start and resume against the ledger, and target HP against ordered hits and `hit_damage` markers. Within one timestamp a later action may spend energy after a resume marker. A matching selected wait alone cannot validate a changed observation.

The [combat report](../combat-execution/reference.md#reports-failures-and-horizon) records final buff state at the settled endpoint. Each instance retains its source, recipient, per-stack modifiers, count, duration, refresh and lifetime policy. A stored `while_alive` instance applies only while its source lives.
