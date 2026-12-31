use super::{configuration::compile_configuration, *};

fn compile(
    source: &str,
) -> Result<configuration::CompiledConfiguration, Vec<validation::Diagnostic>> {
    compile_configuration(
        &parse_nte(source).unwrap(),
        ntesim_data::stat_projection::frozen_tables(),
    )
}

const MINIMAL: &str = "options duration=20; mint char lvl=80/80 awakening=0 talent=8; target hp=100000 def=0 resist%=0; active mint;";

#[test]
fn party_stats_apply_once_to_the_final_roster_before_initial_hp() {
    let source = |before: &str, after: &str| {
        format!(
            "options duration=20 puka=1;
         const rate=0.04;
         {before}
         mint char lvl=80/80 awakening=0 talent=8 start_hp%=0.5;
         mint add stats hp=50 cr%=0.30;
         adler char lvl=80/80 awakening=0 talent=8;
         {after}
         target hp=100000 def=0 resist%=0; active mint;"
        )
    };
    let baseline = compile(&source("", "")).unwrap();
    let shared = compile(&source(
        "party add stats hp=100.1 cr%=rate atk%=0.1;",
        "party add stats hp=49.9 atk%=0.2;",
    ))
    .unwrap();
    let manual = compile(&source(
        "",
        "
        mint add stats hp=150 cr%=0.04 atk%=0.3;
        adler add stats hp=150 cr%=0.04 atk%=0.3;
    ",
    ))
    .unwrap();
    for (i, actor) in shared.actors.iter().enumerate() {
        assert_eq!(actor.contributions, baseline.actors[i].contributions);
        assert_eq!(
            serde_json::to_value(&actor.actor.static_stats).unwrap(),
            serde_json::to_value(&manual.actors[i].actor.static_stats).unwrap()
        );
        assert_eq!(actor.actor.initial_hp, manual.actors[i].actor.initial_hp);
        actor
            .projection
            .decomposition
            .validate_static_stats(&actor.actor.static_stats)
            .unwrap();
        assert!(
            actor
                .projection
                .decomposition
                .contributions
                .iter()
                .any(|row| row.source == crate::build::StatSource::Party
                    && row.attribute_id == "HPMaxAdd"
                    && row.amount == crate::simulation::ExactFraction::new(150, 1).unwrap())
        );
    }
    assert_eq!(
        shared.actors[0].actor.initial_hp,
        shared.actors[0].actor.initial_hp_max / 2
    );
    assert_eq!(
        shared.actors[1].actor.initial_hp,
        shared.actors[1].actor.initial_hp_max
    );
}

#[test]
fn party_stats_support_every_personal_stat_key() {
    let stats = "hp=100 hp%=0.1 atk=100 atk%=0.1 def=100 def%=0.1 cr%=0.04 cd%=0.1
        dmg%=0.1 anima%=0.1 chaos%=0.1 cosmos%=0.1 incantation%=0.1 lakshana%=0.1
        psyche%=0.1 mental%=0.1 heal%=0.1 shield%=0.1 ce%=0.1 ci=0.1 bi=0.1
        attack_dmg%=0.1 skill_dmg%=0.1 burst_dmg%=0.1 summon_dmg%=0.1
        resist_pen%=0.1 anima_pen%=0.1 chaos_pen%=0.1 cosmos_pen%=0.1
        incantation_pen%=0.1 lakshana_pen%=0.1 psyche_pen%=0.1 mental_pen%=0";
    let shared = compile(&format!("{MINIMAL} party add stats {stats};")).unwrap();
    let personal = compile(&format!("{MINIMAL} mint add stats {stats};")).unwrap();
    assert!(shared.actors[0].contributions.is_empty());
    assert_eq!(
        serde_json::to_value(&shared.actors[0].actor.static_stats).unwrap(),
        serde_json::to_value(&personal.actors[0].actor.static_stats).unwrap()
    );
    assert_eq!(
        shared.actors[0].projection.charge_efficiency,
        personal.actors[0].projection.charge_efficiency
    );
}

#[test]
fn party_stats_resolve_penetration_overrides_per_layer() {
    use crate::simulation::ExactFraction;
    use ntesim_core::formula::Ratio;
    for (party, personal, mental) in [
        ("resist_pen%=0.1", "resist_pen%=0.2 mental_pen%=0", 1),
        ("resist_pen%=0.1 mental_pen%=0", "resist_pen%=0.2", 2),
        (
            "resist_pen%=0.1 mental_pen%=0",
            "resist_pen%=0.2 mental_pen%=0",
            0,
        ),
        (
            "resist_pen%=0.1 mental_pen%=0.3",
            "resist_pen%=0.2 mental_pen%=0.4",
            7,
        ),
    ] {
        let config = compile(&format!(
            "{MINIMAL}
            party add stats {party} attack_dmg%=0.1 skill_dmg%=0.1 burst_dmg%=0.1 summon_dmg%=0.1;
            party add stats attack_dmg%=0.05;
            mint add stats {personal} attack_dmg%=0.2 skill_dmg%=0.2 burst_dmg%=0.2 summon_dmg%=0.2;
        "
        ))
        .unwrap();
        let modifiers = &config.actors[0].actor.static_stats.combat_modifiers;
        assert_eq!(
            modifiers.penetration("MENTAL").unwrap(),
            ExactFraction::new(mental, 10).unwrap()
        );
        assert_eq!(
            modifiers.penetration("NATURE").unwrap(),
            ExactFraction::new(3, 10).unwrap()
        );
        assert_eq!(
            modifiers.penetration("PHYSICAL").unwrap(),
            ExactFraction::new(3, 10).unwrap()
        );
        assert_eq!(
            modifiers.attack_damage_bonus,
            Ratio {
                numerator: 7,
                denominator: 20
            }
        );
        for value in [
            modifiers.skill_damage_bonus,
            modifiers.burst_damage_bonus,
            modifiers.summon_damage_bonus,
        ] {
            assert_eq!(
                value,
                Ratio {
                    numerator: 3,
                    denominator: 10
                }
            );
        }
    }
}

#[test]
fn configuration_compiles_builds_through_the_shared_native_projector() {
    let config = compile(&format!("{MINIMAL} mint attack;")).unwrap();
    assert_eq!(config.actors[0].actor.character_id, "character:1019");
    let actor = &config.actors[0].actor;
    assert_eq!(actor.initial_hp, actor.static_stats.hp);
    assert_eq!(actor.initial_energy, actor.energy_capacity);
    assert_eq!(actor.talent_levels, Some([8, 8, 8]));
    assert_eq!(config.rotation.len(), 1);
    assert_eq!(config.active_actor_index, 0);
}

#[test]
fn exact_starting_hp_and_repeated_stats_use_final_projected_max_hp() {
    let source = MINIMAL.replace(
        "talent=8",
        "talent=8 +params=[start_hp%=0.3-0.2,start_energy=0]",
    );
    let source = source.replace(
        "target hp=",
        "mint add stats hp=100 atk%=0.1; mint add stats hp=50 atk%=0.2; target hp=",
    );
    let config = compile(&source).unwrap();
    let actor = &config.actors[0];
    assert_eq!(actor.actor.initial_hp, actor.actor.initial_hp_max / 10);
    assert_eq!(actor.actor.initial_energy, 0);
    assert_eq!(
        actor.contributions["atk_percent"],
        ntesim_core::formula::Ratio {
            numerator: 3,
            denominator: 10
        }
    );
    assert_eq!(actor.contributions["hp"].numerator, 150);
}

#[test]
fn configuration_constants_are_evaluated_before_their_consuming_declarations() {
    let source = MINIMAL
        .replace("mint char", "const n=4; mint char")
        .replace("talent=8", "talent=n*2")
        .replace("target hp=100000", "target hp=n*25000");
    let config = compile(&source).unwrap();
    assert_eq!(config.actors[0].actor.talent_levels, Some([8, 8, 8]));
    assert_eq!(config.actors[0].actor.purchased_qte_level, Some(8));
    assert_eq!(config.targets[0].hp_current, 100_000);
    assert!(config.constants.0.contains_key("n"));
}

#[test]
fn public_presets_compile_equipment_and_keep_rotation_source_nodes() {
    for source in super::tests::PRESET_EXAMPLES {
        let config = compile(source).unwrap();
        assert!(!config.actors.is_empty());
        assert!(!config.rotation.is_empty());
        assert!(!config.actors[0].actor.weapon_id.is_empty());
    }
}

#[test]
fn illegal_build_inputs_fail_at_their_owning_declaration() {
    for declaration in [
        "mint add stats unknown=1;",
        "mint add stats atk=-1;",
        "mint add stats cr%=true;",
        "mint add weapon=missing refine=1;",
        "mint add weapon=fork_lingganzhongjiezhe refine=0;",
        "mint add weapon=fork_lingganzhongjiezhe;",
        "mint add cartridge=firefliesandtheforest count=5;",
        "mint add weapon=fork_lingganzhongjiezhe refine=1 other=1;",
        "mint add cartridge=missing count=4;",
    ] {
        let source = MINIMAL.replace("target hp=", &format!("{declaration} target hp="));
        assert!(compile(&source).is_err(), "{declaration}");
    }
    for parameters in [
        "start_hp=0",
        "start_hp%=0",
        "start_hp%=1.1",
        "start_hp%=0.00000001",
        "start_hp=999999999",
        "start_energy=99999",
        "start_hp=10,start_hp%=0.5",
    ] {
        assert!(
            compile(&MINIMAL.replace("talent=8", &format!("talent=8 +params=[{parameters}]")))
                .is_err(),
            "{parameters}"
        );
    }
    let script = parse_nte(MINIMAL).unwrap();
    assert!(compile_configuration(&script, &Default::default()).is_ok());
    let invalid =
        std::collections::BTreeMap::from([("DT_SkillDamageData".into(), serde_json::Value::Null)]);
    assert!(compile_configuration(&script, &invalid).is_err());
}
