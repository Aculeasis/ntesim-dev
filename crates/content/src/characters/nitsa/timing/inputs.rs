use super::super::kit::Kit;
use super::*;
use crate::registry::traits::{ActionPolicy, FieldPolicy, InputBindings, StaminaProfile};
use crate::runtime_api::{
    ActionTiming, HeldAbilityContext, NormalActionOverride, PlungeInputContext,
    SinglePacketSupport, SourceAbility,
};
use crate::simulation::{
    GameActorConfig, GameHoldInput, GameScenarioRequest, PlayerInput, metadata::InputActionRole,
};

// The Skill family serializes this hold duration. Branch1 inherits its
// trigger check, so the exact Normal hold threshold remains provisional.
const HOLD_US: u64 = 150_000;
// BP_JumpSection on Nitsa_skill_Preskill_3 checks this duration.
const DREAD_HOLD_US: u64 = 300_000;
// Project the ordinary transition between the two Lockdown 1 contacts.
// This is montage progress, separate from the input-duration test.
const OPENER_PROGRESS_US: u64 = 300_000;
const BACK_CRITICAL_END: u64 = 914_741;
const ENTRY: SinglePacketSupport = SinglePacketSupport::new(
    QTE,
    SUPPORT,
    Kind::Support.hits()[0].1,
    Kind::Support.gates().recovery,
    Kind::Support.gates().switch,
    0,
)
.with_target_cap(Kind::Support.cap());

impl crate::characters::OwnerState for Box<super::super::State> {
    fn normal_recheck(&self, now: u64, _: Option<u64>) -> Option<u64> {
        let action = self.timing.action.as_ref()?;
        if !matches!(action.kind, Kind::Normal(_)) {
            return None;
        }
        let window = action.kind.chain()?;
        crate::characters::normal::queued_recheck(
            self.normal_stage,
            action.deadline(action.kind.gates().recovery).ok(),
            action.deadline(window.start).ok()?..action.deadline(window.end).ok()?,
            now,
        )
    }

    fn normal_stage(&self, now: u64) -> Option<usize> {
        let action = self.timing.action.as_ref()?;
        let window = action.kind.chain()?;
        let close = action.deadline(window.end).ok()?;
        match action.kind {
            // Source guards can resolve at the exact queued recovery boundary.
            Kind::Normal(_) => Some(crate::characters::normal::queued_stage(
                self.normal_stage,
                Some(action.deadline(action.kind.gates().recovery).ok()?),
                (now < close).then_some(action.deadline(window.start).ok()?),
                now,
            )),
            Kind::Riposte => Some(usize::from(
                (action.deadline(window.start).ok()?..close).contains(&now),
            )),
            _ => None,
        }
    }

    fn reset_chain_effects(&mut self) {
        self.timing.riposte_until = 0;
    }

    fn pause_owner_action(
        &mut self,
        owner: usize,
        start: u64,
        duration: u64,
    ) -> Result<(), String> {
        self.timing.freeze(owner, start, duration)
    }
}

fn primary(ability: &str) -> Option<Kind> {
    Some(match ability {
        MELEE => Kind::Normal(0),
        SKILL => Kind::Sow,
        INTO => Kind::Into,
        DREAD => Kind::Dread1,
        BURST => Kind::Burst,
        QTE => Kind::Support,
        "GA_Nitsa_PerfectEvade" => Kind::Riposte,
        _ => return None,
    })
}

fn gate(actor: &ActorRuntime, ability: &str, now: u64, held: bool) -> Option<u64> {
    let state = actor.character.nitsa().ok()?;
    let action = state.timing.action.as_ref()?;
    let gates = action.kind.gates();
    if held && ability == MELEE && action.kind == Kind::Normal(0) {
        return action.deadline(OPENER_PROGRESS_US).ok();
    }
    let chain = match action.kind {
        Kind::Normal(_) | Kind::Riposte => ability == MELEE && !held,
        Kind::Into | Kind::Dread1 | Kind::Dread2 => {
            matches!(ability, SKILL | DREAD) && state.dread_stage != 0
        }
        Kind::Dread3 => ability == MELEE && held,
        _ => false,
    };
    if chain && let Some(range) = action.kind.chain() {
        let progress = if now < action.deadline(range.end).ok()? {
            range.start
        } else {
            gates.recovery
        };
        return action.deadline(progress).ok();
    }
    let progress = match ability {
        "jump"
            if action.kind == Kind::Normal(4) || now >= action.deadline(gates.recovery).ok()? =>
        {
            return None;
        }
        "jump" => gates.jump,
        "dash" | "move" => gates.movement.min(gates.recovery),
        "switch_actor" => gates.switch,
        SKILL | INTO | DREAD if action.kind == Kind::Normal(4) => 880_893,
        SKILL | INTO | DREAD if action.kind == Kind::Riposte => 0,
        MELEE | SKILL | INTO | DREAD | BURST => gates.any,
        _ => return None,
    };
    action.deadline(progress).ok()
}

fn dodge_gate(
    request: &GameScenarioRequest,
    actor: &ActorRuntime,
    ability: &str,
    now: u64,
) -> Option<u64> {
    let command = actor.character.nitsa().ok()?.timing.dodge?;
    let GameActionCommand::PlayerInput {
        timestamp_us,
        critical_success,
        ..
    } = request.actions.get(command)?
    else {
        return None;
    };
    let back = request.is_back_dash(command);
    if now >= actor.locked_until_us {
        return None;
    }
    let elapsed = match (*critical_success, back, ability) {
        (_, _, "switch_actor") | (true, true, BURST | CHECKMATE) => {
            return Some(actor.locked_until_us);
        }
        (true, false, BURST | CHECKMATE) => 1_081_178,
        (true, true, MELEE) => 383_000,
        (true, false, MELEE) => 283_000,
        (true, true, SKILL | INTO | DREAD) => 353_685,
        (true, false, SKILL | INTO | DREAD) => 416_610,
        (true, true, "jump") => 3_818,
        (true, false, "jump") => 165_438,
        (false, true, MELEE) => 381_949,
        (false, false, MELEE) => 406_044,
        (false, true, SKILL | INTO | DREAD | "jump") => 169_319,
        (false, false, SKILL | INTO | DREAD) => 0,
        (false, false, "jump") => 79_378,
        (false, true, BURST | CHECKMATE) => 388_624,
        (false, false, BURST | CHECKMATE) => 383_325,
        _ => return None,
    };
    timestamp_us.checked_add(elapsed)
}

// Native held commands represent the branch itself. Source inserts a Normal
// first unless the current montage already provides a held transition.
fn has_held_transition(action: Option<&Action>, duration_us: u64, now: u64) -> bool {
    let Some(action) = action else {
        return false;
    };
    match action.kind {
        Kind::Dread3 => {
            duration_us >= DREAD_HOLD_US
                && action
                    .kind
                    .chain()
                    .and_then(|window| action.deadline(window.end).ok())
                    .is_some_and(|end| now < end)
        }
        // GA_Nitsa_Melee has a held jump from each Lockdown section.
        Kind::Normal(_) => action
            .deadline(action.kind.gates().recovery)
            .is_ok_and(|end| now <= end),
        _ => false,
    }
}

fn checkmate_gate(request: &GameScenarioRequest, actor: &ActorRuntime, now: u64) -> Option<u64> {
    // A held Normal waits out Gambit so its opener can enter Lockdown.
    let riposte_until = actor.character.nitsa().ok()?.timing.riposte_until;
    gate(actor, MELEE, now, true)
        .or_else(|| dodge_gate(request, actor, CHECKMATE, now).map(|gate| gate.max(riposte_until)))
}

impl ActionPolicy for Kit {
    fn inputs(&self) -> InputBindings {
        InputBindings {
            jump: true,
            back_dash: true,
            stamina: StaminaProfile::Dash("Nitsa Dodge requires explicit combat stamina"),
            ..Default::default()
        }
    }

    fn primary_packet(&self, ability: &str) -> Option<&'static str> {
        Some(primary(ability)?.hits()[0].0)
    }

    fn project_action(&self, _name: &str, ability: &str, timing: &mut ActionTiming) {
        if let Some(kind) = primary(ability) {
            timing.hit_delay_us = kind.hits()[0].1;
            timing.recovery_us = kind.gates().recovery;
            timing.cooldown_us = match kind {
                Kind::Sow => SKILL_CD,
                Kind::Burst => 20_000_000,
                Kind::Into | Kind::Dread1 => 100_000,
                _ => 0,
            };
        }
    }

    fn select_source_ability(
        &self,
        _request: &GameScenarioRequest,
        actor: &ActorRuntime,
        cmd: &mut SourceAbility<'_>,
    ) -> Result<(), String> {
        if cmd.ability_id == SKILL && cmd.damage_effect_id == SOW {
            let (ability, effect) = super::super::select_skill(actor.character.nitsa()?);
            if ability != SKILL {
                let kind = Kind::select(effect, 0).ok_or("Unknown Nitsa Skill stage")?;
                cmd.ability_id = ability;
                cmd.damage_effect_id = effect;
                cmd.cooldown_us = 100_000;
                cmd.hit_delay_us = kind.hits()[0].1;
                cmd.recovery_us = kind.gates().recovery;
            }
        }
        Ok(())
    }

    fn validate_packet_admission(
        &self,
        _config: &GameActorConfig,
        actor: &ActorRuntime,
        ability: &str,
        packet: &str,
        now: u64,
    ) -> Result<(), String> {
        let state = actor.character.nitsa()?;
        if matches!(ability, SKILL | INTO | DREAD)
            && (ability, packet) != super::super::select_skill(state)
        {
            return Err(
                "Nitsa Skill does not match her current Thoughts and Dread Manifest stage".into(),
            );
        }
        if packet == RIPOSTE && now >= state.timing.riposte_until {
            return Err("Nitsa Riposte requires a successful Critical Dodge".into());
        }
        if packet == CHECKMATE && state.emotion == 0 {
            return Err("Nitsa Checkmate requires Condensed Emotion".into());
        }
        Ok(())
    }

    // The notify starts Sow Fear's own timer. Both replacement GAs have independent cooldowns.
    fn preserves_cooldown(&self, ability: &str, _packet: &str) -> bool {
        ability == SKILL
    }

    fn recovery_lock_override(
        &self,
        request: &GameScenarioRequest,
        actor: &ActorRuntime,
        ability: &str,
        now: u64,
    ) -> Option<u64> {
        if !request.uses_source_timing() {
            return None;
        }
        gate(actor, ability, now, false).or_else(|| dodge_gate(request, actor, ability, now))
    }

    fn producer_release(&self, actor: &ActorRuntime) -> Option<u64> {
        let action = actor.character.nitsa().ok()?.timing.action.as_ref()?;
        let launch = match action.kind {
            Kind::Dread1 => 505_549,
            Kind::Dread3 => 666_230,
            _ => return None,
        };
        action.deadline(launch).ok()
    }

    fn launched_contact(&self, effect: &str, remaining: u64) -> bool {
        launched(effect, remaining)
    }

    fn held_starts_with_normal(
        &self,
        ability: &str,
        actor: &ActorRuntime,
        hold: GameHoldInput,
        now: u64,
    ) -> bool {
        if ability != MELEE
            || hold.duration_us < HOLD_US
            || hold.moving
            || hold.reserved_stocks.is_some()
        {
            return false;
        }
        let Ok(state) = actor.character.nitsa() else {
            return false;
        };
        if state.emotion == 0 || now < state.timing.riposte_until {
            return false;
        }
        !has_held_transition(state.timing.action.as_deref(), hold.duration_us, now)
    }

    fn validate_held_ability(&self, ctx: &HeldAbilityContext<'_>) -> Result<(), String> {
        if ctx.ability_id != MELEE
            || ctx.damage_effect_id != N1
            || ctx.request.plunge_inputs.contains_key(&ctx.command)
            || ctx.input.moving
            || ctx.input.reserved_stocks.is_some()
        {
            return Err("Nitsa Checkmate requires a stationary held Normal".into());
        }
        Ok(())
    }

    fn held_normal(
        &self,
        _request: &GameScenarioRequest,
        _command: usize,
        actor: &ActorRuntime,
        input: GameHoldInput,
        now: u64,
    ) -> Result<Option<NormalActionOverride>, String> {
        let state = actor.character.nitsa()?;
        // Only the Branch1 jump checks for Buff_Nitsa_E3_End.
        if input.duration_us < HOLD_US || state.emotion == 0 {
            return Ok(None);
        }
        if !has_held_transition(state.timing.action.as_deref(), input.duration_us, now) {
            return Err(
                "Nitsa Checkmate requires Lockdown or a direct Dread Manifest transition".into(),
            );
        }
        Ok(Some(NormalActionOverride {
            packet: CHECKMATE,
            role: None,
            timing: Some((
                Kind::Checkmate.gates().recovery,
                Kind::Checkmate.hits()[0].1,
            )),
        }))
    }

    fn normal_replacement_coordinate(&self, actor: &ActorRuntime, packet: &str) -> Option<usize> {
        (packet == CHECKMATE).then_some(actor.character.nitsa().ok()?.skill_coordinate)
    }

    fn held_recovery(
        &self,
        request: &GameScenarioRequest,
        actor: &ActorRuntime,
        ability: &str,
        input: GameHoldInput,
        now: u64,
    ) -> Result<Option<u64>, String> {
        let state = actor.character.nitsa()?;
        let dread = state
            .timing
            .action
            .as_ref()
            .is_some_and(|action| action.kind == Kind::Dread3);
        Ok(
            if state.emotion == 0
                || input.duration_us < HOLD_US
                || (dread && input.duration_us < DREAD_HOLD_US)
            {
                gate(actor, ability, now, false)
            } else {
                checkmate_gate(request, actor, now)
            },
        )
    }

    fn held_input_window(
        &self,
        request: &GameScenarioRequest,
        actor: &ActorRuntime,
        now: u64,
    ) -> Option<Result<u64, String>> {
        if actor.character.nitsa().ok()?.emotion == 0 {
            return None;
        }
        checkmate_gate(request, actor, now).map(Ok)
    }

    fn on_critical_dodge(&self, ctx: &mut CastContext<'_>) -> Result<(), String> {
        // PerfectEvadeBack ends before its Atk window. Front closes the window first.
        let duration = if ctx.request.is_back_dash(ctx.command_index) {
            BACK_CRITICAL_END
        } else {
            1_086_979
        };
        ctx.actor.character.nitsa_mut()?.timing.riposte_until =
            ctx.time_us
                .checked_add(duration)
                .ok_or("Nitsa Riposte deadline overflow")?;
        Ok(())
    }

    fn normal_action_override(
        &self,
        actor: &ActorRuntime,
        now: u64,
    ) -> Option<NormalActionOverride> {
        (now < actor.character.nitsa().ok()?.timing.riposte_until).then_some(NormalActionOverride {
            packet: RIPOSTE,
            role: Some(InputActionRole::CriticalRiposte),
            timing: Some((Kind::Riposte.gates().recovery, Kind::Riposte.hits()[0].1)),
        })
    }

    fn public_plunge(&self) -> Option<crate::build::PublicAction> {
        let recovery_us = Kind::Air.gates().recovery;
        Some(crate::build::PublicAction {
            command: GameActionCommand::InvokeAbility {
                timestamp_us: 0,
                actor_index: 0,
                ability_id: MELEE.into(),
                damage_effect_id: PLUNGE.into(),
                array_index: 0,
                atk_rate: crate::formula::Ratio::one(),
                scaling_stat: Default::default(),
                energy_cost: 0,
                recovery_us,
                cooldown_us: 0,
                hit_delay_us: Kind::Air.hits()[0].1,
            },
            advance_us: recovery_us,
        })
    }

    fn validate_plunge(&self, ctx: &PlungeInputContext<'_>) -> Result<(), String> {
        ctx.validate_landing(PLUNGE, "Nitsa")?;
        ctx.validate_recovery(Kind::Air.gates().recovery, "Nitsa plunge deadline overflow")
    }

    fn committed_input(
        &self,
        ctx: &mut CallbackContext<'_>,
        command: usize,
        owner: usize,
        input: PlayerInput,
    ) -> Result<(), String> {
        if matches!(input, PlayerInput::Dash | PlayerInput::Jump) {
            halt(ctx, owner)?;
            let actor = &mut ctx.state.actors[owner];
            actor.character.reset_normal_chain();
            if input == PlayerInput::Dash && ctx.request.uses_source_timing() {
                let GameActionCommand::PlayerInput {
                    critical_success, ..
                } = ctx.request.actions[command]
                else {
                    return Err("Nitsa Dodge requires a player input".into());
                };
                let duration = match (critical_success, ctx.request.is_back_dash(command)) {
                    (true, true) => BACK_CRITICAL_END,
                    (true, false) => 1_091_533,
                    (false, true) => 813_202,
                    (false, false) => 459_124,
                };
                actor.locked_until_us = ctx
                    .state
                    .current_time_us
                    .checked_add(duration)
                    .ok_or("Nitsa Dodge recovery overflow")?;
                actor.character.nitsa_mut()?.timing.dodge = Some(command);
            }
        }
        Ok(())
    }
}

fn halt(ctx: &mut CallbackContext<'_>, owner: usize) -> Result<(), String> {
    let state = ctx.state.actors[owner].character.nitsa_mut()?;
    let timing = std::mem::take(&mut state.timing);
    if let Some(action) = timing.action {
        action.cancel(ctx.queue, ctx.state.current_time_us);
        match action.kind {
            Kind::Checkmate => super::super::finish_checkmate(ctx, owner, action.command)?,
            Kind::Burst => state.clear_burst_snapshot(),
            _ => {}
        }
    }
    Ok(())
}

impl FieldPolicy for Kit {
    fn single_packet_support(&self) -> Option<&'static SinglePacketSupport> {
        Some(&ENTRY)
    }

    fn on_field_exit(
        &self,
        ctx: &mut CallbackContext<'_>,
        owner: usize,
        continue_redirect: bool,
    ) -> Result<(), String> {
        if !continue_redirect {
            halt(ctx, owner)?;
        }
        super::super::depart(ctx, owner)
    }

    fn interrupt_handler(&self) -> Option<crate::registry::traits::InterruptHandler> {
        Some(interrupt)
    }

    fn combat_transition_handler(
        &self,
    ) -> Option<crate::registry::traits::CombatTransitionHandler> {
        Some(super::super::combat_transition)
    }

    fn on_defeat(&self, actor: &mut ActorRuntime) {
        super::super::defeat(actor);
    }
}

fn interrupt(
    ctx: &mut CallbackContext<'_>,
    owner: usize,
    event_index: usize,
) -> Result<crate::simulation::GameActorInterruptReceipt, String> {
    let now = ctx.state.current_time_us;
    let actor = &ctx.state.actors[owner];
    let recovery = actor.locked_until_us;
    let cooldown = actor.ability_cooldowns.get(SKILL).copied();
    let timing = &actor.character.nitsa()?.timing;
    let command = timing
        .action
        .as_ref()
        .map(|action| action.command)
        .or(timing.dodge)
        .filter(|_| actor.hp > 0 && recovery > now);
    let count = ctx.queue.hit_delivery_count();
    if command.is_some() {
        halt(ctx, owner)?;
        let actor = &mut ctx.state.actors[owner];
        actor.character.reset_normal_chain();
        actor.interruptible_cast = false;
        actor.redirect_cast = None;
        actor.locked_until_us = now;
        actor.switch_action_locked_until_us = now;
    }
    Ok(crate::simulation::GameActorInterruptReceipt {
        event_index,
        actor_index: owner,
        time_us: now,
        interrupted_command_index: command,
        cancelled_hit_deliveries: count - ctx.queue.hit_delivery_count(),
        recovery_before_us: recovery,
        recovery_after_us: ctx.state.actors[owner].locked_until_us,
        skill_cooldown_before_us: cooldown,
        skill_cooldown_after_us: cooldown,
        field_cancelled: false,
    })
}
