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

#[test]
fn leaving_combat_clears_hyperempathy_and_reentry_repeats_the_selected_grants() {
    let run = run_completed_source(
        "options stop=victory crit=fixed;
         nitsa char lvl=80/80 awakening=[1,2,4] talent=1;
         target hp=100000000 def=0 resist%=0;
         combat nitsa at=12s leaving=true;
         combat nitsa at=14s leaving=false;
         active nitsa; nitsa burst; nitsa skill:2; wait_until(11);
         if .nitsa.res.condensed_emotion != 1 || !.nitsa.hyperempathy.active { let fail=1/0; }
         wait_until(13);
         if .nitsa.hyperempathy.active || .nitsa.res.condensed_emotion != 0 || .nitsa.res.renewed_resolve != 0 { let fail=1/0; }
         wait_until(15);
         if .nitsa.res.scattered_thoughts != 100 || .nitsa.res.renewed_resolve != 3 || .nitsa.res.reforged_self != 3 { let fail=1/0; }
         nitsa skill;",
    );
    assert_eq!(
        hits(&run.report, "GE_Player_Nitsa_Sup_Skill_3_Damage").len(),
        2
    );
    assert_native_replay(&run);
}

#[test]
fn checkmate_interrupt_before_and_after_skill_five() {
    // At 2,015,107 progress the hit pause starts. Skill.5 needs another
    // 3,057 us at 4% speed after that hit and the earlier 29,400 us delay.
    let commit = 5_883_820 + 2_015_107 + 29_400 + 76_425;
    for (interrupt, spent) in [(6_000_000, 0), (commit - 1, 0), (commit + 1, 3)] {
        let run = run_completed_source(&format!(
            "options stop=victory crit=fixed;
             nitsa char lvl=80/80 awakening=[1,5] talent=1 start_hp=1;
             target hp=100000000 def=0 resist%=0;
             interrupt nitsa at={interrupt}us; active nitsa;
             nitsa skill:4, attack[hold=200ms]; wait(4);
             if .nitsa.res.renewed_resolve != {spent} || .nitsa.res.condensed_emotion != {remaining} {{ let fail=1/0; }}",
            remaining = 3 - spent
        ));
        let heals = &run.report.healing_receipts;
        assert_eq!(heals.len(), usize::from(spent > 0));
        if spent > 0 {
            assert_eq!(heals[0].time_us, commit);
        }
        assert_native_replay(&run);
    }
}

#[test]
fn combat_exit_after_skill_five_preserves_only_the_committed_conversion() {
    let run = run_completed_source(
        "options stop=victory crit=fixed;
         nitsa char lvl=80/80 awakening=[1,5] talent=1 start_hp=1;
         target hp=100000000 def=0 resist%=0;
         combat nitsa at=8100ms leaving=true;
         active nitsa; nitsa skill:4, attack[hold=200ms]; wait(1);
         if .nitsa.hyperempathy.active || .nitsa.res.renewed_resolve != 3 { let fail=1/0; }",
    );
    assert_eq!(run.report.healing_receipts.len(), 1);
    assert_native_replay(&run);
}

#[test]
fn checkmate_debuff_uses_the_same_ten_targets_including_the_aim() {
    let targets = "target hp=100000000 def=0 resist%=0.2;".repeat(11);
    let source = prepare_source(&format!(
        "options stop=victory crit=fixed;
         nitsa char lvl=80/80 awakening=1 talent=1;
         {targets} active nitsa;
         nitsa skill:4, attack[hold=200ms,target=t10], burst; wait(8);"
    ));
    let run = source.run(42).unwrap();
    super::support::assert_completed_source(&run);
    let report = &run.report;
    let details = source.inspect_damage(42).unwrap();
    let mental = "GE_Player_Nitsa_UltraSkill_PsychicallyDamage";
    assert_eq!(hits(report, mental).len(), 11);
    for (i, hit) in report.hit_receipts.iter().enumerate() {
        if report.hit_metadata(hit).unwrap().packet.damage_effect_id == mental {
            // t9 only gets Ultimate's own ignore. t10 is the designated target.
            let reduction = if hit.target_index == 9 { 12 } else { 24 };
            assert_eq!(
                details.hits[i]
                    .calculation
                    .as_ref()
                    .unwrap()
                    .resistance_reduction,
                fraction(reduction, 100)
            );
        }
    }
}

#[test]
fn burst_ending_committed_checkmate_uses_the_new_resolve() {
    // The cinematic ends at +2,177,079 us and Skill.6 runs at +2,298,527 us.
    let damage = [2_200, 2_300].map(|after| {
        let run = run_completed_source(&format!(
            "options stop=victory crit=fixed;
             nitsa char lvl=80/80 awakening=1 talent=1;
             target hp=100000000 def=0 resist%=0.2; active nitsa;
             nitsa skill:4, attack[hold=200ms], burst[after={after}ms]; wait(8);
             if .nitsa.res.renewed_resolve != 0 || .nitsa.res.condensed_emotion != 0 {{ let fail=1/0; }}"
        ));
        let mental = hits(&run.report, "GE_Player_Nitsa_UltraSkill_PsychicallyDamage");
        assert_eq!(mental.len(), 1);
        assert_native_replay(&run);
        mental[0].damage
    });
    assert_eq!(damage[0], damage[1]);
}

#[test]
fn interrupting_ultimate_before_ultra_skill_three_preserves_both_stores() {
    let run = run_completed_source(
        "options stop=victory crit=fixed;
         nitsa char lvl=80/80 awakening=[2,4,5] talent=1;
         target hp=100000000 def=0 resist%=0;
         interrupt nitsa at=1s; active nitsa;
         nitsa burst; wait(7);
         if .nitsa.res.reforged_self != 3 || .nitsa.res.renewed_resolve != 3 { let fail=1/0; }",
    );
    assert_eq!(
        run.report.interrupt_receipts[0].interrupted_command_index,
        Some(0)
    );
    assert!(hits(&run.report, "GE_Player_Nitsa_UltraSkill_Damage1").is_empty());
    assert_native_replay(&run);
}

#[test]
fn defeat_cancels_gambit_before_or_at_contact() {
    // At 383,000 + 179,204 us, prequeued incoming damage wins the tie.
    for defeat in [450_000, 562_204] {
        let run = run_completed_source(&format!(
            "options stop=victory crit=fixed stamina_capacity=100 initial_stamina=100
             stamina_use_efficiency%=1 stamina_recovery_rate=0;
             nitsa char lvl=80/80 awakening=0 talent=1;
             daffodil char lvl=80/80 awakening=0 talent=8;
             target hp=100000000 def=0 resist%=0;
             incoming nitsa at={defeat}us damage=1000000; active nitsa;
             nitsa dash[critical=true,back=true], attack; wait(2);",
        ));
        assert_eq!(run.request.actions[1].timestamp_us(), 383_000);
        assert!(run.report.hit_receipts.is_empty());
        assert_native_replay(&run);
    }
}

#[test]
fn held_normal_after_critical_dodge_waits_for_checkmate_instead_of_gambit() {
    for (back, gate) in [(true, 914_741), (false, 1_081_178)] {
        let source = format!(
            "options stop=victory crit=fixed stamina_capacity=100 initial_stamina=100
             stamina_use_efficiency%=1 stamina_recovery_rate=0;
             nitsa char lvl=80/80 awakening=1 talent=1;
             target hp=100000000 def=0 resist%=0; active nitsa;
             nitsa skill:2, dash[critical=true,back={back}], attack[hold=200ms"
        );
        let run = run_completed_source(&format!("{source}];"));
        let actions = &run.request.actions;
        assert_eq!(actions[3].timestamp_us() - actions[2].timestamp_us(), gate);
        assert_eq!(
            hits(&run.report, "GE_Player_Nitsa_SuperSkill_End_1_Damage").len(),
            1
        );
        let early = prepare_source(&format!("{source},after=400ms];"))
            .run(42)
            .unwrap();
        assert!(!early.report.execution_completed);
    }
}

#[test]
fn interrupted_dodge_releases_recovery_and_closes_the_gambit_window() {
    for critical in [false, true] {
        let run = run_completed_source(&format!(
            "options stop=victory crit=fixed stamina_capacity=100 initial_stamina=100
             stamina_use_efficiency%=1 stamina_recovery_rate=0;
             nitsa char lvl=80/80 awakening=0 talent=1;
             target hp=100000000 def=0 resist%=0;
             interrupt nitsa at=100ms; active nitsa;
             nitsa dash[critical={critical}], attack[after=200ms];"
        ));
        let report = &run.report;
        let receipt = &report.interrupt_receipts[0];
        assert_eq!(receipt.interrupted_command_index, Some(0));
        assert_eq!(receipt.recovery_after_us, 100_000);
        assert_eq!(hits(report, "GE_Player_Nitsa_Melee1_1_Damage").len(), 1);
        assert_eq!(
            report.combat_stamina.as_ref().unwrap().total_spent,
            fraction(15, 1)
        );
        assert_native_replay(&run);
    }
}

#[test]
fn dodge_completion_releases_ordinary_inputs_and_gates_plunge() {
    let source = "options stop=victory crit=fixed stamina_capacity=100 initial_stamina=100
        stamina_use_efficiency%=1 stamina_recovery_rate=0;
        nitsa char lvl=80/80 awakening=0 talent=1;
        target hp=100000000 def=0 resist%=0; active nitsa;";
    let late = run_completed_source(&format!("{source} nitsa dash, attack[after=470ms];"));
    assert_eq!(late.request.actions[1].timestamp_us(), 470_000);
    for (critical, back, end) in [
        (false, false, 459_124),
        (false, true, 813_202),
        (true, false, 1_091_533),
        (true, true, 914_741),
    ] {
        let dash = format!("{source} nitsa dash[critical={critical},back={back}]");
        let plunge = "airtime=500ms,height_bonus%=1";
        let run = run_completed_source(&format!("{dash}, plunge[{plunge}];"));
        assert_eq!(run.request.actions[1].timestamp_us(), end);
        let early = prepare_source(&format!("{dash}, plunge[after={}us,{plunge}];", end - 1))
            .run(42)
            .unwrap();
        assert!(!early.report.execution_completed);
    }
}
