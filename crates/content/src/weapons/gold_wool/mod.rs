pub(crate) fn validate_deadline(
    ctx: &crate::gear::validation::DeadlineContext<'_>,
    duration_us: &u64,
) -> Result<(), String> {
    let action = ctx.action;
    let t = ctx.time_us;
    let i = ctx.action_index;
    if matches!(
        action.input_role,
        Some(
            crate::simulation::metadata::InputActionRole::RedirectSkill
                | crate::simulation::metadata::InputActionRole::Ultimate
        )
    ) {
        t.checked_add(*duration_us)
            .ok_or_else(|| format!("action {i} gear proc deadline overflow"))?;
    }
    Ok(())
}
use crate::runtime_api::{CastContext, HitModifiers};
use crate::simulation::metadata::{DamageElement, InputActionRole, PacketMetadata};
use crate::simulation::{ExactFraction, GameActorConfig, GameEventPayload, GearProcConfig};
use ntesim_core::buffs::dispatch::BuffRecipient;

fn grant(
    owner: usize,
    crit_damage_bonus: crate::formula::Ratio,
    duration_us: u64,
) -> Result<crate::modifiers::TimedBuffGrant, String> {
    Ok(crate::modifiers::BuffGrantBuilder::new(
        owner,
        "gold_wool.crit_damage",
        "weapon:fork_GoldWool",
    )
    .recipient(BuffRecipient::SelfActor)
    .duration_us(duration_us)
    .stat_ratio("crit_damage_bonus", crit_damage_bonus)?
    .receipt(
        "gold_wool_crit_damage",
        GameEventPayload {
            crit_damage_bonus: Some(ExactFraction::from_ratio(crit_damage_bonus)?),
            duration_us: Some(duration_us),
            ..Default::default()
        },
    ))
}

pub(crate) fn on_skill_finish(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    owner: usize,
) -> Result<(), String> {
    let config = &ctx.request.actors[owner];
    if ctx.state.actors[owner].hp == 0
        || !crate::registry::skill_gear_trigger_on_finish(ctx.request, config)
    {
        return Ok(());
    }
    let grants: Vec<_> = config
        .gear_procs
        .iter()
        .filter_map(|proc| match proc {
            GearProcConfig::GoldWool {
                crit_damage_bonus,
                duration_us,
                ..
            } => Some((*crit_damage_bonus, *duration_us)),
            _ => None,
        })
        .collect();
    for (bonus, duration) in grants {
        grant(owner, bonus, duration)?.apply(ctx)?;
    }
    Ok(())
}

pub(crate) fn on_cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
    if !matches!(
        ctx.action_metadata.input_role,
        Some(InputActionRole::RedirectSkill | InputActionRole::Ultimate)
    ) {
        return Ok(());
    }
    for proc in &ctx.config.gear_procs {
        if let GearProcConfig::GoldWool {
            crit_damage_bonus,
            duration_us,
            ..
        } = proc
        {
            let grant = grant(ctx.actor_index, *crit_damage_bonus, *duration_us)?;
            crate::gear::schedule_cast_buff(
                ctx,
                crate::callbacks::ContentEvent::TimedBuffGrant(Box::new(grant)),
            )?;
        }
    }
    Ok(())
}

pub(crate) fn damage_bonus(
    config: &GameActorConfig,
    packet: &PacketMetadata,
    mut modifiers: HitModifiers,
) -> Result<HitModifiers, String> {
    if packet.element == Some(DamageElement::Lakshana) {
        for proc in &config.gear_procs {
            if let GearProcConfig::GoldWool { lakshana_bonus, .. } = proc {
                modifiers = modifiers.add_damage(ExactFraction::from_ratio(*lakshana_bonus)?)?;
            }
        }
    }
    Ok(modifiers)
}
