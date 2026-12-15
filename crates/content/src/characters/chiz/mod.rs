pub(crate) mod awakenings;
pub(crate) mod barren;
pub(crate) mod cancel;
pub(crate) mod clock;
pub(crate) mod combat;
pub(crate) mod events;
pub(crate) mod finance;
pub(crate) mod kit;
pub(crate) mod market;
mod parameters;
pub(crate) mod passives;
pub(crate) mod pressed;
pub(crate) mod preview;
pub(crate) mod resource;
pub(crate) mod secondary;
pub(crate) mod skill;
mod source;
mod values;

// Burst uses separate sphere ranges.
const BOX_TARGET_CAP: usize = 10;

fn schedule_box(
    ctx: &mut crate::runtime_api::CastContext<'_>,
    effect: &str,
    time_us: u64,
) -> Result<String, String> {
    // Keep declaration order unless the aim needs a reserved slot.
    if ctx
        .targets
        .iter()
        .filter(|target| target.hp_current > 0)
        .nth(BOX_TARGET_CAP)
        .is_some()
    {
        ctx.schedule_native_capped_aoe_packet(effect, time_us, BOX_TARGET_CAP)
    } else {
        ctx.schedule_native_aoe_group(effect, time_us)
    }
}

pub(crate) fn buff_duration(ability: &str) -> Option<u64> {
    if ability == "GA_Chiichan073_UltraSkill" {
        Some(parameters::PARAMETERS.market_duration_us)
    } else {
        None
    }
}

pub(crate) fn primary_packet(ability: &str) -> Option<&'static str> {
    match ability {
        "GA_Chiichan073_Melee" => Some("GE_Player_Chiichan073_Melee1_Damage"),
        "GA_Chiichan073_Skill" => Some("GE_Player_Chiichan073_Skill1_1Damage"),
        "GA_Chiichan073_UltraSkill" => Some("GE_Player_Chiichan073_UltraSkill1_Damage"),
        _ => None,
    }
}

// Common.EndAbilitySkill; retrieved configuration, selected timer model.
const CINEMATIC_RELEASE_US: u64 = 4_250_937;
pub(crate) const CINEMATIC_RELEASE: super::cinematics::Release =
    super::cinematics::Release::Notify {
        progress_us: CINEMATIC_RELEASE_US,
        montage: "char_rabbit_ultraskill_1_Montage",
    };
