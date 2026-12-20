use super::*;

pub(super) fn assert_support_counts(report: &GameScenarioReport, row: &Observation) {
    for (actor, counts) in row.actions.iter().enumerate() {
        let dispatches = report
            .trace
            .iter()
            .filter(|event| {
                event.event_kind == "support_dispatch" && event.from_actor == Some(actor)
            })
            .count();
        assert_eq!(
            counts.get("qte").copied().unwrap_or_default(),
            dispatches as f64,
            "actor {actor}"
        );
    }
}

#[test]
fn shared_switch_counts_each_admitted_ability_for_its_owner() {
    let scorch = include_str!("../../../../../../presets/studio/baicang-scorch.nte");
    let blackbird = include_str!("../../../../../../presets/studio/zankou-blackbird.nte");
    let multi = scorch.replace(
        "active baicang;",
        "target hp=1000000000 def=1080 resist%=0.2; active baicang;",
    );
    for (source, qtes, entries) in [
        (scorch, 4., 2.),
        (blackbird, 10., 6.),
        (multi.as_str(), 4., 2.),
    ] {
        let program =
            PreparedSourceScenario::new(source, Default::default(), &Default::default()).unwrap();
        let mut report = program.run_sample(42).unwrap().report;
        if source == multi {
            assert!(report.hit_receipts.iter().any(|hit| hit.target_index == 1));
            assert!(
                report
                    .hit_receipts
                    .iter()
                    .any(|hit| hit.autonomous_event_index.is_some())
            );
        }
        if source == blackbird {
            let mut by_command = std::collections::BTreeMap::new();
            for spend in report.trace.iter().filter_map(|event| event.energy_spend()) {
                if spend.recipient_actor_index == 3 {
                    by_command
                        .entry(spend.command_index)
                        .or_insert_with(Vec::new)
                        .push(spend.ability_id.as_str());
                }
            }
            assert!(by_command.values().any(
                |abilities| abilities.as_slice() == ["GA_Daffodill_QTE", "GA_Daffodill_Melee"]
            ));
        }
        let detailed = observe(program.request(), &report, true).unwrap();
        let compact = observe_batch(completed_batch(&program, 42));
        for row in [&detailed, &compact] {
            assert_support_counts(&report, row);
            assert_eq!(row.actions[3]["qte"], qtes);
            assert_eq!(row.actions[3]["invoke"], entries);
        }
        assert_eq!(
            serde_json::to_value(&detailed).unwrap(),
            serde_json::to_value(compact).unwrap()
        );
        report.action_metadata_ledger.reverse();
        assert_eq!(
            observe(program.request(), &report, true).unwrap().actions,
            detailed.actions
        );
    }
}

#[test]
fn repeated_spends_preserve_multiplicity_and_conflicting_categories_fail() {
    let program = program("", "mint attack;");
    let mut report = program.run_sample(42).unwrap().report;
    let spend = report
        .trace
        .iter()
        .find(|event| event.event_kind == "invoke_ability")
        .unwrap()
        .clone();
    report.trace.push(spend);
    let entry = report.action_metadata_ledger[0].clone();
    report.action_metadata_ledger.push(entry.clone());
    let row = observe(program.request(), &report, false).unwrap();
    assert_eq!(row.actions[0]["attack"], 2.);
    let mut conflict = report.metadata_catalog[entry.metadata_id].clone();
    conflict.action.primary_slot = None;
    report.action_metadata_ledger[1].metadata_id = report.metadata_catalog.len();
    report.metadata_catalog.push(conflict);
    assert!(
        observe(program.request(), &report, false)
            .unwrap_err()
            .contains("conflicting admission")
    );
}

#[test]
fn controls_utilities_and_cancelled_contacts_count_only_admitted_actions() {
    let cancelled =
        "options stop=victory crit=fixed seed=42 stamina_capacity=200 initial_stamina=200
        stamina_use_efficiency%=1 stamina_recovery_rate=0;
        iroi char lvl=80/80 awakening=0 talent=8,8,8 qte=8 start_energy=0;
        target hp=100000000 def=1080 resist%=0;
        target hp=100000000 def=1080 resist%=0;
        active iroi; iroi dash[critical=true]; wait(0.4); iroi attack, jump; wait(2);";
    for (source, expected) in [
        (cancelled, vec![("dash", 1.), ("invoke", 1.), ("jump", 1.)]),
        (
            include_str!("../../../../../../presets/native/nanally-authority-control.nte"),
            vec![("skill", 2.)],
        ),
        (
            include_str!("../../../../../../examples/lacrimosa-forms.nte"),
            vec![
                ("attack", 16.),
                ("special", 2.),
                ("burst", 1.),
                ("dash", 1.),
            ],
        ),
    ] {
        let program =
            PreparedSourceScenario::new(source, Default::default(), &Default::default()).unwrap();
        let report = program.run_sample(42).unwrap().report;
        let row = observe(program.request(), &report, true).unwrap();
        if source == cancelled {
            assert!(report.hit_receipts.is_empty());
            assert!(row.action_damage[0].is_empty());
        }
        let counts: Values = expected
            .into_iter()
            .map(|(key, value)| (key.to_owned(), value))
            .collect();
        assert_eq!(row.actions[0], counts);
        assert_eq!(
            observe_batch(completed_batch(&program, 42)).actions,
            row.actions
        );
    }
}
