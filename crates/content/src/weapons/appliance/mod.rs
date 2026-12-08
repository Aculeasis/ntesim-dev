use crate::HypothesisId;
mod config;
pub(crate) use config::validate_config;
pub(crate) mod projection;
use crate::runtime_api::{CastContext, HitModifiers};
use crate::simulation::metadata::PacketMetadata;
use crate::simulation::{ExactFraction, GameActorConfig, GearProcConfig};

pub(crate) const HYPOTHESIS_ID: HypothesisId = HypothesisId::WeaponsApplianceV1;

pub(crate) fn on_cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
    if ctx
        .config
        .gear_procs
        .iter()
        .any(|proc| matches!(proc, GearProcConfig::ApplianceDamage { .. }))
    {
        ctx.record_hypothesis(HYPOTHESIS_ID)?;
    }
    Ok(())
}

pub(crate) fn damage_bonus(
    config: &GameActorConfig,
    packet: &PacketMetadata,
    mut modifiers: HitModifiers,
) -> Result<HitModifiers, String> {
    for proc in &config.gear_procs {
        let GearProcConfig::ApplianceDamage { damage_bonus } = proc else {
            continue;
        };
        let source = packet
            .native_damage_source_category
            .as_deref()
            .ok_or_else(|| {
                format!(
                    "Appliance requires damage source classification for packet {}",
                    packet.damage_effect_id
                )
            })?;
        // The buff requires State.Damage.Skill. Use category E as the fallback
        // for packets without a specific tag binding.
        let category =
            source.strip_prefix("EExecutionDamageSourceCategory::DAMAGE_SOURCE_CATEGORY_");
        let eligible = match category {
            Some("E") => !matches!(
                packet.damage_effect_id.as_str(),
                "GE_Player_Oneiroi_Skill_Damage"
                    | "GE_Damage_sheep_gun_awaken2"
                    | "GE_Damage_sheep_trumpet_awaken2"
                    | "GE_Boss_017_act01_Dmg_05a_Steal_BP"
            ),
            Some("H") => matches!(
                packet.damage_effect_id.as_str(),
                "GE_Player_Oneiroi_SyringeAI_QTE_Guang_Damage"
                    | "GE_Player_Oneiroi_SyringeAI_QTE_Zhou_Damage"
            ),
            Some("A" | "B" | "F" | "P" | "Q" | "R" | "T" | "X" | "Z") => false,
            _ => {
                return Err(format!(
                    "unsupported Appliance damage source classification {source} for {}",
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
