mod config;
pub(crate) use config::validate_config;
pub(crate) mod projection;
use crate::runtime_api::CastContext;
use crate::simulation::metadata::InputActionRole;
use crate::simulation::state::{TimedBuffDeclaration, apply_timed_buff};
use crate::simulation::{ExactFraction, GameActorConfig, GearProcConfig};
use ntesim_core::buffs::dispatch::{BuffRecipient, BuffStackingScope, DecayPolicy, RefreshPolicy};
use std::collections::BTreeMap;

pub(crate) const BUFF_ID: &str = "crowbar.break_intensity";
pub(crate) const SOURCE: &str = "weapon:fork_Crowbar";

pub(crate) fn on_cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
    if ctx.action_metadata.input_role != Some(InputActionRole::RedirectSkill) {
        return Ok(());
    }
    grant(ctx.config, ctx.buffs, ctx.actor_index, ctx.world_time_us)
}

pub(crate) fn grant(
    config: &GameActorConfig,
    buffs: &mut ntesim_core::buffs::dispatch::BuffManager,
    actor_index: usize,
    world_time_us: u64,
) -> Result<(), String> {
    for proc in &config.gear_procs {
        let GearProcConfig::CrowbarBreak {
            break_intensity_bonus,
            duration_us,
        } = proc
        else {
            continue;
        };
        let bonus = ExactFraction::from_ratio(*break_intensity_bonus)?;
        let declaration = TimedBuffDeclaration {
            id: BUFF_ID.into(),
            source: SOURCE.into(),
            recipient: BuffRecipient::SpecificActor(actor_index),
            duration_us: *duration_us,
            stacking_scope: BuffStackingScope::PerSource,
            refresh_policy: RefreshPolicy::Disallow,
            max_stacks: 1,
            decay_policy: DecayPolicy::AllAtOnce,
            stat_modifiers: BTreeMap::from([("break_intensity".into(), bonus)]),
        };
        apply_timed_buff(buffs, declaration, actor_index, world_time_us)
            .map_err(|error| format!("Time Bandit buff failed: {error:?}"))?;
    }
    Ok(())
}
