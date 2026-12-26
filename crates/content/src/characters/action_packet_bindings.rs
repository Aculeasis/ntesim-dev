//! Source-bound relationships between an invoked action and its delivered packet.
//!
//! These declarations cover exact owner-child edges where the native damage
//! row names a different GameplayAbility than the initiating action.

#[derive(Clone, Copy, Debug)]
pub(crate) struct OwnerChildPacketBinding {
    pub(crate) packet_ga_name: &'static str,
}

const NANALLY_A3_CHILD: OwnerChildPacketBinding = OwnerChildPacketBinding {
    packet_ga_name: "GA_Nanally_Melee",
};

const NANALLY_UNDERBOSS_CHILD: OwnerChildPacketBinding = OwnerChildPacketBinding {
    packet_ga_name: "GA_Nanally_UltraSkill",
};

const NANALLY_AUTHORITY_CHILD: OwnerChildPacketBinding = OwnerChildPacketBinding {
    packet_ga_name: "GA_Nanally_Melee",
};

const CHIZ_RIPOSTE_CHILD: OwnerChildPacketBinding = OwnerChildPacketBinding {
    packet_ga_name: "GA_Chiichan073_PerfectEvade",
};

const HOTORI_KATANA_CHILD: OwnerChildPacketBinding = OwnerChildPacketBinding {
    packet_ga_name: "GA_Jin_UltraSkill_Melee",
};

pub(crate) fn resolve(
    character_id: &str,
    ability_id: &str,
    damage_effect_id: &str,
) -> Option<OwnerChildPacketBinding> {
    if character_id == super::exe::ID {
        let packet_ga_name = match (ability_id, damage_effect_id) {
            (super::exe::MELEE, super::exe::RIPOSTE) => "GA_Exe_PerfectEvade",
            (
                super::exe::SKILL | super::exe::BURST | super::exe::SUPPORT_ABILITY,
                super::exe::ECHO | super::exe::SHOCKWAVE,
            ) => super::exe::MELEE,
            _ => return None,
        };
        return Some(OwnerChildPacketBinding { packet_ga_name });
    }
    if character_id == super::hotori::CHARACTER_ID
        && ability_id == "GA_Jin_Melee"
        && damage_effect_id == super::hotori::plunge::TIME_STOP
    {
        return Some(OwnerChildPacketBinding {
            packet_ga_name: HOTORI_KATANA_CHILD.packet_ga_name,
        });
    }
    if character_id == "character:1025"
        && ability_id == "GA_Hathor_Melee"
        && matches!(
            damage_effect_id,
            super::hathor::secondary::RIPOSTE | super::hathor::secondary::RIPOSTE2
        )
    {
        return Some(OwnerChildPacketBinding {
            packet_ga_name: "GA_Hathor_PerfectEvade",
        });
    }
    if matches!(character_id, "character:1054" | "character:1021")
        || (character_id == "character:1036"
            && damage_effect_id == super::zankou::secondary::RIPOSTE)
    {
        return owner_secondary(character_id, ability_id, damage_effect_id);
    }
    if (character_id, ability_id, damage_effect_id)
        == (
            "character:1039",
            "GA_Fadia_Melee",
            super::fadia::secondary::RIPOSTE,
        )
    {
        return Some(OwnerChildPacketBinding {
            packet_ga_name: "GA_Fadia_ExtremEvadeAtk",
        });
    }
    if character_id == "character:1072"
        && ability_id == "GA_Radio072_Melee"
        && let Some(packet_ga_name) = super::linko::skill::riposte_binding(damage_effect_id)
    {
        return Some(OwnerChildPacketBinding { packet_ga_name });
    }
    direct_attack(character_id, ability_id, damage_effect_id)
        .or_else(|| legacy(character_id, ability_id, damage_effect_id))
}

/// Player attacks whose damage is authored on a different native ability.
/// Keep these edges separate from effects triggered by the attack.
pub(crate) fn direct_attack(
    character_id: &str,
    ability_id: &str,
    damage_effect_id: &str,
) -> Option<OwnerChildPacketBinding> {
    if character_id == super::nitsa::ID && ability_id == "GA_Nitsa_Melee" {
        let packet_ga_name = match damage_effect_id {
            "GE_Player_Nitsa_PerfectEvadeAttack_Damage" => "GA_Nitsa_Evade",
            "GE_Player_Nitsa_SuperSkill_End_1_Damage"
            | "GE_Player_Nitsa_SuperSkill_End_2_Damage"
            | "GE_Player_Nitsa_SuperSkill_End_3_Damage"
            | "GE_Player_Nitsa_SuperSkill_End_4_Damage"
            | "GE_Player_Nitsa_SuperSkill_End_4_Damage_Ex"
            | "GE_Player_Nitsa_Level3_Qiantai_1_Damage" => "GA_Nitsa_Skill",
            _ => return None,
        };
        return Some(OwnerChildPacketBinding { packet_ga_name });
    }
    if character_id == "character:1046" {
        return super::zero::female_direct_binding(ability_id, damage_effect_id)
            .map(|packet_ga_name| OwnerChildPacketBinding { packet_ga_name });
    }
    if character_id == "character:1025"
        && ability_id == "GA_Hathor_Skill"
        && super::hathor::cyclone::packet(damage_effect_id)
    {
        return Some(OwnerChildPacketBinding {
            packet_ga_name: "GA_Hathor_Skill2",
        });
    }
    if character_id == "character:1052"
        && ability_id == "GA_Jin_Melee"
        && matches!(
            damage_effect_id,
            "GE_Player_Jin_UltraSkillMelee1_Damage"
                | "GE_Player_Jin_UltraSkillMelee2_Damage"
                | "GE_Player_Jin_UltraSkillMelee2_1_Damage"
                | "GE_Player_Jin_UltraSkillMelee3_Damage"
                | "GE_Player_Jin_UltraSkillMelee3_1_Damage"
                | "GE_Player_Jin_UltraSkillMelee4_Damage"
                | "GE_Player_Jin_UltraSkillMelee4_1_Damage"
                | "GE_Player_Jin_UltraSkillMelee4_2_Damage"
                | "GE_Player_Jin_UltraSkillMelee4_3_Damage"
                | "GE_Player_Jin_UltraSkillMelee5_Damage"
                | "GE_Player_Jin_UltraSkillMelee5_1_Damage"
                | "GE_Player_Jin_UltraSkillMelee6_Damage"
                | "GE_Player_Jin_UltraSkillMelee6Pas2_Damage"
        )
    {
        return Some(HOTORI_KATANA_CHILD);
    }
    if character_id == "character:1039"
        && ability_id == "GA_Fadia_Melee"
        && matches!(
            damage_effect_id,
            "GE_Player_Fadia_UltraSkillMelee1_Damage"
                | "GE_Player_Fadia_UltraSkillMelee2_Damage"
                | "GE_Player_Fadia_UltraSkillMelee3_Damage"
                | "GE_Player_Fadia_UltraSkillMelee4_Damage"
                | "GE_Player_Fadia_UltraSkillMelee5_Damage"
                | "GE_Player_Fadia_UltraSkillMelee6_Damage"
                | "GE_Player_Fadia_UltraSkillMelee7_Damage"
                | "GE_Player_Fadia_UltraSkillMelee8_Damage"
        )
    {
        return Some(OwnerChildPacketBinding {
            packet_ga_name: "GA_Fadia_UltraSkill",
        });
    }
    if character_id == "character:1072"
        && ability_id == super::linko::skill::BURST
        && matches!(
            damage_effect_id,
            super::linko::skill::BURST_WAVE
                | super::linko::skill::FINISHER
                | super::linko::skill::FINISHER_A2
        )
    {
        return Some(OwnerChildPacketBinding {
            packet_ga_name: "GA_Radio072_SubUltraSkill",
        });
    }
    match (character_id, ability_id, damage_effect_id) {
        (
            "character:1042",
            super::blackbird::support::EVOLVED_ABILITY,
            super::blackbird::support::EVOLVED_PACKET,
        ) => Some(OwnerChildPacketBinding {
            packet_ga_name: super::blackbird::support::ABILITY,
        }),
        ("character:1023", "GA_Cang_Skill", "GE_Player_Cang_SkillA_Damage")
        | ("character:1023", "GA_Cang_Skill", "GE_Player_Cang_SkillA_Damage1")
        | ("character:1023", "GA_Cang_Skill", "GE_Player_Cang_SkillA_Damage2")
        | ("character:1023", "GA_Cang_Skill", "GE_Player_Cang_SkillB_Damage") => {
            Some(OwnerChildPacketBinding {
                packet_ga_name: "GA_Cang_SkillA",
            })
        }
        _ => None,
    }
}

fn legacy(
    character_id: &str,
    ability_id: &str,
    damage_effect_id: &str,
) -> Option<OwnerChildPacketBinding> {
    match (character_id, ability_id, damage_effect_id) {
        ("character:1046", "GA_Female046_Melee", super::zero::secondary::RIPOSTE) => {
            Some(OwnerChildPacketBinding {
                packet_ga_name: "GA_Female046_ExtremEvadeAtk",
            })
        }
        ("character:1046", "GA_Female046_Melee", super::zero::secondary::FEMALE_RIPOSTE) => {
            Some(OwnerChildPacketBinding {
                packet_ga_name: "GA_Female051_ExtremEvadeAtk",
            })
        }
        (
            "character:1073",
            "GA_Chiichan073_Melee",
            "GE_Player_Chiichan073_PerfectEvadeAttack1_Damage"
            | "GE_Player_Chiichan073_PerfectEvadeAttack2_Damage",
        ) => Some(CHIZ_RIPOSTE_CHILD),
        ("character:1071", "GA_Chaos071_Melee", super::chaos::secondary::RIPOSTE) => {
            Some(OwnerChildPacketBinding {
                packet_ga_name: "GA_Chaos071_PerfectEvade",
            })
        }
        ("character:1071", "GA_Chaos_Passive_1", super::chaos::remora::PACKET) => {
            Some(OwnerChildPacketBinding {
                packet_ga_name: "GA_Chaos071_UltraSkill",
            })
        }
        ("character:1057", "GA_Akane_Melee", super::akane::secondary::RIPOSTE) => {
            Some(OwnerChildPacketBinding {
                packet_ga_name: "GA_Akane_PerfectEvade",
            })
        }
        ("character:1090", "GA_Elyms_Melee", super::elyms::secondary::RIPOSTE) => {
            Some(OwnerChildPacketBinding {
                packet_ga_name: "GA_Elyms_PerfectEvade",
            })
        }
        ("character:1057", "GA_Akane_Passive_1", super::akane::passive::PACKET) => {
            Some(OwnerChildPacketBinding {
                packet_ga_name: "GA_Akane_Skill",
            })
        }
        ("character:1010", "GA_Nanally_Melee", super::nanally::riposte::PACKET) => {
            Some(OwnerChildPacketBinding {
                packet_ga_name: "GA_Nanally_ExtremEvadeAtk",
            })
        }
        ("character:1010", "GA_Nanally_Melee", super::nanally::riposte::CAT_PACKET) => {
            Some(OwnerChildPacketBinding {
                packet_ga_name: "GA_Nanally_UltraSkill",
            })
        }
        ("character:1019", "GA_Mint019_Melee", super::mint::riposte::PACKET) => {
            Some(OwnerChildPacketBinding {
                packet_ga_name: "GA_Mint_ExtremEvadeAtk",
            })
        }
        ("character:1003", "GA_Sagiri_Melee", super::sakiri::riposte::PACKET) => {
            Some(OwnerChildPacketBinding {
                packet_ga_name: "GA_Sagiri_ExtremEvadeAtk",
            })
        }
        ("character:1075", "GA_Oneiroi_Melee", super::iroi::riposte::PACKET) => {
            Some(OwnerChildPacketBinding {
                packet_ga_name: "GA_Oneiroi_PerfectEvade",
            })
        }
        ("character:1033", "GA_Adler_Melee", super::adler::riposte::PACKET) => {
            Some(OwnerChildPacketBinding {
                packet_ga_name: "GA_Adler_ExtremEvadeAtk",
            })
        }
        ("character:1070", "GA_Mitsuki_Melee", super::aurelia::riposte::PACKET) => {
            Some(OwnerChildPacketBinding {
                packet_ga_name: "GA_Mitsuki_PerfectEvade",
            })
        }
        ("character:1070", "GA_Mitsuki_Melee", super::aurelia::staccato::PERFECT_BULLET_PACKET) => {
            Some(OwnerChildPacketBinding {
                packet_ga_name: "GA_Mitsuki_PerfectEvadeAtkBullet",
            })
        }
        (
            "character:1070",
            "GA_Mitsuki_Melee",
            super::aurelia::staccato::PERFECT_BULLET_POWER_PACKET,
        ) => Some(OwnerChildPacketBinding {
            packet_ga_name: "GA_Mitsuki_PerfectEvadeAtkBullet_Power",
        }),
        ("character:1070", "GA_Mitsuki_Skill", super::aurelia::harmonics::PACKET)
        | ("character:1070", "GA_Mitsuki_Melee", super::aurelia::harmonics::PACKET) => {
            Some(OwnerChildPacketBinding {
                packet_ga_name: "GA_Mitsuki070_Passive_1",
            })
        }
        (
            "character:1055",
            "GA_Kuhara_Skill" | "GA_Kuhara_UltraSkill",
            "GE_Player_Kuhara_Seed_Damage"
            | "GE_Player_Kuhara_BudEnd_Damage"
            | "GE_Player_Kuhara_BudBoom_Damage",
        ) => Some(OwnerChildPacketBinding {
            packet_ga_name: "GA_Kuhara_Melee",
        }),
        ("character:1010", "GA_Nanally_QTE", "GE_Player_Nanally_Cat_QTE_Damage") => {
            Some(OwnerChildPacketBinding {
                packet_ga_name: "GA_Nanally_UltraSkill",
            })
        }
        ("character:1036", "GA_Zankou_Skill", "GE_Player_Zankou_DotDamage") => {
            Some(OwnerChildPacketBinding {
                packet_ga_name: "GA_Zankou_Melee",
            })
        }
        ("character:1010", "GA_Nanally_Skill", "GE_Nanally010_Lv3_Damage") => {
            Some(NANALLY_A3_CHILD)
        }
        (
            "character:1010",
            "GA_Nanally_UltraSkill" | "GA_Nanally_QTE",
            "GE_Nanally010_Lv3_Damage",
        ) => Some(NANALLY_AUTHORITY_CHILD),
        ("character:1010", "GA_Nanally_Melee", packet)
            if crate::characters::nanally::underboss::is_melee_child(packet) =>
        {
            Some(NANALLY_UNDERBOSS_CHILD)
        }
        ("character:1010", "GA_Nanally_Skill", "GE_Player_Nanally_Cat_Skill_Damage") => {
            Some(NANALLY_UNDERBOSS_CHILD)
        }
        ("character:1023", "GA_Cang_Melee", super::baicang::riposte::PACKET_ID) => {
            Some(OwnerChildPacketBinding {
                packet_ga_name: "GA_Cang_PerfectEvade",
            })
        }
        ("character:1042", "GA_BlackBird_Melee", super::blackbird::secondary::RIPOSTE) => {
            Some(OwnerChildPacketBinding {
                packet_ga_name: "GA_BlackBird_PerfectEvade",
            })
        }
        (
            "character:1042",
            "GA_BlackBird_Evolve_Melee",
            super::blackbird::secondary::EVOLVE_RIPOSTE
            | super::blackbird::secondary::EVOLVE_RIPOSTE_EXTRA,
        ) => Some(OwnerChildPacketBinding {
            packet_ga_name: "GA_BlackBird_PerfectEvade",
        }),
        (
            "character:1042",
            super::blackbird::support::EVOLVED_ABILITY,
            super::blackbird::support::EVOLVED_EXTRA_PACKET,
        ) => Some(OwnerChildPacketBinding {
            packet_ga_name: super::blackbird::support::ABILITY,
        }),
        ("character:1039", super::fadia::effects::ABILITY, super::fadia::effects::PACKET) => {
            Some(OwnerChildPacketBinding {
                packet_ga_name: "GA_Fadia_Skill",
            })
        }
        (
            "character:1023",
            super::baicang::fadia_assist::ABILITY,
            super::baicang::fadia_assist::PACKET,
        ) => Some(OwnerChildPacketBinding {
            packet_ga_name: "GA_Cang_Melee",
        }),
        _ => None,
    }
}

fn owner_secondary(
    character: &str,
    ability: &str,
    effect: &str,
) -> Option<OwnerChildPacketBinding> {
    let packet_ga_name = match (character, ability, effect) {
        ("character:1036", "GA_Zankou_Melee", super::zankou::secondary::RIPOSTE) => {
            "GA_Zankou_PerfectEvade"
        }
        ("character:1054", "GA_Daffodill_QTE", super::daffodil::phantom::APPEAR_SUCCESS) => {
            "GA_Daffodill_Melee"
        }
        ("character:1054", "GA_Daffodill_Melee", super::daffodil::secondary::RIPOSTE) => {
            "GA_Daffodill_PerfectEvade"
        }
        ("character:1021", "GA_Edgar_Melee", super::edgar::secondary::RIPOSTE) => {
            "GA_Edgar_PerfectEvade"
        }
        _ => return None,
    };
    Some(OwnerChildPacketBinding { packet_ga_name })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_ripostes_share_the_same_child_classification() {
        use crate::characters::zero::secondary::{FEMALE_RIPOSTE, RIPOSTE};
        for effect in [RIPOSTE, FEMALE_RIPOSTE] {
            assert!(resolve("character:1046", "GA_Female046_Melee", effect).is_some());
            assert!(direct_attack("character:1046", "GA_Female046_Melee", effect).is_none());
        }
    }

    #[test]
    fn child_bindings_are_exact_owner_action_packet_edges() {
        assert!(
            resolve(
                "character:1046",
                "GA_Female046_Skill",
                "GE_Player_Female051_Skill_Kill_Damage_lv1"
            )
            .is_some()
        );
        assert_eq!(
            resolve(
                "character:1010",
                "GA_Nanally_Skill",
                "GE_Nanally010_Lv3_Damage",
            )
            .unwrap()
            .packet_ga_name,
            "GA_Nanally_Melee"
        );
        assert!(
            resolve(
                "character:1046",
                "GA_Female046_UltraSkill",
                "GE_Player_Female051_Skill_Kill_Damage_lv1",
            )
            .is_none()
        );
    }
}
