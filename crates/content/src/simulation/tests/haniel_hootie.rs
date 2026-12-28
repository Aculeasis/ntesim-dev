use super::haniel_actions::request;
use super::*;
use crate::simulation::tests::support::make_action;
use serde_json::{Value, json};

use super::haniel_actions::skill;

fn normal(at: u64, actor: usize) -> GameActionCommand {
    make_action(
        at,
        actor,
        "GA_Haniel_Melee",
        "GE_Player_Haniel_Melee1_Damage",
        0,
        0,
    )
}

fn run(actions: Vec<GameActionCommand>, awakening: u32, targets: usize) -> Value {
    let mut req = request();
    req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(awakening);
    req.actions = actions;
    req.relative_duration_us = 25_000_000;
    req.targets = vec![req.targets[0].clone(); targets];
    for (index, target) in req.targets.iter_mut().enumerate() {
        target.target_index = index;
    }
    let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(report["execution_completed"], true, "{report}");
    report
}

fn packets<'a>(report: &'a Value, effect: &str) -> Vec<&'a Value> {
    report["hit_receipts"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|hit| crate::simulation::tests::support::hit_metadata(report, hit)["packet"]["damage_effect_id"] == effect)
        .collect()
}

#[test]
fn haniel_harmony_counts_direct_attacks_across_ability_rows_and_ignores_automatic_hits() {
    use crate::characters::haniel::hootie::{ENSEMBLE, EXTRA, SYMPHONY};

    // The first five rotations reach four stacks through a different native
    // ability than the input. All contacts still share one Harmony cooldown.
    for (ally, rotation, fourth, next) in [
        (
            "fadia",
            "haniel skill; haniel burst; fadia burst; fadia attack:5;",
            12_212_468,
            Some(12_333_021),
        ),
        (
            "hathor",
            "hathor skill[hold=5s]; haniel skill; delay(700ms); hathor burst; hathor skill:3;",
            12_495_294,
            None,
        ),
        (
            "baicang",
            "haniel skill; haniel attack; baicang attack; baicang attack[hold=0.2]; baicang skill;",
            5_668_464,
            None,
        ),
        (
            "linko",
            // The first wave triggers a field pulse. Only the next wave spends the token.
            r#"haniel skill; haniel burst; haniel attack:4; wait_until(14); linko burst[sync=""];"#,
            18_528_235,
            Some(18_657_431),
        ),
        (
            "blackbird",
            "blackbird burst; haniel swap; haniel skill; haniel attack:4; daffodil swap; blackbird swap;",
            10_222_026,
            None,
        ),
        (
            "jiuyuan",
            // N5 plants a Pact. Its ticks must not produce another Ensemble during the wait.
            "haniel skill; jiuyuan attack:5;",
            2_516_559,
            None,
        ),
    ] {
        let (active, third) = if ally == "blackbird" {
            (
                "blackbird",
                "daffodil char lvl=80/80 awakening=0 talent=8 start_cycle=100;",
            )
        } else {
            ("haniel", "")
        };
        let awakening = u8::from(ally == "hathor");
        let result = support::run_completed_source(&format!(
            "options duration=25 swap_delay=200ms crit=fixed;
             haniel char lvl=80/80 awakening=0 talent=8;
             {ally} char lvl=80/80 awakening={awakening} talent=8;
             {third}
             target hp=1000000000 def=1080 resist%=0.2 original_atk=1000;
             active {active}; {rotation} wait(30);"
        ));
        let report = &result.report;
        let times = |effect: &str| {
            report
                .hit_receipts
                .iter()
                .filter(|hit| report.hit_metadata(hit).unwrap().packet.damage_effect_id == effect)
                .map(|hit| hit.time_us)
                .collect::<Vec<_>>()
        };
        assert_eq!(times(ENSEMBLE), [fourth], "{ally}");
        assert_eq!(times(SYMPHONY), next.map(|_| fourth).as_slice(), "{ally}");
        assert_eq!(times(EXTRA), next.as_slice(), "{ally}");
    }
}

#[test]
fn haniel_harmony_counts_an_independent_hit_at_hootie_creation() {
    let run = support::run_completed_source(
        "options stop=victory crit=fixed swap_delay=0;
         haniel char lvl=80/80 awakening=0 talent=1;
         nitsa char lvl=80/80 awakening=0 talent=1;
         target hp=100000000 def=0 resist%=0;
         interrupt nitsa at=0.8;
         active haniel; haniel skill; nitsa swap; wait_until(0.597429);
         nitsa attack; if .haniel.res.harmony != 1 { let fail=1/0; }",
    );
    let simultaneous: Vec<_> = run
        .report
        .hit_receipts
        .iter()
        .filter(|hit| hit.time_us == 719_512)
        .map(|hit| hit.actor_index)
        .collect();
    assert_eq!(simultaneous, [0, 1]);
    assert_native_replay(&run);
}

#[test]
fn haniel_replayed_hootie_counts_katana_once_during_time_stop() {
    // The original summon expires before Burst. Its replay starts between the first
    // two Katana attacks. The Harmony cooldown cannot advance during Time Stop.
    let result = support::run_completed_source(
        "options duration=45 swap_delay=200ms crit=fixed;
         hotori char lvl=80/80 awakening=[1,2] talent=8;
         haniel char lvl=80/80 awakening=[1,2] talent=8;
         target hp=1000000000 def=1080 resist%=0.2;
         active hotori; hotori skill; wait_until(2); haniel swap; haniel skill;
         delay(700ms); hotori swap; wait_until(26); hotori burst; hotori attack:2;
         if .haniel.res.harmony == 1 { hotori attack; } wait(60);",
    );
    assert!(result.report.hit_receipts.iter().any(|hit| {
        result
            .report
            .hit_metadata(hit)
            .unwrap()
            .packet
            .damage_effect_id
            == "GE_Player_Jin_UltraSkillMelee3_Damage"
    }));
}

#[test]
fn haniel_harmony_icd_multitarget_live_stats_and_owned_ensemble() {
    let report = run(
        vec![
            skill(0),
            normal(1_309_354, 0),
            normal(2_196_864, 0),
            normal(2_919_131, 0),
            normal(3_336_737, 0),
        ],
        0,
        4,
    );
    let ensemble = packets(&report, crate::characters::haniel::hootie::ENSEMBLE);
    assert_eq!(ensemble.len(), 4);
    for (target, hit) in ensemble.iter().enumerate() {
        assert_eq!(hit["target_index"], target);
        assert_eq!(hit["command_index"], 0);
        assert_eq!(hit["time_us"], 3_669_374);
        // Native .20 * 1000 ATK * .5 DEF, no fabricated raw energy.
        assert_eq!(hit["non_crit_damage"], json!("100/1"));
        assert_eq!(
            support::hit_metadata(&report, hit)["action"]["ability_id"],
            "GA_Haniel_Skill"
        );
    }
}

#[test]
fn haniel_ace_symphony_single_use_token_a4_coefficient_and_no_recursion() {
    for awakening in [0, 4] {
        let mut actions = vec![
            skill(0),
            make_action(
                1_309_354,
                0,
                "GA_Haniel_UltraSkill",
                "GE_Player_Haniel_Ultraskill1_Damage",
                120,
                0,
            ),
        ];
        actions.extend((6..=9).map(|second| normal(second * 1_000_000, 0)));
        let report = run(actions, awakening, 3);
        let ensemble = packets(&report, crate::characters::haniel::hootie::ENSEMBLE);
        let symphony = packets(&report, crate::characters::haniel::hootie::SYMPHONY);
        let extra = packets(&report, crate::characters::haniel::hootie::EXTRA);
        assert_eq!(ensemble.len(), 3);
        assert_eq!(symphony.len(), 3);
        assert_eq!(extra.len(), 1);
        assert_eq!(extra[0]["target_index"], 0);
        assert_eq!(extra[0]["command_index"], 1);
        assert_eq!(
            extra[0]["non_crit_damage"],
            if awakening == 4 {
                "8100891/25000"
            } else {
                "30003/200"
            }
        );
        for hit in symphony {
            assert_eq!(hit["command_index"], 1);
        }
    }
}

#[test]
fn haniel_a4_extra_damage_bonus_stays_with_her_own_attack_after_a_switch() {
    let mut req = request();
    req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(4);
    let mut ally = req.actors[0].clone();
    ally.character_id = "character:1019".into();
    ally.slot = 1;
    req.actors.push(ally);
    req.actions = vec![
        skill(0),
        make_action(
            1_309_354,
            0,
            "GA_Haniel_UltraSkill",
            "GE_Player_Haniel_Ultraskill1_Damage",
            120,
            0,
        ),
        normal(6_000_000, 0),
        normal(7_000_000, 0),
        normal(8_000_000, 0),
        GameActionCommand::SwitchActor {
            timestamp_us: 9_000_000,
            target_actor_index: 1,
            cooldown_us: 0,
        },
        make_action(
            9_000_001,
            1,
            "GA_Mint019_Melee",
            "GE_Player_Mint_Melee1_Damage_New",
            0,
            0,
        ),
    ];
    let report = super::support::run_completed(&req);
    let extra = packets(&report, crate::characters::haniel::hootie::EXTRA);
    assert_eq!(extra.len(), 1);
    assert_eq!(extra[0]["non_crit_damage"], "8100891/50000");
}

#[test]
fn haniel_harmony_expires_and_a_new_hootie_builds_its_own_stacks() {
    let actions = vec![
        skill(0),
        normal(1_400_000, 0),
        normal(2_400_000, 0),
        normal(3_400_000, 0),
        skill(21_000_000),
        normal(22_400_000, 0),
        normal(23_400_000, 0),
        normal(24_400_000, 0),
    ];
    let report = run(actions, 0, 1);
    assert_eq!(
        packets(&report, crate::characters::haniel::hootie::ENSEMBLE).len(),
        0
    );
    assert_eq!(
        report["final_actor_states"][0]["resources"]["haniel.harmony"]["current"],
        3
    );
}

#[test]
fn haniel_owned_packets_use_captured_effective_skill_and_burst_coordinates() {
    for (level, awakening, expected, denominator) in
        [(1, 0, 100, 1), (8, 0, 343, 2), (8, 3, 185, 1)]
    {
        let mut req = request();
        req.actors[0].talent_levels = Some([1, level, 1]);
        req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(awakening);
        req.actions = vec![
            skill(0),
            normal(1_309_354, 0),
            normal(2_196_864, 0),
            normal(2_919_131, 0),
            normal(3_336_737, 0),
        ];
        req.relative_duration_us = 4_000_000;
        let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
        let hits = packets(&report, crate::characters::haniel::hootie::ENSEMBLE);
        assert_eq!(hits.len(), 1);
        // At level8, .343 * 1000 * .5 = 171.5; R3 uses .370.
        assert_eq!(
            hits[0]["non_crit_damage"],
            json!(format!("{}/{}", expected, denominator))
        );
    }
}

#[test]
fn haniel_ace_shareable_source_emits_all_three_owned_native_packets() {
    let source = crate::simulation::PreparedSourceScenario::new(
        include_str!("../../../../../examples/haniel-ace-ensemble.nte"),
        Default::default(),
        &ExecutionLimits::default(),
    )
    .unwrap()
    .run(42)
    .unwrap();
    assert!(
        source.report.success && source.report.execution_completed,
        "{:?}",
        source.diagnostic
    );
    super::assert_native_replay(&source);
    let report = serde_json::to_value(source.report).unwrap();
    for effect in [
        crate::characters::haniel::hootie::ENSEMBLE,
        crate::characters::haniel::hootie::SYMPHONY,
        crate::characters::haniel::hootie::EXTRA,
    ] {
        assert!(!packets(&report, effect).is_empty(), "{effect}");
    }
}
