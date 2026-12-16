use crate::simulation::{PreparedSourceScenario, SourceScenarioReport};

fn run(source: &str) -> SourceScenarioReport {
    let result = PreparedSourceScenario::new(source, Default::default(), &Default::default())
        .unwrap()
        .run(42)
        .unwrap();
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}; {:?}",
        result.diagnostic,
        result.report.halt_diagnostic
    );
    result
}

#[test]
fn adjacent_plunge_waits_for_recovery_instead_of_the_next_grounded_section() {
    for (owner, normal_gate, recovery) in [
        ("adler", 298_851, 1_080_578),
        ("aurelia", 524_831, 1_006_006),
    ] {
        let opening = format!(
            "options stop=victory crit=fixed;
            {owner} char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
            target hp=100000000 def=0 resist%=0; active {owner}; {owner} attack;"
        );
        let normal = run(&format!("{opening} {owner} attack;"));
        assert_eq!(normal.occurrences[1].started_us, normal_gate, "{owner}");
        let plunge = run(&format!(
            "{opening} {owner} plunge[airtime=0.25s,height_bonus%=0.5];"
        ));
        assert_eq!(plunge.occurrences[1].started_us, recovery, "{owner}");
        super::assert_native_replay(&plunge);
        let mut early = plunge.request;
        early.actions[1].set_timestamp_us(normal_gate);
        early.input_time_contexts.clear();
        let replay =
            crate::simulation::run_game_scenario_report(&early, &Default::default()).unwrap();
        let rejected = serde_json::to_value(replay.rejected_action).unwrap();
        assert_eq!(rejected["reason"]["kind"], "recovery", "{owner}");
        assert_eq!(rejected["reason"]["until_us"], recovery, "{owner}");
    }
}

#[test]
fn source_remaining_plunges_preserve_owner_airtime_contacts_and_aoe_across_cycles() {
    for (owner, delay) in [
        ("adler", 650_169),
        ("blackbird", 653_784),
        ("chiz", 799_456),
        ("daffodil", 653_784),
        ("edgar", 649_876),
        ("fadia", 632_851),
        ("haniel", 665_670),
        ("hathor", 716_417),
    ] {
        let source = format!(
            "options stop=victory crit=random stamina_capacity=100 initial_stamina=100
            stamina_use_efficiency%=1 stamina_recovery_rate=0;
            mint char lvl=80/80 awakening=0 talent=8,8,8 qte=8;
            {owner} char lvl=80/80 awakening=0 talent=8,8,8 qte=8 start_energy=0;
            target hp=100000000 def=0 resist%=0;
            target hp=100000000 def=0 resist%=0; active mint;
            repeat 2 {{{owner} plunge[target=t1,airtime=600ms,height_bonus%=1/2]; wait(2);}}"
        );
        let result = run(&source);
        assert_eq!(result.request.plunge_inputs.len(), 2, "{owner}");
        assert_eq!(result.request.aim_targets.len(), 2, "{owner}");
        for (&command, profile) in &result.request.plunge_inputs {
            assert_eq!(result.request.aim_targets[&command], 1);
            assert_eq!(profile.landing_delay_us, 600_000);
            let hits: Vec<_> = result
                .report
                .hit_receipts
                .iter()
                .filter(|hit| hit.command_index == Some(command))
                .collect();
            assert_eq!(hits.len(), 2, "{owner}");
            assert_eq!(
                {
                    let mut targets = hits.iter().map(|hit| hit.target_index).collect::<Vec<_>>();
                    targets.sort_unstable();
                    targets
                },
                vec![0, 1],
                "{owner}"
            );
            for hit in hits {
                assert_eq!(
                    hit.time_us,
                    result.request.actions[command].timestamp_us() + delay,
                    "{owner}"
                );
            }
        }
        super::assert_native_replay(&result);
        let scheduled = crate::dsl::compiler::compile_scenario(&source, Default::default())
            .unwrap()
            .request;
        assert_eq!(
            scheduled.plunge_inputs, result.request.plunge_inputs,
            "{owner}"
        );
        assert_eq!(scheduled.aim_targets, result.request.aim_targets, "{owner}");
    }
}
