use crate::simulation::PreparedSourceScenario;
use serde_json::json;

fn source(initial: &str, actions: &str) -> String {
    format!(
        "options stop=victory crit=random;
        jiuyuan char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_energy=0 {initial};
        target hp=100000000 def=0 resist%=0; active jiuyuan; {actions}"
    )
}
use super::source_causality::assert_native_replay as replay;
use crate::simulation::tests::support::run_completed_source as run;

#[test]
fn source_bullets_keeps_two_normal_marker_cycles_and_cap_without_rng_draws() {
    for (initial, first, second) in [(0, 2, 4), (4, 6, 6)] {
        let text = source(
            &format!("start_bullets={initial}"),
            &format!(
                "
            if .jiuyuan.res.bullets!={initial} || .jiuyuan.energy!=0 {{let assertion_failure=1/0;}}
            jiuyuan attack:5; if .jiuyuan.res.bullets!={first} {{let assertion_failure=1/0;}}
            jiuyuan attack:5; if .jiuyuan.res.bullets!={second} {{let assertion_failure=1/0;}}"
            ),
        );
        let result = run(&text);
        let observations = result
            .report
            .state_timeline
            .iter()
            .flat_map(|frame| &frame.inspection)
            .map(|entry| entry.counters["bullets"].numerator.as_str())
            .collect::<Vec<_>>();
        assert_eq!(
            observations.first().unwrap().parse::<i32>().unwrap(),
            initial
        );
        assert_eq!(observations.last().unwrap().parse::<i32>().unwrap(), second);
        let baseline = run(&source(
            &format!("start_bullets={initial}"),
            "jiuyuan attack:5; jiuyuan attack:5;",
        ));
        super::assert_same_combat(&result.report, &baseline.report);
        let value = serde_json::to_value(&result.report).unwrap();
        assert_eq!(
            value["hit_receipts"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|hit| crate::simulation::tests::support::hit_metadata(&value, hit)["packet"]["damage_effect_id"]
                    .as_str()
                    .is_some_and(|id| id.starts_with("GE_Player_Kuhara_Melee")))
                .count(),
            22
        );
        replay(&result);
    }
}

#[test]
fn jiuyuan_source_normal_uses_separate_hits_and_contact_dependent_recovery() {
    let connected = source("", "jiuyuan attack:5;");
    let immune = connected.replace("resist%=0;", "resist%=1;");
    for (script, recovery, last_three) in [
        (connected, 3_400_218, [2_316_559, 2_466_624, 2_999_979]),
        (immune, 3_266_886, [2_316_559, 2_433_291, 2_933_313]),
    ] {
        let result = run(&script);
        assert_eq!(
            result.occurrences.last().unwrap().completed_us,
            Some(recovery)
        );
        let hits: Vec<_> = result
            .report
            .hit_receipts
            .iter()
            .filter(|hit| {
                result
                    .report
                    .hit_metadata(hit)
                    .unwrap()
                    .packet
                    .damage_effect_id
                    .starts_with("GE_Player_Kuhara_Melee")
            })
            .map(|hit| hit.time_us)
            .collect();
        assert_eq!(
            &hits[..8],
            [
                150_018, 457_542, 633_328, 1_266_644, 1_333_266, 1_633_396, 1_807_727, 2_100_043,
            ]
        );
        assert_eq!(&hits[8..], last_three);
        replay(&result);
    }

    let result = run(&source("", "jiuyuan attack; jiuyuan skill;"));
    assert_eq!(result.occurrences[0].completed_us, Some(1_050_162));
    assert_eq!(result.occurrences[1].started_us, 1_050_162);
    replay(&result);
}

#[test]
fn jiuyuan_source_normal_interruption_cancels_only_pending_damage_and_bullet() {
    for (at, damage_count, cancelled_hits) in [("1.5", 5, 1), ("1.64", 6, 0)] {
        let script = source(
            "",
            &format!(
                "interrupt jiuyuan at={at}; jiuyuan attack:3;
                if .jiuyuan.res.bullets!=0 {{let assertion_failure=1/0;}}
                jiuyuan attack;"
            ),
        );
        let result = run(&script);
        let receipt = &result.report.interrupt_receipts[0];
        assert_eq!(receipt.interrupted_command_index, Some(2));
        assert_eq!(receipt.cancelled_hit_deliveries, cancelled_hits);
        let hits = &result.report.hit_receipts;
        assert_eq!(hits.len(), damage_count + 1);
        assert_eq!(
            result
                .report
                .hit_metadata(hits.last().unwrap())
                .unwrap()
                .packet
                .damage_effect_id,
            "GE_Player_Kuhara_Melee1_Damage"
        );
        replay(&result);
    }
}

#[test]
fn source_bullets_preload_and_two_skills_remain_separate_from_pact_ticks() {
    let result = run(&source(
        "start_bullets=1",
        "jiuyuan skill;
        if .jiuyuan.res.bullets!=5 {let assertion_failure=1/0;}
        wait_until(20); jiuyuan skill;
        if .jiuyuan.res.bullets!=6 {let assertion_failure=1/0;}
        wait_until(40); if .jiuyuan.res.bullets!=6 {let assertion_failure=1/0;}",
    ));
    replay(&result);
}

#[test]
fn jiuyuan_source_skill_projects_only_reached_contact_pauses() {
    let connected = source("", "jiuyuan skill; jiuyuan attack;");
    let immune = connected.replace("resist%=0;", "resist%=1;");
    for (script, recovery, contacts) in [
        (
            connected,
            1_654_087,
            [516_593, 649_971, 916_628, 916_628, 1_416_646],
        ),
        (
            immune,
            1_449_923,
            [516_593, 633_305, 883_296, 883_296, 1_366_648],
        ),
    ] {
        let result = run(&script);
        assert_eq!(result.occurrences[1].started_us, recovery);
        let actual: Vec<_> = result
            .report
            .hit_receipts
            .iter()
            .filter(|hit| {
                matches!(
                    result
                        .report
                        .hit_metadata(hit)
                        .unwrap()
                        .packet
                        .damage_effect_id
                        .as_str(),
                    "GE_Player_Kuhara_Skill2_Damage" | "GE_Player_Kuhara_Skill3_Damage"
                )
            })
            .map(|hit| hit.time_us)
            .collect();
        assert_eq!(actual, contacts);
        replay(&result);
    }
}

#[test]
fn jiuyuan_source_burst_swap_uses_its_own_endpoint_after_cinematic_release() {
    let rotation = source("", "jiuyuan burst; mint swap;")
        .replace("start_energy=0", "start_energy=100")
        .replace(
            "active jiuyuan;",
            "mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1; active jiuyuan;",
        );
    let result = run(&rotation);
    assert_eq!(result.occurrences[0].completed_us, Some(5_599_719));
    assert_eq!(result.occurrences[1].started_us, 5_599_719);
    assert!(result.report.hit_receipts.iter().any(|hit| {
        result
            .report
            .hit_metadata(hit)
            .unwrap()
            .packet
            .damage_effect_id
            == "GE_Player_Kuhara_UltraSkill4_Damage"
            && hit.time_us == 5_283_316
    }));
    replay(&result);

    let mut early = result.request.clone();
    early.actions[1].set_timestamp_us(5_599_718);
    let report = crate::simulation::run_game_scenario_report(&early, &Default::default()).unwrap();
    assert!(matches!(
        report.rejected_action.unwrap().reason,
        crate::simulation::GameAdmissionReason::Recovery {
            until_us: 5_599_719
        }
    ));

    let normal = run(&rotation.replace("mint swap;", "jiuyuan attack;"));
    assert_eq!(normal.occurrences[1].started_us, 5_600_104);
    replay(&normal);
}

#[test]
fn source_bullets_field_exit_preserves_stock_and_off_field_death_clears_it() {
    let text = source("start_bullets=1", "jiuyuan attack:3;
        if .jiuyuan.res.bullets!=2 {let assertion_failure=1/0;}
        mint attack;
        if .jiuyuan.onfield || .jiuyuan.res.bullets!=2 {let assertion_failure=1/0;}
        wait_until(10);
        if .jiuyuan.hp!=0 || .jiuyuan.res.bullets!=0 {let assertion_failure=1/0;}")
        .replace("active jiuyuan;", "mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1; incoming jiuyuan at=10 damage=1000000; active jiuyuan;");
    let result = run(&text);
    replay(&result);
}

#[test]
fn source_bullets_capacity_integrality_owner_and_explicit_zero_validate() {
    for value in ["-1", "0.5", "7"] {
        assert!(
            PreparedSourceScenario::new(
                &source(&format!("start_bullets={value}"), ""),
                Default::default(),
                &Default::default()
            )
            .is_err()
        );
    }
    let wrong = source("start_bullets=0", "").replace("jiuyuan", "mint");
    assert!(PreparedSourceScenario::new(&wrong, Default::default(), &Default::default()).is_err());
    for value in [0, 6] {
        let result = run(&source(
            &format!("start_bullets={value}"),
            &format!("if .jiuyuan.res.bullets!={value} {{let assertion_failure=1/0;}}"),
        ));
        assert_eq!(
            serde_json::to_value(&result.request).unwrap()["actors"][0]["initial_resources"]["bullets"],
            json!(format!("{}/{}", value, 1))
        );
        let mut request = result.request;
        request.actors[0].initial_resources.bullets = Some(crate::formula::Ratio {
            numerator: 7,
            denominator: 1,
        });
        assert!(
            crate::simulation::PreparedGameScenario::new(&request, &Default::default()).is_err()
        );
    }
    replay(&run(include_str!(
        "../../../../../presets/native/resource-control.nte"
    )));
}
