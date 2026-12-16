use super::*;

fn reject_identity(collector: &mut Collector, report: &GameScenarioReport) {
    let before = collector.completed();
    let error = collector.add(report).unwrap_err();
    assert!(error.starts_with("Report identity differs"), "{error}");
    assert_eq!(collector.completed(), before);
}

#[test]
fn detailed_trial_identity_checks_incoming_schedule_and_stochastic_policy() {
    let rotation = "mint attack; wait_until(9); mint attack;";
    let fixed = program("", rotation);
    let explicit = program("", &format!("incoming mint at=5s damage=100; {rotation}"));
    let stochastic = program(
        "",
        &format!("hurt every interval=4s,6s amount=100,200 actor=mint; {rotation}"),
    );
    let other_policy = program(
        "",
        &format!("hurt every interval=4s,6s amount=200,300 actor=mint; {rotation}"),
    );
    let first = stochastic.run(42).unwrap();
    let next = stochastic.run(43).unwrap();
    assert_ne!(
        serde_json::to_value(&first.request.incoming_damage_events).unwrap(),
        serde_json::to_value(&next.request.incoming_damage_events).unwrap()
    );
    let mut fixed_collector = Collector::new(fixed.export().request, 2).unwrap();
    fixed_collector.add(&fixed.run(42).unwrap().report).unwrap();
    reject_identity(&mut fixed_collector, &explicit.run(43).unwrap().report);
    fixed_collector.add(&fixed.run(43).unwrap().report).unwrap();

    let mut stochastic_collector = Collector::new(stochastic.export().request, 2).unwrap();
    stochastic_collector.add(&first.report).unwrap();
    reject_identity(
        &mut stochastic_collector,
        &other_policy.run(43).unwrap().report,
    );
    let mut edited = next.request.clone();
    edited.incoming_damage_events[0].delivered_damage += 1;
    let replay = ntesim_content::simulation::run_game_scenario_report;
    reject_identity(
        &mut stochastic_collector,
        &replay(&edited, &Default::default()).unwrap(),
    );
    let replayed = replay(&next.request, &Default::default()).unwrap();
    assert_eq!(
        serde_json::to_value(&replayed).unwrap(),
        serde_json::to_value(&next.report).unwrap()
    );
    stochastic_collector.add(&replayed).unwrap();
    assert_eq!(stochastic_collector.completed(), 2);
}

#[test]
fn detailed_trial_identity_checks_authored_inputs_before_aggregation() {
    let blackbird = "options stop=victory seed=42 crit=fixed stamina_capacity=30 initial_stamina=30
        stamina_use_efficiency%=1 stamina_recovery_rate=0;
        blackbird char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_malice=20;
        blackbird add weapon=fork_twinbirds refine=1;
        target hp=100000000 def=0 resist%=0; active blackbird;
        blackbird dash; wait_until(5);
        if .blackbird.res.malice >= 50 { blackbird burst; }
        wait_until(10); blackbird attack;";
    let transition = blackbird.replace(
        "blackbird dash;",
        "combat blackbird at=1s leaving=true; combat blackbird at=3s leaving=false; blackbird dash;",
    );
    let parry = blackbird.replace("blackbird dash;", "blackbird dash[parry=true];");
    let baicang = "options stop=victory seed=42 crit=fixed;
        baicang char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
        baicang add weapon=fork_dustbin refine=1;
        target hp=100000000 def=0 resist%=0; active baicang;
        baicang attack; wait_until(5); baicang attack;";
    let interrupt = baicang.replace(
        "active baicang;",
        "active baicang; interrupt baicang at=100ms;",
    );
    let prepare = |source: &str| {
        PreparedSourceScenario::new(source, Default::default(), &Default::default()).unwrap()
    };

    for (source, changed) in [
        (blackbird, transition),
        (blackbird, parry),
        (baicang, interrupt),
    ] {
        let program = prepare(source);
        let request = program.export().request;
        let first = program.run(42).unwrap();
        let next = prepare(&source.replace("seed=42", "seed=43"))
            .run(43)
            .unwrap();
        let wrong = prepare(&changed).run(43).unwrap();
        assert!(wrong.report.game_dps_computed);
        assert_ne!(
            wrong.report.total_damage_exact,
            next.report.total_damage_exact
        );

        let mut collector = Collector::new(request.clone(), 2).unwrap();
        let empty =
            ntesim_content::simulation::run_game_scenario_report(&request, &Default::default())
                .unwrap();
        reject_identity(&mut collector, &empty);
        collector.add(&first.report).unwrap();
        reject_identity(&mut collector, &wrong.report);
        collector.add(&next.report).unwrap();
        assert_eq!(collector.completed(), 2);
    }
}
