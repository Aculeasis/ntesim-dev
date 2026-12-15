pub(crate) mod awakenings;
pub(crate) mod kit;
pub(crate) mod normal;
pub(crate) mod pact;
mod parameters;
pub(crate) mod preview;
pub(crate) mod resource;
pub(crate) mod skill;

const BOX_CAP: usize = 10;

fn recipients(ctx: &crate::runtime_api::CastContext<'_>, cap: usize) -> Vec<usize> {
    std::iter::once(ctx.target_index)
        .chain((0..ctx.targets.len()).filter(|&index| index != ctx.target_index))
        .filter(|&index| ctx.targets[index].hp_current > 0)
        .take(cap)
        .collect()
}

pub(crate) const SUPPORT: crate::runtime_api::SinglePacketSupport =
    crate::runtime_api::SinglePacketSupport::new(
        "GA_Kuhara_QTE",
        "GE_Player_Kuhara_QTE_Damage",
        683_165,
        1_083_514,
        1_032_863,
        240_000,
    )
    .with_target_cap(BOX_CAP);

pub(crate) fn primary_packet(ability: &str) -> Option<&'static str> {
    match ability {
        "GA_Kuhara_Melee" => Some("GE_Player_Kuhara_Melee1_Damage"),
        "GA_Kuhara_Skill" => Some("GE_Player_Kuhara_Skill1_Damage"),
        "GA_Kuhara_UltraSkill" => Some("GE_Player_Kuhara_UltraSkill1_Damage"),
        "GA_Kuhara_QTE" => Some(SUPPORT.entry.damage_effect_id),
        _ => None,
    }
}

pub(crate) fn buff_duration(ability: &str) -> Option<u64> {
    if ability == "GA_Kuhara_Skill" {
        // Base duration: 25s (25_000_000 us) per DT_KuharaEffectFigure.json Buff_Kuhara_Bud_Duration = 25.0
        Some(parameters::PARAMETERS.pact_duration_us)
    } else {
        None
    }
}

// Common.EndAbilitySkill; retrieved configuration, selected timer model.
const BURST_END_US: u64 = 5_599_441;
pub(crate) const CINEMATIC_RELEASE: super::cinematics::Release =
    super::cinematics::Release::Notify {
        progress_us: BURST_END_US,
        montage: "Kuhara_UltraSkill",
    };
