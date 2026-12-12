use super::*;
use crate::simulation::tests::support::{exact, fraction, run_completed};

struct NativeCast<'a> {
    character: &'a str,
    awakening_table: &'a str,
    weapon: &'a str,
    ability: &'a str,
    effect: &'a str,
    timestamp_us: u64,
    proc_kind: &'a str,
}

struct DamagePair {
    bare: GameActorStaticStats,
    report: Value,
    baseline: Value,
}

impl NativeCast<'_> {
    fn run(self) -> DamagePair {
        let (mut tables, coverage, mut request) = fireflies_fixture();
        tables.insert(
            self.awakening_table.into(),
            ntesim_data::resonance_levels::overlay(self.character).unwrap(),
        );
        let character = format!("character:{}", self.character);
        let actor = &mut request.scenario.actors[0];
        actor.character_id = character.clone();
        actor.awakening = ntesim_data::AwakeningSelection::prefix(0);
        actor.weapon_id = self.weapon.into();
        actor.gear_procs.clear();
        request.scenario.stochastic_crit = None;
        request.scenario.actions = vec![GameActionCommand::InvokeAbility {
            timestamp_us: self.timestamp_us,
            actor_index: 0,
            ability_id: self.ability.into(),
            damage_effect_id: self.effect.into(),
            array_index: 7,
            atk_rate: Ratio::one(),
            scaling_stat: crate::simulation::NativeScalingStat::Atk,
            energy_cost: 0,
            recovery_us: 0,
            cooldown_us: 0,
            hit_delay_us: 0,
        }];
        let loadout = &mut request.builds[0];
        assert_eq!(loadout.build.weapon_tier, 5);
        assert_eq!(actor.weapon_tier, 5);
        loadout.build.character_id = character.clone();
        loadout.build.weapon_id = self.weapon.into();
        loadout.purchased_skill_levels = Some(BTreeMap::from([(self.ability.into(), 8)]));
        request.action_projection = Some(ActionProjection {
            policy: ActionProjectionPolicy::NativeSkillLevelV1,
        });
        request.gear_projection = Some(GearProjection {
            policy: GearProjectionPolicy::NativeWeaponCurveV1,
        });
        let build = equipment::compile(&tables, &loadout.build).unwrap();
        let element = ntesim_data::character::definition(&character)
            .unwrap()
            .element
            .native_key();
        let stats = project(&build, element_attribute(element).unwrap()).unwrap();
        actor.initial_hp = stats.hp;
        actor.initial_hp_max = stats.hp;
        let compiled = compile(&tables, &coverage, &request, &ExecutionLimits::default()).unwrap();
        assert_eq!(
            compiled.receipt["gear_receipts"][0]["compiled_proc"]["kind"],
            self.proc_kind
        );
        let report = run_completed(&compiled.scenario);
        // Isolate only the proc. Both arms keep the legal native build and packet projection.
        let mut bare = compiled.scenario;
        bare.actors[0].gear_procs.clear();
        let baseline = run_completed(&bare);
        assert_eq!(report["hits_settled"], baseline["hits_settled"]);
        DamagePair {
            bare: bare.actors.remove(0).static_stats,
            report,
            baseline,
        }
    }
}

impl DamagePair {
    fn assert_first_hit(&self, zone: ExactFraction, grant: ExactFraction) {
        let first = |report: &Value| exact(&report["hit_receipts"][0]["non_crit_damage"]);
        let multiplier = zone.add(grant).unwrap().div(zone).unwrap();
        let base = first(&self.baseline);
        assert!(!base.is_zero());
        assert_eq!(first(&self.report), base.mul(multiplier).unwrap());
    }

    fn assert_atk_bonus(&self, bonus: ExactFraction) {
        let atk = ExactFraction::from_ratio(self.bare.atk).unwrap();
        self.assert_first_hit(
            atk,
            fraction(self.bare.base_atk.into(), 1).mul(bonus).unwrap(),
        );
    }

    fn damage_zone(&self, element_bonus: Ratio) -> ExactFraction {
        fraction(1, 1)
            .add(ExactFraction::from_ratio(self.bare.damage_bonus).unwrap())
            .unwrap()
            .add(ExactFraction::from_ratio(element_bonus).unwrap())
            .unwrap()
    }
}

#[test]
fn appliance_native_build_projects_a_legal_mint_skill() {
    let pair = NativeCast {
        character: "1019",
        awakening_table: "1019AwakenEffect1",
        weapon: "weapon:fork_appliance",
        ability: "GA_Mint019_Skill",
        effect: "GE_Player_Mint_Skill1_Damage_New",
        timestamp_us: 0,
        proc_kind: "appliance_damage",
    }
    .run();
    assert_eq!(pair.report["hit_receipts"].as_array().unwrap().len(), 2);
    let zone = pair.damage_zone(pair.bare.elemental_bonuses["NATURE"]);
    pair.assert_first_hit(zone, fraction(4, 25));
}

#[test]
fn boxing_candy_native_build_projects_a_legal_nanally_skill() {
    let pair = NativeCast {
        character: "1010",
        awakening_table: "1010AwakenEffect",
        weapon: "weapon:fork_BoxingCandy",
        ability: "GA_Nanally_Skill",
        effect: "GE_Player_Nanally_Skill1_Damage",
        timestamp_us: 0,
        proc_kind: "boxing_candy_damage",
    }
    .run();
    assert_eq!(pair.report["hit_receipts"].as_array().unwrap().len(), 5);
    let zone = pair.damage_zone(pair.bare.elemental_bonuses["NATURE"]);
    pair.assert_first_hit(zone, fraction(38, 100));
}

#[test]
fn gold_wool_native_build_projects_a_legal_chaos_skill() {
    let pair = NativeCast {
        character: "1071",
        awakening_table: "1071AwakenEffect",
        weapon: "weapon:fork_GoldWool",
        ability: "GA_Chaos071_Skill",
        effect: "GE_Player_Chaos_Skill1_Damage",
        timestamp_us: 0,
        proc_kind: "gold_wool",
    }
    .run();
    assert_eq!(pair.report["hit_receipts"].as_array().unwrap().len(), 2);
    // Chaos adds 30% Warrant before the skill. Gold Wool adds another 40%.
    let zone = pair.damage_zone(
        *pair
            .bare
            .elemental_bonuses
            .get("LAKSHANA")
            .unwrap_or(&Ratio::zero()),
    );
    pair.assert_first_hit(zone.add(fraction(3, 10)).unwrap(), fraction(2, 5));
}

#[test]
fn motor_candy_native_build_projects_a_legal_mint_skill() {
    let pair = NativeCast {
        character: "1019",
        awakening_table: "1019AwakenEffect1",
        weapon: "weapon:fork_MotorCandy",
        ability: "GA_Mint019_Skill",
        effect: "GE_Player_Mint_Skill1_Damage_New",
        timestamp_us: 2_000_000,
        proc_kind: "motor_candy_atk",
    }
    .run();
    assert_eq!(pair.report["hit_receipts"].as_array().unwrap().len(), 2);
    pair.assert_atk_bonus(fraction(18, 100));
}

#[test]
fn noros_native_build_projects_a_legal_jiuyuan_skill() {
    let pair = NativeCast {
        character: "1055",
        awakening_table: "1055AwakenEffect",
        weapon: "weapon:fork_nonos",
        ability: "GA_Kuhara_Skill",
        effect: "GE_Player_Kuhara_Skill1_Damage",
        timestamp_us: 0,
        proc_kind: "noros_atk",
    }
    .run();
    let skill_packets = pair.report["hit_receipts"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|hit| {
            matches!(
                crate::simulation::tests::support::hit_metadata(&pair.report, hit)["packet"]["damage_effect_id"].as_str(),
                Some(
                    "GE_Player_Kuhara_Skill1_Damage"
                        | "GE_Player_Kuhara_Skill2_Damage"
                        | "GE_Player_Kuhara_Skill3_Damage"
                )
            )
        })
        .count();
    assert_eq!(skill_packets, 6);
    pair.assert_atk_bonus(fraction(4, 25));
}

#[test]
fn prokaryon_native_build_projects_a_legal_nanally_attack() {
    let pair = NativeCast {
        character: "1010",
        awakening_table: "1010AwakenEffect",
        weapon: "weapon:fork_Prokaryon",
        ability: "GA_Nanally_Melee",
        effect: "GE_Player_Nanally_Melee1_Damage",
        timestamp_us: 0,
        proc_kind: "prokaryon_damage",
    }
    .run();
    assert_eq!(pair.report["hit_receipts"].as_array().unwrap().len(), 1);
    let zone = pair.damage_zone(pair.bare.elemental_bonuses["NATURE"]);
    pair.assert_first_hit(zone, fraction(4, 25));
}
