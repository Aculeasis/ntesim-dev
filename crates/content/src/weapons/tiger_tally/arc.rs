use super::{ARC_BUFF_ID, BOSS_DAMAGE_BONUS_STAT, SOURCE, State};
use crate::formula::Ratio;
use crate::runtime_api::CallbackContext;
use crate::simulation::state::{TimedBuffDeclaration, apply_timed_buff};
use crate::simulation::{ExactFraction, GameActorConfig, GearProcConfig};
use ntesim_core::buffs::dispatch::{BuffRecipient, BuffStackingScope, DecayPolicy, RefreshPolicy};
use std::collections::BTreeMap;

pub(crate) const ABILITY: &str = "GA_ForkTrigger_TigerTally_ready";
// GA_ForkTrigger_TigerTally_ready uses CoolDwonCurveTable.GA_AbyssCard_CD_share.
pub(crate) const COOLDOWN_US: u64 = 1_000_000;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Parameters {
    pub(crate) duration_us: u64,
    damage_bonus: Ratio,
}

pub(crate) fn parameters(actor: &GameActorConfig) -> Result<Parameters, String> {
    crate::build::weapon_wearer_item(
        ntesim_data::stat_projection::frozen_tables(),
        &actor.character_id,
        "fork_TigerTally",
        "Commander Tiger Talisman",
    )?;
    actor
        .gear_procs
        .iter()
        .find_map(|proc| match proc {
            GearProcConfig::TigerTallyAtk {
                boss_damage_bonus,
                boss_damage_duration_us,
                ..
            } => Some(Parameters {
                duration_us: *boss_damage_duration_us,
                damage_bonus: *boss_damage_bonus,
            }),
            _ => None,
        })
        .ok_or_else(|| {
            "Arc: Commander Tiger Talisman requires equipped Ready-Ready with its projected passive"
                .into()
        })
}

pub(crate) fn unavailable(state: &State, world_time_us: u64) -> Option<&'static str> {
    if world_time_us < state.arc_active_until_us {
        Some("Arc: Commander Tiger Talisman is already active")
    } else if !state.arc_ready {
        Some("Arc: Commander Tiger Talisman requires a matched talisman pair")
    } else {
        None
    }
}

pub(crate) fn activate(
    ctx: &mut CallbackContext<'_>,
    actor_index: usize,
    parameters: Parameters,
) -> Result<(), String> {
    let now = ctx.state.mode_clock.relative_us();
    let deadline = now
        .checked_add(parameters.duration_us)
        .ok_or("Arc: Commander Tiger Talisman duration overflow")?;
    apply_timed_buff(
        &mut ctx.state.buffs,
        TimedBuffDeclaration {
            id: ARC_BUFF_ID.into(),
            source: SOURCE.into(),
            recipient: BuffRecipient::SelfActor,
            duration_us: parameters.duration_us,
            stacking_scope: BuffStackingScope::PerSource,
            refresh_policy: RefreshPolicy::Disallow,
            max_stacks: 1,
            decay_policy: DecayPolicy::AllAtOnce,
            stat_modifiers: BTreeMap::from([(
                BOSS_DAMAGE_BONUS_STAT.into(),
                ExactFraction::from_ratio(parameters.damage_bonus)?,
            )]),
        },
        actor_index,
        now,
    )
    .map_err(|error| format!("Arc: Commander Tiger Talisman grant failed: {error}"))?;
    let state = &mut ctx.state.actors[actor_index].equipment.tiger_tally;
    state.arc_ready = false;
    state.arc_active_until_us = deadline;
    Ok(())
}
