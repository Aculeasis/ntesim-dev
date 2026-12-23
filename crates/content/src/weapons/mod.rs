use crate::simulation::metadata::PacketMetadata;

pub(crate) mod appliance;
pub(crate) mod be_happy;
pub(crate) mod bit_game;
pub(crate) mod bittercake;
pub(crate) mod black_book;
pub(crate) mod blast_candy;
pub(crate) mod bopu;
pub(crate) mod boxing_candy;
pub(crate) mod butterfly;
pub(crate) mod castle;
pub(crate) mod crowbar;
pub(crate) mod demon_blade;
pub(crate) mod dotted_horizon;
pub(crate) mod dustbin;
pub(crate) mod echoes_on_hold;
pub(crate) mod eternal_waltz;
pub(crate) mod far_side_moon;
pub(crate) mod forgotten;
pub(crate) mod gold_record;
pub(crate) mod gold_wool;
pub(crate) mod good_boy;
pub(crate) mod jiaojuan;
pub(crate) mod jingmotingyuan;
pub(crate) mod kite;
pub(crate) mod knight_candy;
pub(crate) mod koinobori;
pub(crate) mod lone_pawn;
pub(crate) mod lunarphase;
pub(crate) mod mamen;
pub(crate) mod marching_beyond_time;
pub(crate) mod mind_royale;
pub(crate) mod moon;
pub(crate) mod motor_candy;
pub(crate) mod nakupeda;
pub(crate) mod nest_bird;
pub(crate) mod noros;
pub(crate) mod oraora;
pub(crate) mod paper_plane;
pub(crate) mod police_rat;
pub(crate) mod prokaryon;
pub(crate) mod raging_flames;
pub(crate) mod rishi;
pub(crate) mod rose;
mod settlement;
pub(crate) mod snowman;
pub(crate) mod spider;
pub(crate) mod thief_candy;
pub(crate) mod tiger_tally;
pub(crate) mod tuansanlang;
pub(crate) mod twinbirds;
pub(crate) mod validation;
pub(crate) mod whale;
pub(crate) mod worldrain;
pub(crate) mod wrong_gate;
pub(crate) mod yaodao;
pub(crate) mod yuren;

pub(crate) fn basic_attack_bonus_packet(
    weapon: &str,
    packet: &PacketMetadata,
) -> Result<bool, String> {
    // These bonuses require the native State.Damage.Melee tag. The frozen
    // damage source category is a fallback where packet tags are unavailable.
    if packet.semantic_tags.contains("State.Damage.Melee") {
        return Ok(true);
    }
    match packet.damage_effect_id.as_str() {
        "GE_Player_Exe_CloneAtk_Damage"
        | "GE_Player_Exe_CloneBoom_Damage"
        | "GE_Player_Radio072_Branch_Damage"
        | "GE_Xiaozhen_Skill1_Damage" => return Ok(false),
        "GE_Player_Exe_AirAttack_Damage"
        | "GE_Player_Hathor_AirAttack_Damage"
        | "GE_Player_Mitsuki_AirAttack_Damage"
        | "GE_Player_Nanally_AirAttack1_Damage"
        | "GE_Player_Mitsuki_PerfectAtkBullet_Damage"
        | "GE_Player_Mitsuki_PerfectAtkBullet_Power_Damage" => return Ok(true),
        _ => {}
    }
    let source = packet
        .native_damage_source_category
        .as_deref()
        .ok_or_else(|| {
            format!(
                "{weapon} requires damage source classification for packet {}",
                packet.damage_effect_id
            )
        })?;
    match source.strip_prefix("EExecutionDamageSourceCategory::DAMAGE_SOURCE_CATEGORY_") {
        Some("A") => Ok(true),
        Some("B" | "E" | "F" | "H" | "P" | "Q" | "R" | "T" | "X" | "Z") => Ok(false),
        _ => Err(format!(
            "unsupported {weapon} damage source classification {source} for {}",
            packet.damage_effect_id
        )),
    }
}
