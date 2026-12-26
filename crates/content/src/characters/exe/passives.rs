use super::*;
use crate::characters::packet_semantics::SUMMON_DAMAGE_TAG;
use crate::runtime_api::{
    ActorHitContext, CallbackContext, DamageContext, FinishDamage, FinishHitContext, HitModifiers,
    RecipientContext,
};
use crate::simulation::{GameEventPayload, GameEventReceipt};
use ntesim_data::reaction_values::ReactionResult;

pub(crate) fn reaction(
    ctx: &mut CallbackContext<'_>,
    result: &ReactionResult,
) -> Result<(), String> {
    let world = ctx.state.mode_clock.relative_us();
    for (owner, config) in ctx.request.actors.iter().enumerate() {
        if config.character_id != ID || ctx.state.actors[owner].hp == 0 {
            continue;
        }
        let state = ctx.state.actors[owner].character.exe_mut()?;
        state.update_rating(world, config, 200);
        if *result == ReactionResult::Nova && state.breakthrough >= 2 {
            let ss = RATING_TIERS[3] * 1_000_000;
            if state.rating_micro < ss {
                state.rating_micro = ss;
                events::receipt(
                    ctx,
                    owner,
                    "exe_extra_score",
                    GameEventPayload {
                        reaction: Some("Nova".into()),
                        ..Default::default()
                    },
                );
            }
        }
    }
    Ok(())
}

pub(crate) fn stack_damage(state: &State) -> Result<ExactFraction, String> {
    ExactFraction::new(state.total_stacks.into(), 40)
}

pub(crate) fn damage_bonus(
    ctx: &DamageContext<'_>,
    mut value: HitModifiers,
) -> Result<HitModifiers, String> {
    let state = ctx.actor.character.exe()?;
    if ctx.config.awakening.has_effect(1)
        && ctx.damage_effect_id.starts_with("GE_Player_Exe_")
        && state.tier(ctx.world_time_us, ctx.config) >= 3
    {
        value = value.add_damage(ExactFraction::new(1, 5)?)?;
    }
    if ctx.config.awakening.has_effect(4) && is_echo(ctx.damage_effect_id) {
        value = value.add_damage(ExactFraction::new(3, 10)?)?;
    }
    value
        .add_atk_percent(atk_percent(ctx.actor, ctx.config, ctx.world_time_us)?)?
        .add_damage(stack_damage(state)?)
}

#[inline]
pub(crate) fn ally_modifiers(
    ctx: &RecipientContext<'_>,
    value: &mut HitModifiers,
) -> Result<(), String> {
    if !ctx.source_config.awakening.has_effect(4)
        || !ctx
            .packet
            .is_some_and(|packet| packet.semantic_tags.contains(SUMMON_DAMAGE_TAG))
    {
        return Ok(());
    }
    value.damage_bonus = value.damage_bonus.add(ExactFraction::new(1, 10)?)?;
    Ok(())
}

pub(crate) fn observe_ally_hit(
    ctx: &mut CallbackContext<'_>,
    owner: usize,
    hit: &crate::simulation::hit_history::SettledHit,
) -> Result<(), String> {
    if hit.applied_hp_loss == 0
        || hit.actor_index == owner
        || ctx.state.actors[owner].hp == 0
        || ctx.state.actors[owner].character.exe()?.breakthrough < 4
    {
        return Ok(());
    }
    let source = &ctx.state.actors[hit.actor_index];
    let packet = ctx
        .state
        .hit_packet(hit.metadata_id)
        .ok_or("Exe hit metadata missing")?;
    use crate::characters::{blackbird, haniel, iroi, nanally};
    let effect = packet.effect;
    let instance = match effect {
        crate::weapons::police_rat::arc::DAMAGE_EFFECT_ID => Some(SummonInstance::OfficerWhisker(
            source.equipment.police_rat.generation,
        )),
        blackbird::bird::PACKET => {
            blackbird::bird::summon_instance(source).map(SummonInstance::Character)
        }
        haniel::hootie::ENSEMBLE => {
            haniel::hootie::summon_instance(source).map(SummonInstance::Character)
        }
        _ => iroi::regression::summon_instance(source, effect)
            .or_else(|| nanally::underboss::active_summon_instance(source, effect))
            .map(SummonInstance::Character),
    };
    let Some(instance) = instance else {
        return Ok(());
    };
    let state = ctx.state.actors[owner].character.exe_mut()?;
    if state.total_stacks >= 4 {
        return Ok(());
    }
    let stacks = state
        .summon_stacks
        .entry((hit.actor_index, instance))
        .or_default();
    if *stacks >= 2 {
        return Ok(());
    }
    *stacks += 1;
    state.total_stacks += 1;
    let count = u32::from(state.total_stacks);
    events::receipt(
        ctx,
        owner,
        "exe_burst_overclock",
        GameEventPayload {
            stacks: Some(count),
            ..Default::default()
        },
    );
    Ok(())
}

pub(crate) fn on_hit(ctx: &mut ActorHitContext<'_>) -> Result<(), String> {
    if ctx.damage_effect_id == QTE && ctx.target_alive && ctx.applied_hp_loss > 0 {
        let outcome = if ctx.request.targets[ctx.target_index].control_immune {
            "control_immune"
        } else {
            "launched"
        };
        ctx.trace.detail(|| GameEventReceipt {
            time_us: ctx.time_us,
            phase: "ProcCallback".into(),
            event_kind: "exe_remote_control".into(),
            active_actor: ctx.active_actor_index,
            hit_index: Some(ctx.hit_index),
            from_actor: Some(ctx.actor_index),
            to_actor: None,
            energy_change: None,
            energy_fanout: None,
            data: Some(GameEventPayload {
                target_index: Some(ctx.target_index),
                outcome: Some(outcome.into()),
                ..Default::default()
            }),
        });
    }
    super::combat::resource_on_hit(ctx)
}

pub(crate) fn finish(
    ctx: &FinishHitContext<'_>,
    owner: usize,
) -> Result<Option<FinishDamage>, String> {
    let state = ctx.state.actors[owner].character.exe()?;
    let target = &ctx.state.targets[ctx.target_index];
    if owner != ctx.parent_actor
        || ctx.metadata.packet.damage_effect_id != BRANCH
        || target.hp_current == 0
        || !state.shader_active(ctx.state.mode_clock.relative_us())
        || state.finish_target != Some((ctx.parent_command, ctx.target_index))
    {
        return Ok(None);
    }
    Ok(Some(FinishDamage {
        owner,
        ability_id: MELEE,
        damage_effect_id: EXECUTE,
    }))
}
