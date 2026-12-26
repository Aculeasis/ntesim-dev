use super::support::{fraction, prepare_source, run_completed_source};
use super::*;

pub(super) fn hits<'a>(report: &'a GameScenarioReport, packet: &str) -> Vec<&'a GameHitReceipt> {
    report
        .hit_receipts
        .iter()
        .filter(|hit| report.hit_metadata(hit).unwrap().packet.damage_effect_id == packet)
        .collect()
}

#[test]
fn continuing_a0_rotation_spends_both_kinds_of_fragments() {
    let source = include_str!("../../../../../examples/nitsa-continuing.nte");
    let run = run_completed_source(source);
    let report = &run.report;
    for (packet, count) in [
        ("GE_Player_Nitsa_Skill1_1_Damage", 3),
        ("GE_Player_Nitsa_Sup_Skill_2_Damage", 2),
        ("GE_Player_Nitsa_Blur_1_Damage", 2),
        ("GE_Player_Nitsa_Sup_Skill1_2_Damage", 1),
        ("GE_Player_Nitsa_Sup_Skill2_1_Damage", 5),
        ("GE_Player_Nitsa_Sup_Skill3_2_Damage", 1),
        ("GE_Player_Nitsa_SuperSkill_End_4_Damage_Ex", 1),
        ("GE_Player_Nitsa_UltraSkill_Damage", 6),
        ("GE_Player_Nitsa_UltraSkill_PsycheDamage", 1),
        ("GE_Player_Nitsa_UltraSkill_PsychicallyDamage", 1),
    ] {
        assert_eq!(hits(report, packet).len(), count, "{packet}");
    }
    let delayed = hits(report, "GE_Player_Nitsa_Sup_Skill1_2_Damage")[0];
    assert_eq!(delayed.time_us, 11_261_095);
    assert_eq!(
        report.hit_receipts[0].crit_rate,
        Ratio {
            numerator: 39,
            denominator: 100
        }
    );
    assert_native_replay(&run);
}

#[test]
fn checkmate_uses_skill_level_and_only_renews_resolve() {
    let source = prepare_source("options stop=victory crit=fixed;
        nitsa char lvl=80/80 awakening=[1,3] talent=4,1,2,3;
        target hp=100000000 def=0 resist%=0.2;
        active nitsa; nitsa skill:4, attack[hold=200ms]; wait(3);
        if .nitsa.res.renewed_resolve != 3 || .nitsa.res.condensed_emotion != 0 || .nitsa.res.reforged_self != 0 { let fail=1/0; }
        nitsa burst; wait(8);");
    let run = source.run(42).unwrap();
    super::support::assert_completed_source(&run);
    let report = &run.report;
    let details = source.inspect_damage(42).unwrap();
    for (effect, bp, reduction) in [
        (
            "GE_Player_Nitsa_SuperSkill_End_4_Damage_Ex",
            3 * (21445 + 10723),
            12,
        ),
        ("GE_Player_Nitsa_Level3_Qiantai_1_Damage", 3 * 11580, 12),
        (
            "GE_Player_Nitsa_UltraSkill_PsychicallyDamage",
            3 * 21653,
            24,
        ),
    ] {
        let i = report
            .hit_receipts
            .iter()
            .position(|h| report.hit_metadata(h).unwrap().packet.damage_effect_id == effect)
            .unwrap_or_else(|| panic!("missing {effect}"));
        let calculation = details.hits[i].calculation.as_ref().unwrap();
        assert_eq!(calculation.ratio, fraction(bp, 10000), "{effect}");
        assert_eq!(
            calculation.resistance_reduction,
            fraction(reduction, 100),
            "{effect}"
        );
    }
    assert!(hits(report, "GE_Player_Nitsa_UltraSkill_PsycheDamage").is_empty());
}

#[test]
fn normal_chain_credits_each_contact_once_and_preserves_sow_fear_cooldown() {
    for count in [1, 2] {
        let targets = "target hp=100000000 def=0 resist%=0;".repeat(count);
        let run = run_completed_source(&format!(
            "options stop=victory crit=fixed;
            nitsa char lvl=80/80 awakening=0 talent=1 start_energy=0;
            {targets} active nitsa;
            nitsa skill, attack:5;
            wait(1);
            if .nitsa.res.scattered_thoughts != 70 || .nitsa.skill.ready != 1 {{ let fail=1/0; }}
            nitsa skill; wait(2);
            if .nitsa.res.scattered_thoughts != 100 || .nitsa.skill.cd != 0 {{ let fail=1/0; }}
            nitsa skill:4; wait(2);
            if .nitsa.skill.ready != 0 || !.nitsa.hyperempathy.active || .nitsa.res.condensed_emotion != 3 {{ let fail=1/0; }}"
        ));
        let report = &run.report;
        assert_eq!(
            hits(report, "GE_Player_Nitsa_Melee4_3_Damage").len(),
            4 * count
        );
        assert_eq!(
            hits(report, "GE_Player_Nitsa_Skill1_1_Damage")[0].time_us,
            245_029
        );
        assert_eq!(
            hits(report, "GE_Player_Nitsa_Skill1_2_Damage")[0].time_us,
            484_360
        );
        let first = hits(report, "GE_Player_Nitsa_Melee1_1_Damage")[0].time_us;
        assert_eq!(
            hits(report, "GE_Player_Nitsa_Melee1_2_Damage")[0].time_us - first,
            295_964
        );
        assert_eq!(
            hits(report, "GE_Player_Nitsa_Melee2_1_Damage")[0].time_us - first,
            618_453
        );
        assert_native_replay(&run);
    }
}

#[test]
fn plunge_and_gambit_have_distinct_gains_and_followups() {
    let run = run_completed_source(
        "options stop=victory crit=fixed stamina_capacity=100 initial_stamina=100
        stamina_use_efficiency%=1 stamina_recovery_rate=0;
        nitsa char lvl=80/80 awakening=0 talent=1;
        target hp=100000000 def=0 resist%=0;
        active nitsa; nitsa plunge[airtime=500ms,height_bonus%=1]; wait(2);
        if .nitsa.res.scattered_thoughts != 2 { let fail=1/0; }
        nitsa dash[back=true,critical=true], attack:2; wait(2);
        if .nitsa.res.scattered_thoughts != 16 { let fail=1/0; }",
    );
    let report = &run.report;
    assert_eq!(report.hit_receipts[0].time_us, 533_334);
    assert_eq!(
        report.hit_receipts[0].scaling_rate,
        Ratio {
            numerator: 29,
            denominator: 50
        }
    );
    assert_eq!(
        hits(report, "GE_Player_Nitsa_PerfectEvadeAttack_Damage").len(),
        1
    );
    assert_eq!(hits(report, "GE_Player_Nitsa_Melee2_1_Damage").len(), 1);
}

#[test]
fn nonconsecutive_resonance_grants_both_pools_and_expires_on_world_time() {
    for (wait, expected) in [(59, 3), (60, 0)] {
        let run = run_completed_source(&format!(
            "options stop=victory crit=fixed;
            nitsa char lvl=80/80 awakening=[2,4,5] talent=1;
            target hp=100000000 def=0 resist%=0;
            active nitsa; wait({wait});
            if .nitsa.res.reforged_self != {expected} || .nitsa.res.renewed_resolve != {expected} || .nitsa.res.scattered_thoughts != 0 {{ let fail=1/0; }}
            nitsa burst; wait(8);
            if .nitsa.res.reforged_self != 0 || .nitsa.res.renewed_resolve != 0 {{ let fail=1/0; }}"));
        let report = &run.report;
        for packet in [
            "GE_Player_Nitsa_UltraSkill_PsycheDamage",
            "GE_Player_Nitsa_UltraSkill_PsychicallyDamage",
        ] {
            assert_eq!(hits(report, packet).len(), usize::from(expected > 0));
        }
        let final_hit = hits(report, "GE_Player_Nitsa_UltraSkill_Damage1")[0];
        assert_eq!(
            final_hit.crit_rate,
            Ratio {
                numerator: 17,
                denominator: 100
            }
        );
        assert_eq!(final_hit.control_applications[0].duration_us, 3_000_000);
    }
}

#[test]
fn expired_normal_and_critical_dodge_windows_restart_at_lockdown_one() {
    let source = "options stop=victory crit=fixed stamina_capacity=100 initial_stamina=100
        stamina_use_efficiency%=1 stamina_recovery_rate=0;
        nitsa char lvl=80/80 awakening=0 talent=1;
        target hp=100000000 def=0 resist%=0;
        active nitsa;";
    let late = format!("{source} nitsa attack; wait(200ms);");
    let run = run_completed_source(&format!(
        "{late} nitsa attack;
        nitsa dash[back=true,critical=true]; wait(2); nitsa attack;"
    ));
    assert_eq!(
        hits(&run.report, "GE_Player_Nitsa_Melee1_1_Damage").len(),
        3
    );
    for (back, gate) in [(true, 914_741), (false, 1_081_178)] {
        let run = run_completed_source(&format!(
            "{source} nitsa dash[back={back},critical=true], burst;"
        ));
        assert_eq!(run.request.actions[1].timestamp_us(), gate);
    }
    let expired = prepare_source(&format!("{late} nitsa jump;"))
        .run(42)
        .unwrap();
    assert!(!expired.report.execution_completed);
}

#[test]
fn interrupted_dread_preserves_only_an_already_spawned_attack() {
    // Entry lasts 2.048744s. Two 40ms pauses at 2% add 78.4ms before
    // Skill1_2 spawns at montage progress 505549us and travels another 420ms.
    for (interrupt, count) in [(2_632_692, 0), (2_632_694, 1)] {
        let run = run_completed_source(&format!(
            "options stop=victory crit=fixed;
            nitsa char lvl=80/80 awakening=1 talent=1;
            target hp=100000000 def=0 resist%=0;
            interrupt nitsa at={interrupt}us; active nitsa; nitsa skill:2; wait(2);"
        ));
        let delayed = hits(&run.report, "GE_Player_Nitsa_Sup_Skill1_2_Damage");
        assert_eq!(delayed.len(), count);
        if count == 1 {
            assert_eq!(delayed[0].time_us, 3_052_693);
        }
    }
}

#[test]
fn checkmate_caps_resolve_and_heals_for_all_consumed_emotion() {
    let run = run_completed_source(
        "options stop=victory crit=fixed;
        nitsa char lvl=80/80 awakening=[1,4,5] talent=1 start_hp=1;
        target hp=100000000 def=0 resist%=0;
        active nitsa; nitsa skill:4, attack[hold=150ms]; wait(1);
        if .nitsa.res.renewed_resolve != 5 || .nitsa.res.reforged_self != 3 { let fail=1/0; }",
    );
    let heals = &run.report.healing_receipts;
    assert_eq!(heals.len(), 1);
    assert_eq!(heals[0].base, fraction(652 * 3 * 3, 1));
}
