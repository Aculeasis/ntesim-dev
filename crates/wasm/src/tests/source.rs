use super::*;

#[test]
fn source_api_returns_compiled_schema_and_structured_diagnostics() {
    let source = include_str!("../../../../presets/studio/s1.nte");
    let invoke = |action: &str, payload: Value| {
        dispatch_invoke(
            &serde_json::to_vec(&serde_json::json!({"action":action,"payload":payload})).unwrap(),
        )
        .unwrap()
        .data
    };
    let compiled = invoke("compile_script", serde_json::json!({"source":source}));
    assert!(compiled["diagnostics"].as_array().unwrap().is_empty());
    let native =
        ntesim_content::dsl::compiler::compile_scenario(source, Default::default()).unwrap();
    assert_eq!(compiled["compiled"], serde_json::to_value(native).unwrap());
    let inspected = invoke("inspect_script", serde_json::json!({"source":source}));
    assert_eq!(inspected["party"], compiled["party"]);
    assert_eq!(
        inspected["party"]["actors"][0]["character_id"],
        "character:1019"
    );
    assert_eq!(inspected["diagnostics"], serde_json::json!([]));
    let diagnostics = invoke(
        "validate_script",
        serde_json::json!({"source":"options duration=1; wait(1 2);"}),
    );
    assert_eq!(diagnostics[0]["code"], "syntax");
    assert!(diagnostics[0]["loc"]["length"].is_number());
    let edit = invoke(
        "edit_script_options",
        serde_json::json!({"source":source,"changes":{"iteration":1}}),
    );
    assert!(edit["source"].as_str().unwrap().contains("iteration=1 "));
    assert!(edit["diagnostics"].as_array().unwrap().is_empty());
}

#[test]
fn street_boxer_static_baseline_source_transport_matches_native_compilation_and_replay() {
    let source = "options duration=2 crit=fixed; mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1; mint add cartridge=streetboxer count=4; mint add stats cr%=0.30; target hp=1000000 def=0 resist%=0; active mint; mint attack;";
    let native =
        ntesim_content::dsl::compiler::compile_scenario(source, Default::default()).unwrap();
    let compiled = dispatch_invoke(
        &serde_json::to_vec(
            &serde_json::json!({"action":"compile_script","payload":{"source":source}}),
        )
        .unwrap(),
    )
    .unwrap()
    .data;
    assert_eq!(compiled["compiled"], serde_json::to_value(&native).unwrap());
    let inspected = dispatch_invoke(
        &serde_json::to_vec(
            &serde_json::json!({"action":"inspect_script","payload":{"source":source}}),
        )
        .unwrap(),
    )
    .unwrap()
    .data;
    assert_eq!(inspected["party"], compiled["party"]);
    let roundtrip: GameScenarioRequest =
        serde_json::from_value(compiled["compiled"]["request"].clone()).unwrap();
    assert_eq!(
        simulation::run_game_scenario(&roundtrip, &ExecutionLimits::default()).unwrap(),
        simulation::run_game_scenario(&native.request, &ExecutionLimits::default()).unwrap()
    );
}

#[test]
fn source_execution_transport_matches_native_and_keeps_dynamic_ranges() {
    for (source, count) in [
        (
            "options stop=victory crit=fixed;
        nanally char lvl=80/80 awakening=0 talent=8,8,8 qte=8 start_energy=100;
        target hp=100000000 def=0 resist%=0; active nanally;
        nanally skill, burst[after=300ms];",
            2,
        ),
        (
            include_str!("../../../../presets/native/live-control.nte"),
            17,
        ),
        (
            include_str!("../../../../examples/blackbird-input-windows.nte"),
            14,
        ),
        (
            include_str!("../../../../examples/manual-break-cycles.nte"),
            10,
        ),
        (
            include_str!("../../../../examples/lacrimosa-sleep-in.nte"),
            27,
        ),
        (
            include_str!("../../../../examples/chaos-verdict-continuations.nte"),
            35,
        ),
        (
            include_str!("../../../../examples/daffodil-parry-cycles.nte"),
            21,
        ),
    ] {
        let request = ntesim_content::dsl::compiler::SourceRequest {
            source: source.into(),
            limits: Default::default(),
        };
        let native = ntesim_content::simulation::run_source(&request, &Default::default()).unwrap();
        let envelope =
            serde_json::to_vec(&serde_json::json!({"action":"run_script", "payload":request}))
                .unwrap();
        let bytes = crate::transport::dispatch_transport("invoke", &envelope, true).unwrap();
        let transported: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert!(transported["data"] == serde_json::to_value(native).unwrap());
        let binary = crate::transport::dispatch_transport("invoke", &envelope, false).unwrap();
        assert!(binary.starts_with(b"NTE\x01"));
        let occurrences = transported["data"]["execution"]["occurrences"]
            .as_array()
            .unwrap();
        assert_eq!(occurrences.len(), count);
        if source.contains("after=300ms") {
            assert_eq!(occurrences[1]["after_us"], 300_000);
            assert_eq!(occurrences[1]["started_us"], 300_000);
        }
        assert!(
            occurrences
                .iter()
                .all(|occurrence| occurrence["loc"]["length"].as_u64().unwrap() > 0)
        );
    }
}
