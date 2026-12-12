use super::*;

#[test]
fn prokaryon_uses_packet_category_across_elements_and_rejects_invalid_configs() {
    super::support::assert_packet_categories(
        "weapon:fork_Prokaryon",
        GearProcConfig::ProkaryonDamage {
            damage_bonus: Ratio {
                numerator: 3,
                denominator: 25,
            },
        },
        "A",
        "E",
        "Ability.Skill",
    );
}

#[test]
fn prokaryon_delayed_hit_retains_wearer_eligibility_after_switching() {
    super::support::assert_off_field_weapon_damage(
        "weapon:fork_Prokaryon",
        GearProcConfig::ProkaryonDamage {
            damage_bonus: Ratio {
                numerator: 1,
                denominator: 5,
            },
        },
        "A",
    );
}
