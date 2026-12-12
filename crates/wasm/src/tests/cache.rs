use super::*;

#[test]
fn prepared_game_cache_preserves_seeded_reports_and_invalidates_all_input_changes() {
    let mut request: GameScenarioRequest = serde_json::from_slice(include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/research-crit.json"
    )))
    .unwrap();
    request.actors[0].talent_levels = Some([1, 2, 3]);
    request.actors[0].character_max_level = Some(80);
    let limits = ExecutionLimits::default();
    let compare = |request: &GameScenarioRequest| {
        let cached = dispatch_simulate_game(&serde_json::to_vec(request).unwrap());
        let fresh = simulation::run_game_scenario_report(request, &limits);
        match (cached, fresh) {
            (Ok(cached), Ok(fresh)) => assert_eq!(
                serde_json::to_value(cached).unwrap(),
                serde_json::to_value(fresh).unwrap()
            ),
            (Err(cached), Err(fresh)) => assert_eq!(cached, fresh),
            _ => panic!("cached and fresh execution disagree"),
        }
    };
    for seed in [42, 43, 0, u64::MAX, 42] {
        request.seed = seed;
        compare(&request);
    }
    let original = request.clone();
    request.actors[0].talent_levels = Some([10, 10, 10]);
    compare(&request);
    request.actors[0].static_stats.atk.numerator += 123;
    compare(&request);
    request.targets[0].defense += 100;
    compare(&request);
    request.relative_duration_us = 1;
    compare(&request);
    compare(&request);
    request.active_actor_index = usize::MAX;
    compare(&request);
    // Rejected preparation must not poison a subsequent valid replay.
    compare(&original);
    let mut unknown = serde_json::to_value(&original).unwrap();
    unknown["unknown_field"] = json!(true);
    assert!(dispatch_simulate_game(&serde_json::to_vec(&unknown).unwrap()).is_err());
    compare(&original);
}

#[test]
fn program_single_and_batch_caches_reuse_replace_and_recover_from_rejected_preparation() {
    let mut request: GameScenarioRequest =
        serde_json::from_slice(include_bytes!("../../../../examples/research-crit.json")).unwrap();
    request.actors[0].talent_levels = Some([1, 2, 3]);
    request.actors[0].character_max_level = Some(80);
    let mut program = GameScenarioProgramRequest {
        request,
        branches: vec![],
        energy_waits: vec![],
    };
    let compare = |program: &GameScenarioProgramRequest| {
        let raw = serde_json::to_vec(program).unwrap();
        let cached = dispatch_simulate_game_program(&raw);
        let fresh = simulation::run_game_program_report(program, &ExecutionLimits::default());
        match (cached, fresh) {
            (Ok(cached), Ok(fresh)) => assert_eq!(
                serde_json::to_value(cached).unwrap(),
                serde_json::to_value(fresh).unwrap()
            ),
            (Err(cached), Err(fresh)) => {
                assert_eq!(program.request.active_actor_index, usize::MAX);
                assert_eq!(cached, fresh);
                return;
            }
            _ => panic!("program cache differs from fresh preparation"),
        }
        let batch = WasmGameProgramBatchRequest {
            program: program.clone(),
            start_seed: 42,
            count: 2,
        };
        let reports =
            dispatch_simulate_game_program_batch(&serde_json::to_vec(&batch).unwrap()).unwrap();
        for (i, report) in reports.into_iter().enumerate() {
            let mut seeded = program.clone();
            seeded.request.seed = 42 + i as u64;
            let fresh =
                simulation::run_game_program_report(&seeded, &ExecutionLimits::default()).unwrap();
            assert_eq!(
                serde_json::to_value(report).unwrap(),
                serde_json::to_value(fresh).unwrap()
            );
        }
    };
    compare(&program);
    program.request.seed = 43;
    compare(&program);
    program.request.targets[0].defense += 100;
    compare(&program);
    let valid = program.clone();
    program.request.active_actor_index = usize::MAX;
    compare(&program);
    let invalid_batch = WasmGameProgramBatchRequest {
        program,
        start_seed: 42,
        count: 2,
    };
    assert!(
        dispatch_simulate_game_program_batch(&serde_json::to_vec(&invalid_batch).unwrap()).is_err()
    );
    compare(&valid);
}

#[test]
fn transport_rejects_wrapped_seed_ranges_without_poisoning_cache() {
    assert!(validate_seed_range(u64::MAX, 2).is_err());
    assert!(validate_seed_range(u64::MAX, 1).is_ok());
    assert!(validate_seed_range(u64::MAX, 0).is_ok());
    let error: Value = serde_json::from_slice(&transport("missing", "{}", true)).unwrap();
    assert_eq!(error["status"], "error");
    let version: Value = serde_json::from_slice(&transport("version", "", true)).unwrap();
    assert_eq!(version, serde_json::to_value(version_info()).unwrap());
}
