use super::*;

#[test]
fn derived_bloodfeast_and_free_inferno_preserve_canonical_identity_and_real_paid_cost() {
    let rotation = "zankou skill; wait(4); zankou skill; zankou burst; zankou burst;";
    let req = request(1, 1, 35, rotation);
    let report = run(&req);
    assert_eq!(
        report["execution_completed"], true,
        "{} {}",
        report["halt_diagnostic"], report["rejected_action"]
    );
    assert_eq!(
        packets(&report, "GE_Player_Zankou_MagicUltraSkill1_Damage").len(),
        3
    );
    assert_eq!(
        packets(&report, "GE_Player_Zankou_MagicUltraSkill2_Damage").len(),
        1
    );
    assert_eq!(
        packets(&report, "GE_Player_Zankou_ForceUltraSkill1_Damage").len(),
        1
    );
    assert_eq!(
        packets(&report, "GE_Player_Zankou_ForceUltraSkill2_Damage").len(),
        1
    );
    assert_eq!(report["final_actor_states"][0]["spent_energy"], 120);
    let bursts: Vec<_> = req
        .actions
        .iter()
        .filter_map(|a| match a {
            GameActionCommand::InvokeAbility {
                ability_id,
                energy_cost,
                cooldown_us,
                ..
            } if ability_id == "GA_Zankou_UltraSkill" => Some((*energy_cost, *cooldown_us)),
            _ => None,
        })
        .collect();
    assert_eq!(bursts, [(120, 20_000_000), (0, 0)]);
    let source = format!(
        "options stop=victory crit=fixed; zankou char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_energy=120; target hp=100000000 def=0 resist%=0; active zankou; {rotation} zankou burst;"
    );
    let result = crate::simulation::PreparedSourceScenario::new(
        &source,
        Default::default(),
        &Default::default(),
    )
    .unwrap()
    .run(42)
    .unwrap();
    assert!(!result.report.execution_completed);
    assert_eq!(
        result
            .report
            .hit_receipts
            .iter()
            .filter(|h| result
                .report
                .hit_metadata(h)
                .unwrap()
                .packet
                .damage_effect_id
                == "GE_Player_Zankou_ForceUltraSkill1_Damage")
            .count(),
        1
    );
}

#[test]
fn resonance_three_adds_a_talent_level_and_multiplies_ultimate_coefficient() {
    let run = |nodes: &str| {
        let source = format!(
            "options stop=victory crit=fixed;
            zankou char lvl=80/80 awakening={nodes} talent=1,1,1 qte=1 start_energy=120;
            target hp=100000000 def=0 resist%=0;
            active zankou; zankou burst;"
        );
        let result = PreparedSourceScenario::new(&source, Default::default(), &Default::default())
            .unwrap()
            .run(42)
            .unwrap();
        assert!(
            result.report.execution_completed,
            "{:?}",
            result.report.halt_diagnostic
        );
        super::assert_native_replay(&result);
        result.report.hit_receipts
    };
    let baseline = run("[1,3]");
    let resonance = run("[1,3,5]");
    assert_eq!(baseline.len(), 2);
    assert_eq!(resonance.len(), 2);
    // Level 2 native ratios are 1.351 and 3.185. Resonance multiplies each by 1.20.
    for ((base, boost), (before, after)) in baseline
        .iter()
        .zip(&resonance)
        .zip([(6_255, 8_106), (2_949, 3_822)])
    {
        assert_eq!(
            boost.non_crit_damage,
            base.non_crit_damage
                .mul(ExactFraction::new(after, before).unwrap())
                .unwrap()
        );
    }
}

#[test]
fn free_inferno_half_open_expiry_interrupt_and_field_exit_keep_the_paid_deadline() {
    let prefix = "zankou skill; wait(4); zankou skill; zankou burst;";
    let base = request(1, 1, 40, prefix);
    let pair = request(1, 1, 40, &format!("{prefix} zankou burst;"));
    let free = pair.actions.last().unwrap().clone();
    for (at, accepted) in [(18_277_087, true), (18_277_088, false)] {
        let mut req = base.clone();
        req.input_time_contexts.clear();
        let mut command = free.clone();
        if let GameActionCommand::InvokeAbility { timestamp_us, .. } = &mut command {
            *timestamp_us = at;
        }
        req.actions.push(command);
        let report = run(&req);
        assert_eq!(
            report["execution_completed"], accepted,
            "{}",
            report["halt_diagnostic"]
        );
        if !accepted {
            assert_eq!(report["rejected_action"]["reason"]["until_us"], 33_277_088);
        }
        assert_eq!(report["final_actor_states"][0]["spent_energy"], 120);
    }
    let mut interrupted = pair.clone();
    interrupted.input_time_contexts.clear();
    interrupted
        .interrupt_events
        .push(crate::simulation::GameActorInterruptEvent {
            timestamp_us: 12_969_833,
            actor_index: 0,
            armor_damage: None,
        });
    let report = run(&interrupted);
    assert_eq!(report["execution_completed"], false);
    assert!(packets(&report, "GE_Player_Zankou_ForceUltraSkill1_Damage").is_empty());
    assert_eq!(report["rejected_action"]["reason"]["until_us"], 32_969_833);
    let mut swapped = base;
    swapped.input_time_contexts.clear();
    swapped.actions.extend([
        GameActionCommand::SwitchActor {
            timestamp_us: 13_277_088,
            target_actor_index: 1,
            cooldown_us: 0,
        },
        GameActionCommand::SwitchActor {
            timestamp_us: 15_000_000,
            target_actor_index: 0,
            cooldown_us: 0,
        },
    ]);
    let mut command = free;
    if let GameActionCommand::InvokeAbility { timestamp_us, .. } = &mut command {
        *timestamp_us = 17_000_000;
    }
    swapped.actions.push(command);
    let report = run(&swapped);
    assert_eq!(report["execution_completed"], false);
    assert!(packets(&report, "GE_Player_Zankou_ForceUltraSkill1_Damage").is_empty());
    assert_eq!(report["rejected_action"]["reason"]["until_us"], 33_277_088);
}

#[test]
fn a4_uses_paid_readiness_and_bloodfeast_discards_the_current_illusion() {
    let source = "options stop=victory crit=fixed;
        zankou char lvl=80/80 awakening=[4] talent=1,1,1 qte=1 start_energy=120;
        target hp=100000000 def=0 resist%=0; active zankou; zankou skill;
        if !.zankou.illusion.active {let assertion_failure=1/0;} zankou burst;
        if .zankou.illusion.active || !.zankou.reality.active {let assertion_failure=1/0;} zankou burst;";
    let result = crate::simulation::PreparedSourceScenario::new(
        source,
        Default::default(),
        &Default::default(),
    )
    .unwrap()
    .run(42)
    .unwrap();
    assert!(
        result.report.execution_completed,
        "{:?}",
        result.report.halt_diagnostic
    );
    super::assert_native_replay(&result);
    assert_eq!(result.report.final_actor_states[0].spent_energy, 120);
    assert_eq!(
        result
            .report
            .hit_receipts
            .iter()
            .filter(|h| result
                .report
                .hit_metadata(h)
                .unwrap()
                .packet
                .damage_effect_id
                == "GE_Player_Zankou_MagicUltraSkill2_Damage")
            .count(),
        1
    );
    assert_eq!(
        result
            .report
            .hit_receipts
            .iter()
            .filter(|h| result
                .report
                .hit_metadata(h)
                .unwrap()
                .packet
                .damage_effect_id
                == "GE_Player_Zankou_ForceUltraSkill2_Damage")
            .count(),
        1
    );
}
