//! Exact owner declarations for packet-level gameplay semantics.
//! Shared combat algorithms consume these tags without inferring them from IDs.

pub(crate) const BLOOD_DAMAGE_TAG: &str = "State.Damage.Dot.Blood";
pub(crate) const DOT_DAMAGE_TAG: &str = "State.Damage.Dot";
pub(crate) const FOLLOW_UP_DAMAGE_TAG: &str = "State.Damage.Followup";
pub(crate) use ntesim_data::native_action_metadata::SUMMON_DAMAGE_TAG;
/// Content-owned target-status label; it is not asserted to be the native
/// GameplayTag name because the frozen tables do not expose that binding.
pub(crate) const SCORCH_STATUS_TAG: &str = "ntesim.status.scorch";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PacketSemantics {
    pub(crate) tags: &'static [&'static str],
}

pub(crate) fn resolve(effect_id: &str) -> Option<PacketSemantics> {
    if effect_id.starts_with("GE_Player_Exe_")
        && ntesim_data::native_damage::cycle_add(
            ntesim_data::skill_levels::frozen::tables(),
            effect_id,
        )
        .is_ok_and(|value| value.is_some())
    {
        return Some(PacketSemantics {
            tags: &[SUMMON_DAMAGE_TAG],
        });
    }
    if effect_id == super::blackbird::bird::PACKET {
        return Some(PacketSemantics {
            tags: &[SUMMON_DAMAGE_TAG],
        });
    }
    let tags = match effect_id {
        // The charged Branch is Skill DMG despite its native A source category.
        "GE_Player_Radio072_Branch_Damage" => &["State.Damage", "State.Damage.Skill"][..],
        "GE_Player_Nitsa_Melee1_1_Damage"
        | "GE_Player_Nitsa_Melee1_2_Damage"
        | "GE_Player_Nitsa_Melee2_1_Damage"
        | "GE_Player_Nitsa_Melee2_2_Damage"
        | "GE_Player_Nitsa_Melee3_1_Damage"
        | "GE_Player_Nitsa_Melee3_2_Damage"
        | "GE_Player_Nitsa_Melee3_3_Damage"
        | "GE_Player_Nitsa_Melee4_1_Damage"
        | "GE_Player_Nitsa_Melee4_2_Damage"
        | "GE_Player_Nitsa_Melee4_3_Damage"
        | "GE_Player_Nitsa_Melee4_4_Damage"
        | "GE_Player_Nitsa_Melee5_1_Damage"
        | "GE_Player_Nitsa_Melee5_2_Damage" => &["State.Damage", "State.Damage.Melee"][..],
        "GE_Player_Nitsa_AirAttack_Damage" => &[
            "State.Damage",
            "State.Damage.Melee",
            "State.Damage.Branch.AirAttack",
        ][..],
        "GE_Player_Nitsa_QTE_Damage" => &[
            "State.Damage",
            "State.Damage.QTE",
            "State.Damage.TriggerParry",
        ][..],
        "GE_Player_Nitsa_Skill1_1_Damage"
        | "GE_Player_Nitsa_Skill1_2_Damage"
        | "GE_Player_Nitsa_Skill1_3_Damage"
        | "GE_Player_Nitsa_Skill1_4_Damage"
        | "GE_Player_Nitsa_Sup_Skill_2_Damage"
        | "GE_Player_Nitsa_Sup_Skill_3_Damage"
        | "GE_Player_Nitsa_Sup_Skill1_1_Damage"
        | "GE_Player_Nitsa_Sup_Skill1_2_Damage"
        | "GE_Player_Nitsa_Sup_Skill2_1_Damage"
        | "GE_Player_Nitsa_Sup_Skill3_2_Damage"
        | "GE_Player_Nitsa_SuperSkill_End_1_Damage"
        | "GE_Player_Nitsa_SuperSkill_End_2_Damage"
        | "GE_Player_Nitsa_SuperSkill_End_3_Damage"
        | "GE_Player_Nitsa_SuperSkill_End_4_Damage"
        | "GE_Player_Nitsa_SuperSkill_End_4_Damage_Ex" => &[
            "State.Damage",
            "State.Damage.TriggerParry",
            "State.Damage.Skill",
        ][..],
        "GE_Player_Nitsa_PerfectEvadeAttack_Damage" => &[
            "State.Damage",
            "State.Damage.PerfectEvadeDamage",
            "State.Damage.TriggerParry",
        ][..],
        "GE_Player_Nitsa_UltraSkill_Damage"
        | "GE_Player_Nitsa_UltraSkill_Damage1"
        | "GE_Player_Nitsa_UltraSkill_PsycheDamage"
        | "GE_Player_Nitsa_UltraSkill_PsychicallyDamage" => {
            &["State.Damage", "State.Damage.UltraSkill"][..]
        }
        "GE_Player_Nitsa_Blur_1_Damage"
        | "GE_Player_Nitsa_Level3_Qiantai_1_Damage"
        | "GE_Player_Nitsa_Level3_Houtai_1_Damage"
        | "GE_Player_Nitsa_Passive1_Damage"
        | "GE_Player_Nitsa_Passive1_1_Damage" => &["State.Damage", "State.Damage.Skill"][..],
        super::nanally::fair_duel::PACKET | super::nanally::authority::PACKET => &[
            "State.Damage",
            "State.Damage.Melee",
            "Ability.Player.Nanally.XieTongDamage",
            FOLLOW_UP_DAMAGE_TAG,
        ][..],
        packet if super::nanally::underboss::is_coordinated_packet(packet) => &[
            "State.Damage",
            "State.Damage.Melee",
            "Ability.Player.Nanally.XieTongDamage",
            "Ability.Player.Nanally.UltraSkillCat",
            FOLLOW_UP_DAMAGE_TAG,
            SUMMON_DAMAGE_TAG,
        ][..],
        "GE_Player_Lacrimosa_AirAttack_Damage" => &[
            "State.Damage",
            "State.Damage.Branch.AirAttack",
            "State.Damage.Melee",
        ][..],
        packet if super::lacrimosa::dot::is_blood_packet(packet) => &[
            "State.Damage",
            BLOOD_DAMAGE_TAG,
            DOT_DAMAGE_TAG,
            "State.Damage.Melee",
        ][..],
        super::hotori::plunge::NORMAL => &[
            "State.Damage",
            "State.Damage.Melee",
            "State.Damage.Branch.AirAttack",
        ][..],
        super::hotori::plunge::TIME_STOP => &[
            "State.Damage",
            "State.Damage.UltraSkill",
            "State.Damage.Branch.AirAttack",
        ][..],
        "GE_Player_Chaos_Skill1_Damage"
        | "GE_Player_Chaos_Skill2_Damage"
        | "GE_Player_Chaos_UltraSkill1_Damage"
        | "GE_Player_Chaos_UltraSkill2_Damage" => &[SUMMON_DAMAGE_TAG][..],
        "GE_Player_Zankou_Skill3_Damage"
        | "GE_Player_Zankou_Skill3_1_Damage"
        | "GE_Player_Zankou_Skill3_2_Damage"
        | "GE_Player_Zankou_Skill4_Damage"
        | "GE_Player_Zankou_Skill4_1_Damage"
        | "GE_Player_Zankou_Skill4_2_Damage" => &[
            "State.Damage",
            "State.Damage.TriggerParry",
            "State.Damage.Skill",
            FOLLOW_UP_DAMAGE_TAG,
            "Ability.Player.Nanally.XieTongDamage",
        ][..],
        "GE_Player_Zankou_MagicUltraSkill1_Damage" | "GE_Player_Zankou_MagicUltraSkill2_Damage" => {
            &[
                "State.Damage",
                "State.Damage.UltraSkill",
                FOLLOW_UP_DAMAGE_TAG,
                "Ability.Player.Nanally.XieTongDamage",
                "Ability.Player.Zankou.UltraSkill",
                "Ability.Player.Zankou.MagicUltra",
            ][..]
        }
        "GE_Player_Zankou_MagicMelee1_Damage"
        | "GE_Player_Zankou_MagicMelee2_Damage"
        | "GE_Player_Zankou_MagicMelee2_1_Damage"
        | "GE_Player_Zankou_MagicMelee2_2_Damage"
        | "GE_Player_Zankou_MagicMelee3_Damage"
        | "GE_Player_Zankou_MagicMelee3_1_Damage"
        | "GE_Player_Zankou_MagicMelee4_Damage"
        | "GE_Player_Zankou_MagicMelee4_1_Damage"
        | "GE_Player_Zankou_MagicBranch1_Damage"
        | "GE_Player_Zankou_MagicBranch2_Damage"
        | "GE_Player_Zankou_MagicBranch3_Damage"
        | "GE_Player_Zankou_MagicBranch4_Damage" => &[
            "State.Damage",
            "State.Damage.Melee",
            FOLLOW_UP_DAMAGE_TAG,
            "Ability.Player.Nanally.XieTongDamage",
        ][..],
        "GE_Player_Zankou_DotDamage" => {
            &["State.Damage", "State.Damage.Dot", "State.Damage.Melee"][..]
        }
        "GE_Player_Zankou_DotUltraDamage" => &[
            "State.Damage",
            "State.Damage.Dot",
            "State.Damage.UltraSkill",
        ][..],
        "GE_Player_Cang_UltraSkill_Damage" => {
            &["State.Damage", "State.Damage.UltraSkill", DOT_DAMAGE_TAG][..]
        }
        super::baicang::plunge::PACKET_ID => &[
            "State.Damage",
            "State.Damage.Branch.AirAttack",
            "State.Damage.Melee",
        ][..],
        super::adler::plunge::PACKET => &["State.Damage", "State.Damage.Melee"][..],
        "GE_Player_Adler_Skill_Damage" => {
            &["State.Damage", "State.Damage.Skill", DOT_DAMAGE_TAG][..]
        }
        "GE_Player_Adler_Skill2_Damage" | "GE_Player_Adler_Skill3_Damage" => {
            &["State.Damage", "State.Damage.Skill", SUMMON_DAMAGE_TAG][..]
        }
        "GE_Player_Adler_UltraSkill_Damage" | "GE_Player_Adler_UltraSkill_Damage1" => {
            &["State.Damage", "State.Damage.UltraSkill", SUMMON_DAMAGE_TAG][..]
        }
        "GE_Player_Chiichan073_Skill1_CoinDamage" => &[
            "State.Damage",
            "State.Damage.Skill",
            "State.Damage.Skill.ChiichanCoin1",
        ][..],
        "GE_Player_Chiichan073_Skill2_CoinDamage" => &[
            "State.Damage",
            "State.Damage.Skill",
            "State.Damage.Skill.ChiichanCoin2",
        ][..],
        "GE_Player_Kuhara_Seed_Damage"
        | "GE_Player_Kuhara_BudEnd_Damage"
        | "GE_Player_Kuhara_BudBoom_Damage" => &[
            "State.Damage",
            "State.Damage.Attachment",
            "ntesim.damage.attachment",
        ][..],
        "GE_Player_Kuhara_SeedReaction_Damage" => &["State.Damage"][..],
        super::haniel::secondary::PLUNGE => &[
            "State.Damage",
            "State.Damage.Branch.AirAttack",
            "State.Damage.Melee",
        ][..],
        crate::characters::haniel::hootie::ENSEMBLE => {
            &["State.Damage", FOLLOW_UP_DAMAGE_TAG, SUMMON_DAMAGE_TAG][..]
        }
        crate::characters::haniel::hootie::SYMPHONY | crate::characters::haniel::hootie::EXTRA => {
            &["State.Damage", FOLLOW_UP_DAMAGE_TAG][..]
        }
        crate::characters::elyms::on_the_line::XIETONG_A
        | crate::characters::elyms::on_the_line::XIETONG_B => {
            &["State.Damage", FOLLOW_UP_DAMAGE_TAG][..]
        }
        _ => return None,
    };
    Some(PacketSemantics { tags })
}
