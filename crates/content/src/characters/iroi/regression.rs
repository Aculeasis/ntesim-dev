use crate::runtime_api::{CallbackContext, CastContext};
use crate::simulation::{
    ExactFraction, GameCausalTrigger,
    events::{GameEventData, ScheduledGameEvent},
};
use ntesim_core::execution::CausalPriority;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum LambType {
    Gun,
    Syringe,
    Trumpet,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Lamb {
    pub(super) kind: LambType,
    generation: u64,
    trigger: GameCausalTrigger,
}

fn lamb_packet_type(effect: &str) -> Option<LambType> {
    let row = effect.strip_prefix("GE_Player_Oneiroi_")?;
    let (name, action) = row.split_once('_')?;
    if !matches!(
        action,
        "Skill1_Damage" | "Skill2_Damage" | "QTE_Guang_Damage" | "QTE_Zhou_Damage"
    ) {
        return None;
    }
    Some(match name {
        "GunAI" => LambType::Gun,
        "SyringeAI" => LambType::Syringe,
        "TrumpetAI" => LambType::Trumpet,
        _ => return None,
    })
}

pub(crate) fn summon_instance(
    actor: &crate::simulation::state::ActorRuntime,
    effect: &str,
) -> Option<u64> {
    let kind = lamb_packet_type(effect)?;
    actor
        .character
        .iroi()
        .ok()?
        .regressed_allies
        .values()
        .find(|lamb| lamb.kind == kind)
        .map(|lamb| lamb.generation)
}

/// Only an installed lamb can continue issuing its autonomous skills on defeat.
pub(crate) fn autonomous_hit_survives_defeat(
    actor: &crate::simulation::state::ActorRuntime,
    ability: &str,
    effect: &str,
) -> bool {
    ability == "GA_Oneiroi_Skill"
        && super::awakenings::is_lamb_ai_skill(effect)
        && summon_instance(actor, effect).is_some()
}

fn lamb_type_for_slot(other_ally_index: usize) -> LambType {
    match other_ally_index % 3 {
        0 => LambType::Gun,
        1 => LambType::Syringe,
        _ => LambType::Trumpet,
    }
}

fn push_lamb_ai(
    queue: &mut crate::simulation::timer_queue::EventQueue,
    sequence: &mut u64,
    time_us: u64,
    absolute_limit_us: u64,
    owner: usize,
    ally_index: usize,
    lamb_type: LambType,
    skill_number: u8,
) -> Result<(), String> {
    if time_us > absolute_limit_us {
        return Ok(());
    }
    super::clock::push(
        queue,
        sequence,
        time_us,
        super::clock::Event::LambAi {
            owner,
            ally_index,
            lamb_type,
            skill_number,
        },
    )
}

/// Voluntary Regression retains the ally's HP while the lamb replaces its body.
pub(crate) fn body_present(
    state: &crate::simulation::state::GameSimulatorState,
    recipient: usize,
) -> bool {
    !state.actors.iter().any(|actor| {
        matches!(&actor.character, crate::characters::RuntimeState::Iroi(iroi)
            if iroi.regressed_allies.contains_key(&recipient))
    })
}

fn lamb_skill(lamb_type: LambType, skill_number: u8) -> Result<(&'static str, usize, u64), String> {
    Ok(match (lamb_type, skill_number) {
        (LambType::Gun, 1) => ("GE_Player_Oneiroi_GunAI_Skill1_Damage", 1, 1_500_000),
        (LambType::Gun, 2) => ("GE_Player_Oneiroi_GunAI_Skill2_Damage", 5, 10_000_000),
        (LambType::Syringe, 1) => ("GE_Player_Oneiroi_SyringeAI_Skill1_Damage", 1, 2_000_000),
        (LambType::Syringe, 2) => ("GE_Player_Oneiroi_SyringeAI_Skill2_Damage", 1, 9_000_000),
        (LambType::Trumpet, 1) => ("GE_Player_Oneiroi_TrumpetAI_Skill1_Damage", 1, 2_500_000),
        (LambType::Trumpet, 2) => ("GE_Player_Oneiroi_TrumpetAI_Skill2_Damage", 1, 8_500_000),
        _ => return Err("invalid Iroi lamb skill number".into()),
    })
}

fn install_lamb(
    request: &crate::simulation::GameScenarioRequest,
    state: &mut super::awakenings::State,
    queue: &mut crate::simulation::timer_queue::EventQueue,
    sequence: &mut u64,
    now: u64,
    owner: usize,
    ally: usize,
    trigger: GameCausalTrigger,
) -> Result<(), String> {
    if state.regressed_allies.contains_key(&ally) {
        return Ok(());
    }
    let order = request
        .actors
        .iter()
        .enumerate()
        .filter(|(index, actor)| *index != owner && actor.slot < request.actors[ally].slot)
        .count();
    let lamb = lamb_type_for_slot(order);
    // A revived ally can return under a different kind of causal trigger.
    // Allocate once per installation across all of this Iroi's lambs.
    state.lamb_generation = state
        .lamb_generation
        .checked_add(1)
        .ok_or("Iroi lamb generation overflow")?;
    state.regressed_allies.insert(
        ally,
        Lamb {
            kind: lamb,
            generation: state.lamb_generation,
            trigger,
        },
    );
    if state.revived_ally == Some(ally) {
        state.revived_ally = None;
    }
    for number in [1, 2] {
        let (_, _, cooldown) = lamb_skill(lamb, number)?;
        let at = now
            .checked_add(cooldown)
            .ok_or("Lamb AI cooldown overflow")?;
        state.lamb_cooldowns.insert((ally, number), at);
        push_lamb_ai(
            queue,
            sequence,
            at,
            request.absolute_limit_us,
            owner,
            ally,
            lamb,
            number,
        )?;
    }
    Ok(())
}

pub(crate) fn voluntary_regress_all_allies(ctx: &mut CastContext<'_>) -> Result<(), String> {
    let owner = ctx.actor_index;
    let mut others: Vec<usize> = (0..ctx.request.actors.len())
        .filter(|&idx| idx != owner)
        .collect();
    others.sort_by_key(|&idx| ctx.request.actors[idx].slot);
    let state = ctx.actor.character.iroi_mut()?;
    for ally in others {
        install_lamb(
            ctx.request,
            state,
            ctx.queue,
            ctx.sequence,
            ctx.time_us,
            owner,
            ally,
            GameCausalTrigger::Action {
                command_index: ctx.command_index,
            },
        )?;
    }
    Ok(())
}

pub(crate) fn on_ally_fallen(
    ctx: &mut CallbackContext<'_>,
    owner: usize,
    ally: usize,
    trigger: GameCausalTrigger,
) -> Result<(), String> {
    let state = ctx.state.actors[owner].character.iroi_mut()?;
    if owner == ally || state.regressed_allies.contains_key(&ally) {
        return Ok(());
    }
    if state.revived_ally == Some(ally) {
        return re_regress_ally(ctx, owner, ally, trigger);
    }
    install_lamb(
        ctx.request,
        state,
        ctx.queue,
        ctx.sequence,
        ctx.state.current_time_us,
        owner,
        ally,
        trigger,
    )?;
    if !state.dream_active {
        super::skill::grant_moon(
            &ctx.request.actors[owner],
            state,
            ExactFraction::new(20, 1)?,
        )?;
    }
    Ok(())
}

pub(crate) fn on_lamb_ai_tick(
    ctx: &mut CallbackContext<'_>,
    owner: usize,
    ally_index: usize,
    lamb_type: LambType,
    skill_number: u8,
) -> Result<(), String> {
    let state = ctx.state.actors[owner].character.iroi()?;
    let Some(lamb) = state.regressed_allies.get(&ally_index) else {
        return Ok(());
    };
    if !ctx.state.targets.iter().any(|t| t.hp_current > 0) {
        return Ok(());
    }

    let now = ctx.state.current_time_us;
    let (effect, count, cooldown) = lamb_skill(lamb_type, skill_number)?;

    let metadata = crate::simulation::metadata::resolve_requested_action_packet(
        &ctx.request.content_id,
        ntesim_data::skill_levels::frozen::tables(),
        &ctx.request.actors[owner].character_id,
        "GA_Oneiroi_Skill",
        effect,
        None,
    )?;
    let index = crate::characters::resonance::skill_coordinate(
        &ctx.request.actors[owner],
        "GA_Oneiroi_Skill",
    )?;
    let (atk_rate, _) = crate::simulation::inputs::coefficient(
        ctx.request,
        &ctx.request.actors[owner],
        "GA_Oneiroi_Skill",
        effect,
        index,
    )?;
    let command_key = ctx.state.origins.register(
        ctx.request,
        crate::simulation::GameAutonomousEventReceipt {
            actor_index: owner,
            active_actor_index: ctx.state.active_actor_index,
            ability_id: "GA_Oneiroi_Skill".into(),
            time_us: now,
            trigger: lamb.trigger,
            recipient_healing: None,
        },
    )?;

    for _ in 0..count {
        let mut shot_meta = metadata.clone();
        shot_meta.binding.energy_group_id = Some(crate::runtime_api::next_packet_group(
            owner,
            &mut ctx.state.actors[owner],
        )?);
        let shot_meta = std::sync::Arc::new(shot_meta);
        for target_index in super::sheep_targets(ctx.state) {
            crate::runtime_api::increment_sequence(ctx.sequence)?;
            ctx.queue.push(ScheduledGameEvent {
                time_us: now,
                priority: CausalPriority::HitDelivery,
                seq: *ctx.sequence,
                data: GameEventData::HitDelivery {
                    command_index: command_key,
                    actor_index: owner,
                    target_index,
                    ability_id: "GA_Oneiroi_Skill".into(),
                    damage_effect_id: effect.into(),
                    atk_rate,
                    scaling_stat: crate::simulation::NativeScalingStat::BaseAtk,
                    metadata: std::sync::Arc::clone(&shot_meta),
                },
            });
        }
    }

    let next_tick = now
        .checked_add(cooldown)
        .ok_or("Lamb AI cooldown overflow")?;
    ctx.state.actors[owner]
        .character
        .iroi_mut()?
        .lamb_cooldowns
        .insert((ally_index, skill_number), next_tick);
    push_lamb_ai(
        ctx.queue,
        ctx.sequence,
        next_tick,
        ctx.request.absolute_limit_us,
        owner,
        ally_index,
        lamb_type,
        skill_number,
    )?;

    Ok(())
}

pub(crate) fn revive_regression(
    request: &crate::simulation::GameScenarioRequest,
    state: &mut crate::simulation::state::GameSimulatorState,
    queue: &mut crate::simulation::timer_queue::EventQueue,
    iroi_actor_index: usize,
    target_ally_index: usize,
) -> Result<bool, String> {
    let a6 = request.actors[iroi_actor_index].awakening.has_effect(6);
    let iroi = state.actors[iroi_actor_index].character.iroi_mut()?;
    if !iroi.dream_active || !iroi.dream_is_ivory || iroi.revive_used_in_dream {
        return Ok(false);
    }

    if !iroi.regressed_allies.contains_key(&target_ally_index) {
        return Ok(false);
    }

    iroi.revive_used_in_dream = true;
    iroi.revived_ally = Some(target_ally_index);
    iroi.regressed_allies.remove(&target_ally_index);
    iroi.lamb_cooldowns.remove(&(target_ally_index, 1));
    iroi.lamb_cooldowns.remove(&(target_ally_index, 2));
    // Dead owners normally keep their unavailable-hit receipts at delivery.
    // Before restoring a defeated body, discard only the packets that its
    // own policy canceled. Voluntary Regression never invokes that rule.
    let was_defeated = state.actors[target_ally_index].hp == 0;
    let cancelled = |actor: usize, effect: &str| {
        was_defeated
            && actor == target_ally_index
            && crate::registry::cancel_owned_packet_after_defeat(&request.actors[actor], effect)
    };
    queue.retain_raw(|_, event| match &event.data {
        GameEventData::Content(crate::callbacks::ContentEvent::IroiClock(
            super::clock::Event::LambAi {
                owner, ally_index, ..
            },
        )) => *owner != iroi_actor_index || *ally_index != target_ally_index,
        GameEventData::HitDelivery {
            actor_index,
            damage_effect_id,
            ..
        } => !cancelled(*actor_index, damage_effect_id),
        GameEventData::FollowupHit { packet, .. } => {
            !cancelled(packet.actor_index, &packet.damage_effect_id)
        }
        _ => true,
    });

    // Settle restored HP and resources
    // With A6: 100% own MaxHP + 50 Cycle + 50 conventional Ultimate Energy directly
    // Without A6: 10% own current MaxHP (rounded once, at least 1)
    let max_hp = crate::simulation::state::HpMaxModifiers::new(&state.buffs)
        .for_actor(target_ally_index, &state.actors[target_ally_index])?;
    if a6 {
        let ally = &mut state.actors[target_ally_index];
        ally.hp = max_hp;
        ally.cycle_ledger.grant_direct(&mut ally.cycle, 50)?;
        ally.restore_energy(50)?;
    } else {
        let hp_10 = ExactFraction::new(u128::from(max_hp), 10)?.round_u64()?;
        state.actors[target_ally_index].hp = hp_10.max(1);
    }

    Ok(true)
}

pub(crate) fn re_regress_ally(
    ctx: &mut CallbackContext<'_>,
    iroi_actor_index: usize,
    ally_index: usize,
    trigger: GameCausalTrigger,
) -> Result<(), String> {
    let state = ctx.state.actors[iroi_actor_index].character.iroi_mut()?;
    install_lamb(
        ctx.request,
        state,
        ctx.queue,
        ctx.sequence,
        ctx.state.current_time_us,
        iroi_actor_index,
        ally_index,
        trigger,
    )?;

    if ctx.state.active_actor_index == ally_index {
        // Defeat already dispatched the outgoing body's field-exit callbacks.
        if ctx.state.actors[ally_index].hp > 0 {
            crate::simulation::pause::cancel_cinematic(ctx.state, ctx.queue, ally_index, None)?;
            crate::registry::on_field_exit(ctx, ally_index, false)?;
        }
        ctx.state.active_actor_index = iroi_actor_index;
        if ctx.state.actors[iroi_actor_index].hp > 0 {
            crate::registry::on_field_entry(ctx, iroi_actor_index, trigger)?;
        }
        crate::gear::on_switch(ctx, ally_index)?;
    }
    Ok(())
}
