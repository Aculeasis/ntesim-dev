# Field ownership and action lifecycle

[Switching](#combat-switching-mechanics) · [Admission and snapshots](#runtime-admission-and-snapshots) · [Input timing](action-timing.md) · [Costs](action-admission.md)

This contract defines field ownership, action phase state machines, cancel windows, interruption, death, refund policies, forms, and recast windows in `ntesim_core::actors::lifecycle`. These checked harness services support work in the [OpenSpec changes](../../../openspec/README.md); their tests do not certify complete gameplay integration.

## 1. Field ownership

A combat team consists of 1 to 4 distinct actors (`team_size`).

- **Active on-field actor**: at any moment, while at least one actor is alive, exactly one living actor is designated as the on-field active actor (`active_actor_index`).
- **Off-field actors**: all remaining living actors are in the off-field state (`FieldStatus::OffField`).
- **Field constraints**:
  - Actions marked with `require_on_field: true` (such as normal attack chains and standard on-field skills) can only be initiated by the active on-field actor. Initiating an on-field action with an off-field actor returns `LifecycleError::RequiresOnField`.
  - Actions with `require_on_field: false` (such as deployable off-field skills or coordinated attacks) may be admitted by off-field actors while other actors are on-field.
- **Character switching**:
  - `switch_to(target_index, now_us)`:
    - Preflight checks: `target_index < team_size`, `target_index != active_actor`, actor is alive (`!is_dead`), and `now_us >= switch_locked_until_us`.
    - Active actor check: the current active actor must be either in `Idle` or in a phase where `CancelType::Switch` is permitted and `now_us >= earliest_cancel_us`. If the active actor is locked in an uncancelable phase (e.g. `Startup`), switching is rejected with `ActiveActorLockedInPhase`.
    - If cancelable via `Switch`, the active actor's action is canceled, field ownership transfers to `target_index`, and `switch_locked_until_us` advances to `now_us + switch_cooldown_us`.
    - Records an auditable `SwitchRecord { from_index, to_index, timestamp_us }`.

## 2. Action phase state machine

Each action executed by an actor progresses through three distinct, deterministic sequential phases:

1. **Startup (Windup)**:
   - Duration: `startup_us`.
   - Character winds up the weapon or charges the cast before the commitment / hit point.
   - Typically uncancelable by standard player cancel inputs (unless explicitly specified in `startup_cancels`).
2. **Active (Execution / Hit frames)**:
   - Duration: `active_us`.
   - The attack executes and damage / hit events occur.
   - Uncancelable by standard inputs to guarantee hit delivery.
3. **Recovery (Endlag)**:
   - Duration: `recovery_us`.
   - Character completes endlag or sheath animation.
   - This phase permits animation cancels (Dash, Jump, Switch, Skill) once `now_us >= recovery_start + earliest_offset_us`.
4. **Idle**:
   - The actor is ready to begin a new action.

Time advancement (`advance_time(now_us)`) causally transitions actors through `Startup -> Active -> Recovery -> Idle` as phase deadlines expire, emitting `PhaseTransition` audit records.

Team commands commit clock advancement, phase changes, pool settlement and field ownership atomically. Rejected commands leave all of these unchanged; a failed admission is not compensated by a grant that can alter resource accounting.

## 3. Cancel windows

Cancels are governed by explicit per-phase `CancelWindow { cancel_type, earliest_offset_us }`:

- Supported cancel types:
  - `Dash`: dash cancel.
  - `Jump`: jump cancel.
  - `Switch`: character switch cancel.
  - `Skill`: combo / skill chain cancel.
- A cancel request is valid if:
  1. The actor's current phase allows that `cancel_type`.
  2. `now_us >= phase_started_at_us + window.earliest_offset_us`.
- If the cancel type is not permitted in that phase, it returns `LifecycleError::CancelNotAllowed`.
- If attempted before the earliest offset, it returns `LifecycleError::CancelTooEarly { earliest_us, now_us }`.
- On success, the action phase transitions immediately to `Idle`, emitting a `CancelReceipt`.

## 4. Interruption, death, and refunds

### Interruption
Actors may be interrupted by external combat causes:

- `InterruptionCause`: `Stagger`, `Knockdown`, `Death`, `ForcedAbort`.
- **Refund policies**:
  - `RefundPolicy::FullRefund`: 100% of resource costs spent at action start are refunded back to the pool.
  - `RefundPolicy::PartialRefund { ratio }`: an exact fraction (`Ratio::numerator / Ratio::denominator`) of spent costs is refunded using integer floor arithmetic.
    The denominator must be positive and the ratio at most one; invalid policies fail before mutation through both direct action and team entry points.
  - `RefundPolicy::NoRefund`: no resources are refunded.
- **Phase sensitivity**:
  - Interruption during `Startup` (before commitment) applies the specified refund policy to restore resources to pools.
  - Interruption during `Active` or `Recovery` (after commitment) **never** refunds resources regardless of the policy.
  - In all cases, the action immediately aborts to `Idle`, emitting an `InterruptionReceipt`.
  - The team receipt separates actual `refunded_costs` from capacity-clipped `refund_excess`, using the shared pool grant settlement. A missing refund pool rejects the entire transition.

### Death
When an actor dies (`kill_actor(actor_index, now_us)`):

- The actor's vitality becomes `ActorVitality::Dead`.
- Any active action is immediately aborted with `InterruptionCause::Death` and `RefundPolicy::NoRefund`.
- If the deceased actor was the active on-field actor, field ownership is automatically transferred to the next living actor in slot order (0..team_size).
- Forced replacement preserves the previous switch cooldown. For example, a death at 100 µs leaves a 120 µs lock in place. If the lock expired at 80 µs, a manual switch is eligible at 100 µs. The snapshot keeps the later of the lock and the forced transfer time so its switch history remains valid.
- After a wipe, every actor is off field and the scenario reports `final_active: null`. The field snapshot retains the last active slot for indexing.
- Dead actors cannot be switched to (`LifecycleError::ActorDead`) and cannot start actions.

## 5. Forms and recast windows

### Forms / Stances
Characters with stance shifts or enhanced states (e.g., weapon transformation, elemental infusion mode):

- `enter_form(form_id, duration_us, now_us)`: enters the specified form with an optional duration.
- `active_form(now_us)` returns the form from its entry timestamp up to the exclusive expiration timestamp. Untimed forms have the same inclusive start and remain active until cleared or replaced.

### Recast windows
Skills with follow-up / recast windows (e.g. Skill Stage 2 / multi-cast abilities):

- `open_recast(base_action, recast_action, duration_us, max_uses, now_us)`: opens a window lasting `duration_us` allowing up to `max_uses` casts of `recast_action`.
- `consume_recast(recast_action, now_us)`: verifies the recast action matches, checks that the window has not expired, decrements remaining uses, and closes the window when uses reach zero.
- A direct check against an expired window returns `LifecycleError::RecastExpired`. Team commands first advance the clock, clearing the expired window, so consumption then returns `LifecycleError::NoActiveRecast`.
- Attempting a non-matching action returns `LifecycleError::RecastActionMismatch`.

## Runtime admission and snapshots

Team runtime state exposes immutable views, so roster length, actor identity and clock ownership cannot bypass admission through public field mutation. Team commands are atomic. Forms/recasts require living actors; death clears action, form and recast state in this harness (no revival model). This rule does not cancel independent content buff snapshots.

Action state stores its last committed timestamp across phases and serialization. Start, advance, cancel and interruption reject reversed time. Restored phase intervals, costs, cancel windows and timestamps are validated; unknown snapshot/definition fields are rejected. A snapshot without its clock is incomplete and must not be reconstructed from an guessed phase start. Zero-duration phases are skipped, and receipts name the actual reached phase. An expired phase must be advanced before interruption rather than refunded as a stale startup.

Forms require a nonempty identity and positive timed duration. Recasts require nonempty action identities, positive duration and positive use count. Invalid opening leaves previous state intact. Expired recasts are absent from summaries and cannot be consumed.

## Combat switching mechanics

The Rust action and field services execute switches and Support Skills through the native CLI and Studio. Character owners determine the reached rules.

- **Outgoing cast.** Keep field control and switch locks, actor recovery, and pending effects separate. When the [Redirect Skill switch model](action-timing.md#redirect-skill-swaps) admits an early switch, the incoming character takes control and the outgoing Skill retains its clock, future requests, deliveries and committed costs. Field-exit changes to Aim, chains and field-only effects still occur. A returning owner keeps its ordinary recovery, which also gates an automatic entry action. A valid interruption or source defeat still follows the owner's cleanup rules. The separately modeled held Sakiri Skill keeps its existing off-field hit attribution and source defeat behavior.
- **Incoming Support Skill:** the engine checks the incoming owner's qualifying readiness, resources and other conditions at the admitted switch and automatically dispatches the eligible Support Skill once. Not every switch qualifies. Same-character swaps are no-ops and cannot retrigger Support; Critical Riposte is a separate owner transition. Explicit and implicit switches must use this same combat path without duplicate Support packets or costs.
  - Ordinary Support uses the reaction qualification captured for that switch. The simulator applies no independent Support cooldown. Each owner uses its purchased QTE level with applicable Resonance 3 bonuses. Owner recovery still gates subsequent inputs. The [Lacrimosa A6 window](../characters/lacrimosa/action-damage.md) and [Iroi's substitute](../characters/iroi/action-damage.md) have separate conditions.

`Blueprints/Share/Ability/GA_QTEBase` binds `StartLimitChangePlayer` to the QTE section. Its activation condition remains 20. The [activation and cost fields](energy-and-gauges.md#support-activation-metadata) leave native qualification and deduction unresolved. The start restriction supplies no end time. For example, `GA_Mint019_QTE.MontageToPlays[QTE]` selects `Mint_QTE`, where `BP_CantChangePlayerNS.EndLink.LinkValue` is 1.333238 s and the Move, AnySkill and Jump notify opens at 1.366703 s. These gates differ by 33,465 µs before any contact pause.

The DSL submits ordinary inputs and exposes read-only queries such as `.support.ready`. Support admission belongs to the engine.

### Automatic Normal on entry

**Observed in game.** If you switch near a target before a Normal, Dodge, Skill or Ultimate animation ends, the incoming character may perform the first Normal automatically. The outgoing [Skill can keep hitting](action-timing.md#redirect-skill-swaps). The exact cutoff for triggering the entry attack is unknown.

No extra Normal was visible when a Support Skill (QTE) triggered. With a charge and a target, [Daffodil's Phantom Step](../characters/daffodil/action-damage.md#executable-phantom-step-and-qualified-support-parry) has its own entry attack. Whether it always replaces the ordinary Normal remains unconfirmed.

**Early inputs.** In 120 FPS recordings, Daffodil's slash appeared about 350 ms after the HUD switched to her HP bar. A ready Skill pressed 150 ms after that change started without a separate visible slash. With Skill still on cooldown, a press at 158 ms left the slash intact. Lacrimosa and Haniel also went straight into ready Skills. These trials suggest that a Skill can replace a pending attack. They leave cancellation after the swing begins unresolved. An immediate Ultimate or Dodge may also prevent the attack, but neither has been verified.

**Client timing.** The client separates arrival (`Appear`) from the attack (`AppearMelee`). For example, `GA_Daffodill_Appear` uses `JumpSection_AutoAttackTarget` to enter `GA_Daffodill_Melee`. The attack uses the first Normal's damage event and can chain into Normal 2. In `Daffodill_Appear`, Skill is available from the start. In `Daffodill_AppearMelee`, the hit occurs at 186 ms and Skill opens at 283 ms. Both offsets are relative to the start of the attack section. The time from the switch to that section is unknown.

**Why the simulator omits this attack.** Most preset rotations immediately use a Skill or Ultimate after switching, or already request a Normal. That leaves little room for an extra hit. It would mainly help during a pause after switching, for example while waiting for a cooldown. Guessing when the attack starts could award unearned damage, Energy or Cycle, advance the combo or delay the next input.

To use a gap, [request the attack explicitly](../../NTE_DSL.md#aim-and-switching). Assuming no QTE or Phantom Step, this rotation gives Daffodil one Normal before her Skill.

```nte
sakiri skill;
daffodil swap;
daffodil attack;
daffodil skill;
```

The manual attack can have different timing. If the rotation already includes a delay, account for the attack's duration when setting the [next press](../../NTE_DSL.md#input-windows).

## 6. CLI execution and independent verification

See the [runbook examples](../../RUNBOOK.md#structured-research-examples) for native invocation.
Evaluating a scenario produces an auditable JSON receipt with initial state, step execution receipts, final actor states, and remaining resource pools.

## 7. Quality boundaries

The lifecycle module adheres to explicit quality boundaries:

- `lifecycle_model_complete: true`
- `combat_adapter_complete: false`
- `game_dps_computed: false`
