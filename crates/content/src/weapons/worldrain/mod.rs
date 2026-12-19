pub(crate) fn validate_deadline(
    ctx: &crate::gear::validation::DeadlineContext<'_>,
    duration_us: &u64,
) -> Result<(), String> {
    if ctx.action.input_role == Some(crate::simulation::metadata::InputActionRole::RedirectSkill) {
        ctx.time_us
            .checked_add(*duration_us)
            .ok_or_else(|| format!("action {} Worldrain deadline overflow", ctx.action_index))?;
    }
    Ok(())
}
pub(crate) mod projection;
use crate::runtime_api::{CastContext, HitModifiers};
use crate::simulation::metadata::{DamageElement, InputActionRole, PacketMetadata};
use crate::simulation::{ExactFraction, GameActorConfig, GearProcConfig};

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
        let GearProcConfig::WorldrainDamage {
            cycle_intensity_bonus,
            duration_us,
            ..
        } = proc
        else {
            continue;
        };
        crate::simulation::state::apply_timed_buff(
            buffs,
            crate::simulation::state::TimedBuffDeclaration::reset(
                "worldrain.cycle_intensity",
                "weapon:fork_Worldrain",
                ntesim_core::buffs::dispatch::BuffRecipient::SelfActor,
                *duration_us,
                ntesim_core::buffs::dispatch::BuffStackingScope::PerSource,
                std::collections::BTreeMap::from([(
                    "cycle_intensity".into(),
                    ExactFraction::from_ratio(*cycle_intensity_bonus)?,
                )]),
            ),
            actor_index,
            world_time_us,
        )?;
    }
    Ok(())
}

pub(crate) fn damage_bonus(
    config: &GameActorConfig,
    packet: &PacketMetadata,
    mut modifiers: HitModifiers,
) -> Result<HitModifiers, String> {
    for proc in &config.gear_procs {
        let GearProcConfig::WorldrainDamage { damage_bonus, .. } = proc else {
            continue;
        };
        if packet.element != Some(DamageElement::Cosmos) {
            continue;
        }
        let source = packet
            .native_damage_source_category
            .as_deref()
            .ok_or_else(|| {
                format!(
                    "Worldrain requires damage source classification for Cosmos packet {}",
                    packet.damage_effect_id
                )
            })?;
        let category =
            source.strip_prefix("EExecutionDamageSourceCategory::DAMAGE_SOURCE_CATEGORY_");
        let eligible = match category {
            // Zero's extra hits and Elyms's Remembrance lack both required damage tags.
            Some("E" | "Q") => !matches!(
                packet.damage_effect_id.as_str(),
                "GE_Player_Female046_Skill_Kill_Damage_lv1"
                    | "GE_Player_Female046_Skill_Kill_Damage_lv2"
                    | "GE_Player_Female051_Skill_Kill_Damage_lv1"
                    | "GE_Player_Female051_Skill_Kill_Damage_lv2"
                    | "GE_Player_Elyms_XieTongSkillA1_Damage"
                    | "GE_Player_Elyms_XieTongSkillB1_Damage"
            ),
            // Hotori's time-stop plunge carries UltraSkill despite category X.
            Some("A" | "B" | "F" | "H" | "P" | "R" | "T" | "X" | "Z") => {
                packet.semantic_tags.contains("State.Damage.Skill")
                    || packet.semantic_tags.contains("State.Damage.UltraSkill")
            }
            _ => {
                return Err(format!(
                    "unsupported Worldrain damage source classification {source} for {}",
                    packet.damage_effect_id
                ));
            }
        };
        if eligible {
            modifiers = modifiers.add_damage(ExactFraction::from_ratio(*damage_bonus)?)?;
        }
    }
    Ok(modifiers)
}
