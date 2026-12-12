use super::*;

#[test]
fn appliance_uses_packet_category_across_elements_and_rejects_invalid_configs() {
    super::support::assert_packet_categories(
        "weapon:fork_Appliance",
        GearProcConfig::ApplianceDamage {
            damage_bonus: Ratio {
                numerator: 3,
                denominator: 25,
            },
        },
        "E",
        "A",
        "Ability.Melee",
    );
}

#[test]
fn appliance_uses_native_skill_tags_where_iroi_packet_categories_differ() {
    let mut req = sample_s1_request();
    let actor = &mut req.actors[0];
    actor.character_id = "character:1075".into();
    actor.weapon_id = "weapon:fork_appliance".into();
    actor.gear_procs = vec![GearProcConfig::ApplianceDamage {
        damage_bonus: Ratio {
            numerator: 4,
            denominator: 25,
        },
    }];

    for (effect, expected_hundredths) in [
        ("GE_Player_Oneiroi_Skill_Damage", 10),
        ("GE_Player_Oneiroi_Skill_Gun_Damage", 26),
        ("GE_Damage_sheep_gun_awaken2", 10),
        ("GE_Damage_sheep_syringe_awaken2", 26),
        ("GE_Damage_sheep_trumpet_awaken2", 10),
        ("GE_Player_Oneiroi_GunAI_QTE_Guang_Damage", 10),
        ("GE_Player_Oneiroi_SyringeAI_QTE_Guang_Damage", 26),
        ("GE_Player_Oneiroi_SyringeAI_QTE_Zhou_Damage", 26),
        ("GE_Player_Oneiroi_TrumpetAI_QTE_Zhou_Damage", 10),
    ] {
        let (packet, _) = crate::simulation::metadata::cached_packet_by_id(
            &req.content_id,
            ntesim_data::skill_levels::frozen::tables(),
            effect,
        )
        .unwrap();
        let modifiers =
            crate::runtime_api::HitModifiers::new(ExactFraction::new(1, 10).unwrap()).unwrap();
        let applied = crate::weapons::appliance::damage_bonus(actor, &packet, modifiers).unwrap();
        assert_eq!(
            applied.damage_bonus,
            ExactFraction::new(expected_hundredths, 100).unwrap(),
            "{effect}"
        );
    }
}

#[test]
fn appliance_delayed_hit_retains_wearer_eligibility_after_switching() {
    super::support::assert_off_field_weapon_damage(
        "weapon:fork_Appliance",
        GearProcConfig::ApplianceDamage {
            damage_bonus: Ratio {
                numerator: 1,
                denominator: 5,
            },
        },
        "E",
    );
}
