pub(crate) fn validate_deadline(
    ctx: &crate::gear::validation::DeadlineContext<'_>,
    duration_us: &u64,
    cooldown_us: &u64,
) -> Result<(), String> {
    let action = ctx.action;
    let t = ctx.time_us;
    let i = ctx.action_index;
    if action.input_role == Some(crate::simulation::metadata::InputActionRole::RedirectSkill) {
        t.checked_add((*duration_us).max(*cooldown_us))
            .ok_or_else(|| format!("action {i} gear proc deadline overflow"))?;
    }
    Ok(())
}
use crate::modifiers::{BuffGrantBuilder, TimedBuffGrant};
use crate::runtime_api::{CallbackContext, CastContext};
use crate::simulation::metadata::InputActionRole;
use crate::simulation::{ExactFraction, GameEventPayload, GearProcConfig};

#[derive(Clone, Debug, Default)]
pub(crate) struct State {
    pub(crate) ready_at_us: u64,
}

fn grant(
    owner: usize,
    procs: &[GearProcConfig],
    state: &mut State,
    now: u64,
) -> Result<Option<TimedBuffGrant>, String> {
    for proc in procs {
        let GearProcConfig::NorosAtk {
            atk_bonus,
            duration_us,
            cooldown_us,
        } = proc
        else {
            continue;
        };
        if !super::settlement::reserve_cooldown(
            &mut state.ready_at_us,
            now,
            *cooldown_us,
            "Noros cooldown deadline overflow",
        )? {
            return Ok(None);
        }
        let atk_percent = ExactFraction::from_ratio(*atk_bonus)?;
        let grant = BuffGrantBuilder::new(owner, "buff_fork_nonos_atk", "weapon:fork_nonos")
            .duration_us(*duration_us)
            .stat("atk_percent", atk_percent)
            .receipt(
                "noros_atk",
                GameEventPayload {
                    atk_percent: Some(atk_percent),
                    duration_us: Some(*duration_us),
                    ..Default::default()
                },
            );
        return Ok(Some(grant));
    }
    Ok(None)
}

pub(crate) fn on_skill_finish(ctx: &mut CallbackContext<'_>, owner: usize) -> Result<(), String> {
    let config = &ctx.request.actors[owner];
    if ctx.state.actors[owner].hp == 0
        || !crate::registry::skill_gear_trigger_on_finish(ctx.request, config)
    {
        return Ok(());
    }
    if let Some(grant) = grant(
        owner,
        &config.gear_procs,
        &mut ctx.state.actors[owner].equipment.noros,
        ctx.state.current_time_us,
    )? {
        grant.apply(ctx)?;
    }
    Ok(())
}

pub(crate) fn on_cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
    if ctx.action_metadata.input_role != Some(InputActionRole::RedirectSkill) {
        return Ok(());
    }
    if let Some(grant) = grant(
        ctx.actor_index,
        &ctx.config.gear_procs,
        &mut ctx.actor.equipment.noros,
        ctx.time_us,
    )? {
        crate::gear::schedule_cast_buff(ctx, grant.into_event())?;
    }
    Ok(())
}
