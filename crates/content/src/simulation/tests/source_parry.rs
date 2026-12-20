use crate::simulation::{
    GameActionCommand, GameActorParryEvent, PreparedSourceScenario, SourceScenarioReport,
};

fn run(source: &str) -> SourceScenarioReport {
    let program =
        PreparedSourceScenario::new(source, Default::default(), &Default::default()).unwrap();
    let program = PreparedSourceScenario::from_export(
        &serde_json::from_slice(&serde_json::to_vec(&program.export()).unwrap()).unwrap(),
        &Default::default(),
    )
    .unwrap();
    program.run(42).unwrap()
}

fn complete(result: &SourceScenarioReport) {
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}; {:?}",
        result.diagnostic,
        result.report.halt_diagnostic
    );
    super::assert_native_replay(result);
}

#[test]
fn source_parry_dodges_pay_stamina_and_bind_actual_inputs_without_critical_dodge() {
    for owner in ["blackbird", "hathor", "haniel"] {
        let source = format!(
            "options stop=victory crit=random seed=42 stamina_capacity=60 initial_stamina=60
            stamina_use_efficiency%=1 stamina_recovery_rate=0;
            {owner} char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_energy=0;
            mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_energy=0;
            target hp=100000000 def=1080 resist%=0; active mint;
            repeat 2 {{{owner} dash[parry=true]; {owner} attack; wait(1);}}"
        );
        let result = run(&source);
        complete(&result);
        assert_eq!(result.occurrences[0].command_indices.len(), 2);
        assert_eq!(result.report.parry_receipts.len(), 2);
        for receipt in &result.report.parry_receipts {
            let GameActorParryEvent::AfterAction { command_index } =
                result.request.parry_events[receipt.event_index]
            else {
                panic!("unbound parry")
            };
            assert_eq!(
                receipt.time_us,
                result.request.actions[command_index].timestamp_us()
            );
            assert!(matches!(
                result.request.actions[command_index],
                GameActionCommand::PlayerInput {
                    input: crate::simulation::PlayerInput::Dash,
                    critical_success: false,
                    ..
                }
            ));
        }
        let value = serde_json::to_value(&result.report).unwrap();
        assert_eq!(
            value["combat_stamina"]["total_spent"],
            serde_json::json!("30/1")
        );
        let ripostes: usize = result
            .report
            .action_metadata_ledger
            .iter()
            .filter(|entry| {
                result
                    .report
                    .action_metadata(entry)
                    .unwrap()
                    .action
                    .input_role
                    == Some(crate::simulation::metadata::InputActionRole::CriticalRiposte)
            })
            .map(|entry| entry.command_indices.len())
            .sum();
        assert_eq!(
            ripostes,
            if owner == "blackbird" { 0 } else { 2 },
            "{owner}"
        );
        let plain = run(&source.replace("parry=true", "parry=false"));
        complete(&plain);
        assert!(plain.report.parry_receipts.is_empty());
        if owner == "haniel" {
            for command_index in [0, usize::MAX] {
                let mut invalid = result.request.clone();
                invalid.parry_events[0] = GameActorParryEvent::AfterAction { command_index };
                assert!(
                    crate::simulation::PreparedGameScenario::new(&invalid, &Default::default())
                        .is_err()
                );
            }
            let mut duplicate = result.request.clone();
            duplicate
                .parry_events
                .push(duplicate.parry_events[0].clone());
            assert!(
                crate::simulation::PreparedGameScenario::new(&duplicate, &Default::default())
                    .is_err()
            );
        }
    }
}

#[test]
fn source_parry_qualified_support_settles_the_finisher_then_phantom_step() {
    for (hp, recipients) in [(100_000_000, 2), (1, 1)] {
        let source = format!(
            "options stop=victory crit=random seed=42;
            daffodil char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_energy=120;
            fadia char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_cycle=100;
            target max_hp=100000000 hp={hp} def=1080 resist%=0;
            target hp=100000000 def=1080 resist%=0; active daffodil;
            daffodil burst[target=t1]; fadia swap; wait(1); daffodil swap[target=t1,parry=true];"
        );
        let result = run(&source);
        complete(&result);
        let occurrence = &result.occurrences[3];
        assert_eq!(
            occurrence.completed_us,
            Some(occurrence.started_us + 1_667_260 + 1_645_027)
        );
        let command = occurrence.command_indices[0];
        let hits: Vec<_> = result
            .report
            .hit_receipts
            .iter()
            .filter(|hit| hit.command_index == Some(command))
            .collect();
        assert_eq!(
            hits.iter()
                .filter(|hit| result
                    .report
                    .hit_metadata(hit)
                    .unwrap()
                    .packet
                    .damage_effect_id
                    == crate::characters::daffodil::phantom::QTE)
                .count(),
            recipients
        );
        assert_eq!(
            hits.iter()
                .filter(|hit| result
                    .report
                    .hit_metadata(hit)
                    .unwrap()
                    .packet
                    .damage_effect_id
                    == crate::characters::daffodil::phantom::APPEAR_SUCCESS)
                .count(),
            recipients
        );
        assert_eq!(
            hits.iter()
                .filter(|hit| result
                    .report
                    .hit_metadata(hit)
                    .unwrap()
                    .packet
                    .damage_effect_id
                    == crate::characters::daffodil::phantom::ENTRY1)
                .count(),
            recipients
        );
        let value = serde_json::to_value(&result.report).unwrap();
        assert_eq!(
            value["final_actor_states"][0]["resources"]["daffodil.phantom_step_charges"]["current"],
            0
        );
    }
}

#[test]
fn source_parry_blackbird_form_grants_one_real_skill_permission_without_an_extra_attack() {
    let source = "options stop=victory crit=random seed=42 stamina_capacity=30 initial_stamina=30
        stamina_use_efficiency%=1 stamina_recovery_rate=0;
        blackbird char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_energy=100;
        target hp=100000000 def=1080 resist%=0; active blackbird;
        blackbird burst; blackbird dash[parry=true];
        if !.blackbird.skill.ready {let assertion_failure=1/0;}
        blackbird skill;
        if .blackbird.skill.ready {let assertion_failure=1/0;}";
    let result = run(source);
    complete(&result);
    let parry = &result.report.parry_receipts[0];
    assert_eq!(
        parry.malice_granted,
        crate::simulation::ExactFraction::new(0, 1).unwrap()
    );
    assert_eq!(
        parry.skill_permission_until_us,
        Some(parry.time_us + 30_000_000)
    );
    assert_eq!(result.request.actions.iter().filter(|command| matches!(command,
        GameActionCommand::InvokeAbility {ability_id, ..} if ability_id=="GA_BlackBird_Evolve_Skill")).count(), 1);
    let rejected = run(&format!("{source} blackbird skill;"));
    assert!(!rejected.report.success && !rejected.report.execution_completed);
    super::assert_native_replay(&rejected);
}

#[test]
fn source_parry_parameters_diagnose_unvisited_types_and_owner_families_with_utf16_ranges() {
    for (action, token) in [
        ("mint swap[parry=false]", "false"),
        ("haniel skill[parry=true]", "true"),
        ("haniel dash[parry=\"true\"]", "\"true\""),
        ("haniel dash[parry=2]", "2"),
    ] {
        let source = format!(
            "# 🛡️\noptions duration=10 crit=fixed;
            mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
            haniel char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
            target hp=100000000 def=1080 resist%=0; active mint;
            if 0 {{{action};}}"
        );
        let errors = PreparedSourceScenario::new(&source, Default::default(), &Default::default())
            .err()
            .unwrap();
        assert_eq!(
            errors[0].code,
            crate::dsl::validation::DiagnosticCode::Configuration
        );
        let loc = &errors[0].loc;
        assert_eq!(
            String::from_utf16(
                &source
                    .encode_utf16()
                    .skip(loc.offset)
                    .take(loc.length)
                    .collect::<Vec<_>>()
            )
            .unwrap(),
            token
        );
    }
}

#[test]
fn source_parry_daffodil_entry_retains_two_paid_bursts_and_four_charge_backed_finishers() {
    let result = run(include_str!(
        "../../../../../examples/daffodil-parry-cycles.nte"
    ));
    complete(&result);
    assert_eq!(result.report.parry_receipts.len(), 4);
    assert_eq!(result.report.final_actor_states[0].spent_energy, 240);
    let finishers: Vec<_> = result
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
                == crate::characters::daffodil::phantom::APPEAR_SUCCESS
        })
        .collect();
    assert_eq!(finishers.len(), 8);
    let value = serde_json::to_value(&result.report).unwrap();
    assert_eq!(
        value["final_actor_states"][0]["resources"]["daffodil.phantom_step_charges"]["current"],
        0
    );
    for receipt in &result.report.parry_receipts {
        let GameActorParryEvent::AfterAction { command_index } =
            result.request.parry_events[receipt.event_index]
        else {
            panic!("unbound parry")
        };
        assert!(matches!(
            result.request.actions[command_index],
            GameActionCommand::SwitchActor {
                target_actor_index: 0,
                ..
            }
        ));
        assert_eq!(
            finishers
                .iter()
                .filter(|hit| hit.command_index == Some(command_index))
                .count(),
            2
        );
    }
}

#[test]
fn source_parry_invalid_entry_fails_without_switch_or_grant_and_replays_its_failure() {
    for active in ["mint", "daffodil"] {
        let source = format!(
            "options duration=10 crit=fixed;
            daffodil char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
            mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
            target hp=100000000 def=1080 resist%=0; active {active};
            daffodil swap[parry=true];"
        );
        let result = run(&source);
        assert_rejected_entry(&result);
        assert!(result.report.hit_receipts.is_empty());
    }
}

pub(super) fn assert_rejected_entry(result: &SourceScenarioReport) {
    let report = &result.report;
    assert!(!report.success && !report.execution_completed);
    let rejection = report.rejected_action.as_ref().unwrap();
    let diagnostic = result.diagnostic.as_ref().unwrap();
    assert_eq!(
        diagnostic.code,
        crate::dsl::validation::DiagnosticCode::Admission
    );
    assert_eq!(
        diagnostic.loc,
        result.action_locations[rejection.command_index]
    );
    assert!(diagnostic.message.starts_with("daffodil swap failed at "));
    assert!(
        diagnostic.message.ends_with(
            "Assumed entry parry requires a live charge and an eligible distinct entry."
        )
    );
    assert_eq!(result.occurrences.last().unwrap().completed_us, None);
    assert!(report.parry_receipts.is_empty());
    super::assert_native_replay(result);

    let program =
        PreparedSourceScenario::new(&result.source, Default::default(), &Default::default())
            .unwrap();
    let crate::simulation::SourceTrialOutcome::Failed(retained) =
        program.run_batch(report.seed).unwrap()
    else {
        panic!("rejected entry counted as a completed trial");
    };
    assert_eq!(
        serde_json::to_value(retained).unwrap(),
        serde_json::to_value(result).unwrap()
    );
}

#[test]
fn source_parry_rejected_ivory_revival_keeps_the_settled_prefix() {
    let source = "options duration=30 crit=fixed;
        iroi char lvl=80/80 awakening=0 talent=8,8,8 qte=8 start_energy=100 start_moon=100;
        daffodil char lvl=80/80 awakening=0 talent=8,8,8 qte=8 start_energy=0;
        target hp=100000000 def=1080 resist%=0; active iroi;
        iroi skill[hold=0.4]; wait(1); iroi burst; wait(1); daffodil swap[parry=true];";
    let control = run(&source
        .replace("duration=30", "duration=2.261940")
        .replace("daffodil swap[parry=true]", "wait(0)"));
    complete(&control);
    let rejected = run(source);
    assert_rejected_entry(&rejected);
    for report in [&control.report, &rejected.report] {
        assert_eq!(report.absolute_elapsed_us, 6_266_687);
        assert_eq!(report.relative_elapsed_us, 2_261_940);
        assert_eq!(
            report.total_damage_exact,
            crate::simulation::ExactFraction::new(1993, 1).unwrap()
        );
        assert_eq!(report.final_buff_state.active_actor_index, 0);
        assert_eq!(report.final_actor_states[1].hp, 16_180);
    }
    assert_eq!(
        rejected.report.final_actor_states,
        control.report.final_actor_states
    );
    assert_eq!(
        serde_json::to_value(&rejected.report.trace).unwrap(),
        serde_json::to_value(&control.report.trace).unwrap()
    );
}

#[test]
fn daffodil_book_overlaps_support_and_step_and_preserves_off_field_hits() {
    use crate::characters::daffodil::phantom::{ENTRY1, ENTRY4};
    for arc in ["arc", "arc[after=900ms]", "arc[after=1450ms]"] {
        let source = format!(
            "options stop=victory crit=random seed=42;
            daffodil char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_energy=120;
            daffodil add weapon=fork_blackbook refine=4 lvl=80/80;
            fadia char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_cycle=100;
            zankou char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_cycle=100;
            target hp=100000000 def=1080 resist%=0; active zankou;
            daffodil swap; daffodil burst; fadia swap; wait(1); daffodil swap;
            daffodil {arc}; fadia swap[after=950ms]; wait(3);"
        );
        let result = run(&source);
        complete(&result);
        let hit_time = |effect: &str| {
            let hits = result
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
                        == effect
                })
                .collect::<Vec<_>>();
            assert_eq!(hits.len(), 1);
            hits[0].time_us
        };
        let departure = result.request.actions.last().unwrap().timestamp_us();
        assert!(hit_time(ENTRY1) <= departure);
        assert!(hit_time(ENTRY4) > departure);
    }
}
