pub(crate) fn validate_deadline(
    ctx: &crate::gear::validation::DeadlineContext<'_>,
    duration_us: &u64,
) -> Result<(), String> {
    let action = ctx.action;
    let t = ctx.time_us;
    let i = ctx.action_index;
    if action.input_role == Some(crate::simulation::metadata::InputActionRole::RedirectSkill) {
        t.checked_add(*duration_us)
            .ok_or_else(|| format!("action {i} Call of the Twisted City deadline overflow"))?;
    }
    Ok(())
}
pub(crate) mod projection;
use crate::runtime_api::CastContext;
use crate::simulation::metadata::InputActionRole;
use crate::simulation::state::TimedBuffDeclaration;
use crate::simulation::{ExactFraction, GearProcConfig};
use ntesim_core::buffs::dispatch::{BuffRecipient, BuffStackingScope, DecayPolicy, RefreshPolicy};

pub(crate) fn on_cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
    for proc in &ctx.config.gear_procs {
        let GearProcConfig::CastleHealingBonus {
            healing_bonus,
            duration_us,
        } = proc
        else {
            continue;
        };
        if ctx.action_metadata.input_role == Some(InputActionRole::RedirectSkill) {
            let bonus = ExactFraction::from_ratio(*healing_bonus)?;
            crate::simulation::state::apply_timed_buff(
                ctx.buffs,
                TimedBuffDeclaration {
                    id: "call_of_the_twisted_city.healing_bonus".into(),
                    source: "weapon:fork_Castle".into(),
                    recipient: BuffRecipient::SelfActor,
                    duration_us: *duration_us,
                    stacking_scope: BuffStackingScope::PerSource,
                    refresh_policy: RefreshPolicy::Disallow,
                    max_stacks: 1,
                    decay_policy: DecayPolicy::AllAtOnce,
                    stat_modifiers: std::collections::BTreeMap::from([(
                        "healing_bonus".into(),
                        bonus,
                    )]),
                },
                ctx.actor_index,
                ctx.world_time_us,
            )
            .map_err(|error| format!("Call of the Twisted City buff grant failed: {error}"))?;
        }
    }
    Ok(())
}
