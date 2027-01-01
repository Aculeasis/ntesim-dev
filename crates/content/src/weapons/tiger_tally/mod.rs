pub(crate) mod arc;
pub(crate) fn validate_deadline(
    ctx: &crate::gear::validation::DeadlineContext<'_>,
    proc: &crate::simulation::GearProcConfig,
) -> Result<(), String> {
    let crate::simulation::GearProcConfig::TigerTallyAtk {
        duration_us,
        talisman_window_us,
        ..
    } = proc
    else {
        return Err("deadline validator received the wrong proc kind".into());
    };
    let full_decay_us = duration_us
        .checked_mul(2)
        .ok_or("Commander Tiger Talisman stack expiry overflow")?;
    for duration in [full_decay_us, *talisman_window_us] {
        crate::gear::validation::validate_cast_deadline(ctx, duration)?;
    }
    Ok(())
}
use crate::runtime_api::{CastContext, DamageContext, HitModifiers};
use crate::simulation::metadata::InputActionRole;
use crate::simulation::state::TimedBuffDeclaration;
use crate::simulation::{ExactFraction, GearProcConfig};
use ntesim_core::buffs::dispatch::{BuffRecipient, BuffStackingScope, DecayPolicy, RefreshPolicy};
use std::collections::BTreeMap;

pub(crate) const BUFF_ID: &str = "tiger_tally.normal_damage_up";
pub(crate) const ARC_BUFF_ID: &str = "tiger_tally.arc_boss_damage_up";
pub(crate) const SOURCE: &str = "weapon:fork_TigerTally";
pub(crate) const NORMAL_DAMAGE_BONUS_STAT: &str = "tiger_tally_normal_damage_bonus";
pub(crate) const BOSS_DAMAGE_BONUS_STAT: &str = "tiger_tally_boss_damage_bonus";

#[derive(Clone, Debug, Default)]
pub(crate) struct State {
    pub(crate) left_talisman_until_us: Option<u64>,
    pub(crate) right_talisman_until_us: Option<u64>,
    pub(crate) arc_ready: bool,
    pub(crate) arc_active_until_us: u64,
}

pub(crate) fn on_cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
    for proc in &ctx.config.gear_procs {
        let GearProcConfig::TigerTallyAtk {
            normal_damage_bonus,
            duration_us,
            talisman_window_us,
            ..
        } = proc
        else {
            continue;
        };
        if !matches!(
            ctx.action_metadata.input_role,
            Some(InputActionRole::RedirectSkill) | Some(InputActionRole::Ultimate)
        ) {
            continue;
        }
        let bonus = ExactFraction::from_ratio(*normal_damage_bonus)?;
        crate::simulation::state::apply_timed_buff(
            ctx.buffs,
            TimedBuffDeclaration {
                id: BUFF_ID.into(),
                source: SOURCE.into(),
                recipient: BuffRecipient::SelfActor,
                duration_us: *duration_us,
                stacking_scope: BuffStackingScope::PerSource,
                refresh_policy: RefreshPolicy::Reset,
                max_stacks: 2,
                decay_policy: DecayPolicy::OneByOne,
                stat_modifiers: BTreeMap::from([(NORMAL_DAMAGE_BONUS_STAT.into(), bonus)]),
            },
            ctx.actor_index,
            ctx.world_time_us,
        )
        .map_err(|error| format!("Commander Tiger Talisman buff grant failed: {error}"))?;

        let state = &mut ctx.actor.equipment.tiger_tally;
        if state.arc_ready || ctx.world_time_us < state.arc_active_until_us {
            continue;
        }
        let opposite_until_us = match ctx.action_metadata.input_role {
            Some(InputActionRole::RedirectSkill) => state.right_talisman_until_us,
            Some(InputActionRole::Ultimate) => state.left_talisman_until_us,
            _ => continue,
        };
        if opposite_until_us.is_some_and(|deadline| ctx.world_time_us < deadline) {
            state.left_talisman_until_us = None;
            state.right_talisman_until_us = None;
            state.arc_ready = true;
        } else {
            let deadline = ctx
                .world_time_us
                .checked_add(*talisman_window_us)
                .ok_or("Commander Tiger Talisman deadline overflow")?;
            match ctx.action_metadata.input_role {
                Some(InputActionRole::RedirectSkill) => {
                    state.left_talisman_until_us = Some(deadline);
                    state.right_talisman_until_us = None;
                }
                Some(InputActionRole::Ultimate) => {
                    state.left_talisman_until_us = None;
                    state.right_talisman_until_us = Some(deadline);
                }
                _ => unreachable!("talisman role was checked above"),
            }
        }
    }
    Ok(())
}

pub(crate) fn damage_bonus(
    ctx: &DamageContext<'_>,
    packet: &crate::simulation::metadata::PacketMetadata,
    mut modifiers: HitModifiers,
) -> Result<HitModifiers, String> {
    for proc in &ctx.config.gear_procs {
        let GearProcConfig::TigerTallyAtk { .. } = proc else {
            continue;
        };
        if let Some(stacked) = ctx.buff_stats.get(NORMAL_DAMAGE_BONUS_STAT)
            && receives_normal_bonus(packet)?
        {
            modifiers = modifiers.add_damage(ExactFraction::from_ratio(*stacked)?)?;
        }
        if ctx.target.is_boss
            && let Some(bonus) = ctx.buff_stats.get(BOSS_DAMAGE_BONUS_STAT)
        {
            modifiers = modifiers.add_damage(ExactFraction::from_ratio(*bonus)?)?;
        }
    }
    Ok(modifiers)
}

pub(crate) fn observe_effects(
    ctx: &mut crate::runtime_api::inspection::EffectInspection<'_>,
) -> Result<(), String> {
    let Some(arc) = ctx.state.buffs.instances().iter().find(|buff| {
        buff.owner_actor == ctx.slot && buff.id == ARC_BUFF_ID && buff.source == SOURCE
    }) else {
        return Ok(());
    };
    let Some(&bonus) = arc.stat_modifiers.get(BOSS_DAMAGE_BONUS_STAT) else {
        return Ok(());
    };
    for (index, target) in ctx.state.targets.iter().enumerate() {
        if target.hp_current > 0 && target.is_boss {
            ctx.against(
                &ctx.config.weapon_id,
                index,
                crate::simulation::GameTargetReason::TalismanBoss,
                ("damage_bonus", ExactFraction::from_ratio(bonus)?),
                crate::runtime_api::inspection::buff_deadline(arc),
                None,
            )?;
        }
    }
    Ok(())
}

fn receives_normal_bonus(
    packet: &crate::simulation::metadata::PacketMetadata,
) -> Result<bool, String> {
    if packet
        .semantic_tags
        .contains("State.Damage.PerfectEvadeDamage")
        || packet.native_damage_source_category.as_deref()
            == Some("EExecutionDamageSourceCategory::DAMAGE_SOURCE_CATEGORY_Z")
    {
        return Ok(true);
    }
    super::basic_attack_bonus_packet("Commander Tiger Talisman", packet)
}
