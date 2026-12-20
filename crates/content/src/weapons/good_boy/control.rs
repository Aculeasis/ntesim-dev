use crate::runtime_api::CastContext;
use crate::simulation::{ExactFraction, GameControlKind, GameEventPayload, GearProcConfig};
use ntesim_core::buffs::dispatch::{BuffDuration, BuffRecipient, BuffStackingScope};

pub(crate) fn on_control_attempt(
    ctx: &mut CastContext<'_>,
    kind: GameControlKind,
) -> Result<(), String> {
    // Live damage matches this upgrade even when Suppress is blocked.
    // See the Good Boy mechanics card for the likely game bug.
    if kind != GameControlKind::Suppress
        || ctx.action_metadata.input_role
            != Some(crate::simulation::metadata::InputActionRole::Ultimate)
    {
        return Ok(());
    }
    for proc in &ctx.config.gear_procs {
        let GearProcConfig::GoodBoyTeamAtk {
            team_atk_bonus,
            control_atk_bonus,
            ..
        } = proc
        else {
            continue;
        };
        if control_atk_bonus.numerator == 0 {
            continue;
        }
        let window = ctx.actor.equipment.good_boy;
        if window.command_index != Some(ctx.command_index)
            || window.upgraded
            || ctx.time_us >= window.expires_at_us
        {
            continue;
        }
        // A later same-name cast by another wearer owns the shared snapshot.
        let owns_window = ctx.buffs.instances().iter().any(|buff|
            buff.id == "buff_fork_mofeikesi_atk" && buff.source == "weapon:fork_mofeikesi"
            && buff.owner_actor == ctx.actor_index
            && matches!(buff.duration, BuffDuration::Timed { expires_at_us, .. } if expires_at_us == ctx.world_time_us + window.expires_at_us.saturating_sub(ctx.time_us))
        );
        if !owns_window {
            continue;
        }
        let total = ExactFraction::from_ratio(*team_atk_bonus)?
            .add(ExactFraction::from_ratio(*control_atk_bonus)?)?;
        let (command_index, event_index) = ctx.origins.identify(ctx.request, ctx.command_index)?;
        let grant = crate::modifiers::BuffGrantBuilder::new(
            ctx.actor_index,
            "buff_fork_mofeikesi_atk",
            "weapon:fork_mofeikesi",
        )
        .recipient(BuffRecipient::TeamAll)
        .stacking_scope(BuffStackingScope::Shared)
        .duration_us(window.expires_at_us - ctx.time_us)
        .stat("atk_percent", total)
        .receipt(
            "good_boy_control_atk",
            GameEventPayload {
                atk_percent: Some(total),
                command_index,
                event_index,
                target_index: Some(ctx.target_index),
                expires_at_us: Some(window.expires_at_us),
                ..Default::default()
            },
        )
        .into_event();
        crate::gear::schedule_cast_buff(ctx, grant)?;
        ctx.actor.equipment.good_boy.upgraded = true;
    }
    Ok(())
}
