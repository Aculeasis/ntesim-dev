use super::source_trials::dispatch;
use serde_json::{Value, json};

fn call(action: &str, payload: Value) -> Result<Value, String> {
    dispatch(action, &serde_json::to_vec(&payload).unwrap())
}

fn compiled(rotation: &str) -> Value {
    compiled_with_options("stop=victory", rotation)
}

fn compiled_with_options(options: &str, rotation: &str) -> Value {
    let source = format!(
        "options {options} iteration=3 crit=random; mint char lvl=80/80 awakening=0 talent=1 start_energy=0; target hp=100000000 def=0 resist%=0; active mint; {rotation}"
    );
    compile_source(source)
}

fn compile_source(source: String) -> Value {
    let response = ntesim_content::dsl::source::compile_response(
        &ntesim_content::dsl::compiler::SourceRequest {
            source,
            limits: Default::default(),
        },
    );
    serde_json::to_value(response.compiled.unwrap()).unwrap()
}

#[test]
fn chunks_preserve_native_live_reports_seeds_statistics_and_admission_failures() {
    let artifact = compiled("while .time < 3 { mint attack; wait(1); }");
    call("start_source_trials", artifact.clone()).unwrap();
    let first = call("step_source_trials", json!({"offset":0,"count":1})).unwrap();
    assert_eq!(first["samples_delta"].as_array().unwrap().len(), 1);
    let execution: ntesim_content::simulation::SourceScenarioReport =
        serde_json::from_value(first["first_execution"].clone()).unwrap();
    let native = ntesim_content::simulation::run_game_scenario_report(
        &execution.request,
        &Default::default(),
    )
    .unwrap();
    assert_eq!(
        serde_json::to_value(native).unwrap(),
        serde_json::to_value(execution.report).unwrap()
    );
    assert!(call("step_source_trials", json!({"offset":0,"count":1})).is_err());
    let inspected = call(
        "inspect_source_damage",
        json!({"compiled":artifact,"seed":43}),
    )
    .unwrap();
    assert_eq!(inspected["seed"], 43);
    assert!(inspected["hits"][0]["calculation"]["stat"].is_string());
    assert!(
        first["first_execution"]["report"]["hit_receipts"][0]
            .get("calculation")
            .is_none()
    );
    let tail = call("step_source_trials", json!({"offset":1,"count":2})).unwrap();
    let tail_aggregate = call("snapshot_source_trials", json!(0)).unwrap();
    let sample = call("run_source_sample", json!({"compiled":artifact,"seed":43})).unwrap();
    assert_eq!(sample["report"]["seed"], 43);
    assert_eq!(
        inspected["total_damage_exact"],
        sample["report"]["total_damage_exact"]
    );
    assert_eq!(
        inspected["hits"][0]["damage"],
        sample["report"]["hit_receipts"][0]["damage"]
    );
    assert_eq!(sample["source"], artifact["input"]["source"]);
    call("start_source_trials", artifact.clone()).unwrap();
    let whole = call("step_source_trials", json!({"offset":0,"count":3})).unwrap();
    let whole_aggregate = call("snapshot_source_trials", json!(0)).unwrap();
    assert_eq!(tail_aggregate, whole_aggregate);
    assert!(whole.get("aggregate").is_none());
    let mut samples = first["samples_delta"].as_array().unwrap().clone();
    samples.extend(tail["samples_delta"].as_array().unwrap().iter().cloned());
    assert_eq!(samples, *whole["samples_delta"].as_array().unwrap());
    let restored = call(
        "resume_source_trials",
        json!({"compiled":artifact,"samples":first["samples_delta"]}),
    )
    .unwrap();
    assert_eq!(restored["first_execution"], first["first_execution"]);
    assert!(restored["samples_delta"].as_array().unwrap().is_empty());
    let resumed = call("step_source_trials", json!({"offset":1,"count":1})).unwrap();
    assert_eq!(resumed["samples_delta"][0], whole["samples_delta"][1]);
    let finished = call("step_source_trials", json!({"offset":2,"count":1})).unwrap();
    assert_eq!(finished["samples_delta"][0], whole["samples_delta"][2]);
    assert_eq!(
        call("snapshot_source_trials", json!(0)).unwrap(),
        whole_aggregate
    );
    let mut tampered = first["samples_delta"].clone();
    tampered[0]["events"] = json!(999);
    let mut tampered_shp_superseded = first["samples_delta"].clone();
    tampered_shp_superseded[0]["shp"] = json!(12.34);
    let mut tampered_shp_value = first["samples_delta"].clone();
    tampered_shp_value[0]["shp"]["relative"] = json!(9999.0);
    let mut tampered_dps_value = first["samples_delta"].clone();
    tampered_dps_value[0]["dps"]["absolute"] = json!(9999.0);
    let mut stale = artifact.clone();
    stale["engine_source_sha256"] = json!("stale");
    for payload in [
        json!({"compiled":artifact,"samples":tampered}),
        json!({"compiled":artifact,"samples":tampered_shp_superseded}),
        json!({"compiled":artifact,"samples":tampered_shp_value}),
        json!({"compiled":artifact,"samples":tampered_dps_value}),
        json!({"compiled":stale,"samples":first["samples_delta"]}),
        json!({"compiled":artifact,"samples":[]}),
        json!({"compiled":artifact,"samples":whole["samples_delta"]}),
    ] {
        assert!(call("resume_source_trials", payload).is_err());
        assert!(call("step_source_trials", json!({"offset":0,"count":1})).is_err());
    }
    call("start_source_trials", compiled("mint burst;")).unwrap();
    let failed = call("step_source_trials", json!({"offset":0,"count":1})).unwrap();
    assert!(call("snapshot_source_trials", json!(0)).is_err());
    assert_eq!(failed["failure"]["diagnostic"]["code"], "admission");
    assert!(failed["samples_delta"].as_array().unwrap().is_empty());
    assert!(call("step_source_trials", json!({"offset":0,"count":1})).is_err());
    assert!(call("start_source_trials", json!({})).is_err());
    assert!(call("step_source_trials", json!({"offset":0,"count":1})).is_err());

    let early = compiled_with_options("duration=10", "wait(4);");
    call("start_source_trials", early).unwrap();
    let failed = call("step_source_trials", json!({"offset":0,"count":1})).unwrap();
    assert_eq!(failed["failure"]["diagnostic"]["code"], "rotation_ended");
    assert!(
        failed["failure"]["diagnostic"]["message"]
            .as_str()
            .unwrap()
            .contains("6s remaining")
    );
    assert!(failed["samples_delta"].as_array().unwrap().is_empty());

    // On the real compile/start path, a warm prepared program must not make
    // the original source text a substitute for validating the artifact.
    let response = super::source_api::dispatch(
        "compile_source",
        &serde_json::to_vec(&artifact["input"]).unwrap(),
    )
    .unwrap();
    assert_eq!(response["compiled"], artifact);
    call("start_source_trials", artifact.clone()).unwrap();
    let mut tampered_request = artifact.clone();
    tampered_request["request"]["seed"] = json!(91);
    assert!(
        call("start_source_trials", tampered_request)
            .unwrap_err()
            .contains("authored input")
    );
    let mut invalid_limits = artifact.clone();
    invalid_limits["input"]["limits"]["maxSteps"] = json!(0);
    assert!(
        call("start_source_trials", invalid_limits)
            .unwrap_err()
            .contains("compilation limits")
    );
    assert!(call("snapshot_source_trials", json!(0)).is_err());

    let mut bounded_artifact = artifact.clone();
    bounded_artifact["input"]["limits"]["maxSteps"] = json!(1);
    call("start_source_trials", bounded_artifact).unwrap();
    let bounded = call("step_source_trials", json!({"offset":0,"count":1})).unwrap();
    assert!(
        bounded["failure"]["diagnostic"]["message"]
            .as_str()
            .unwrap()
            .contains("limit 1")
    );
    assert!(bounded["samples_delta"].as_array().unwrap().is_empty());
}

#[test]
fn comparison_export_preserves_partial_exact_results_in_both_representations() {
    let source = include_str!("../../research/tests/fixtures/source-mean-overflow.nte");
    let request: Value = serde_json::from_str(include_str!(
        "../../research/tests/fixtures/source-mean-overflow.json"
    ))
    .unwrap();
    let payload = json!({"baseline":source,"candidate":source,"request":request});
    let result = super::source_reports::dispatch(
        "compare_source_reports",
        &serde_json::to_vec(&payload).unwrap(),
    )
    .unwrap();
    let comparison = &result["comparison"];
    let exported: Value = serde_json::from_str(result["report_json"].as_str().unwrap()).unwrap();
    assert!(
        &exported == comparison,
        "comparison differs from report_json"
    );
    assert_eq!(comparison["complete"], false);
    assert_eq!(
        comparison["mean_damage_delta"],
        json!({"numerator":"0","denominator":"1"})
    );
    assert_eq!(comparison.get("mean_dps_delta"), Some(&Value::Null));
    assert_eq!(comparison["pairs"].as_array().unwrap().len(), 6);
    for arm in ["baseline", "candidate"] {
        assert_eq!(comparison[arm]["complete"], false);
        assert_eq!(comparison[arm]["mean_damage"], "166/1");
        assert_eq!(comparison[arm].get("mean_dps"), Some(&Value::Null));
        assert_eq!(comparison[arm]["runs"].as_array().unwrap().len(), 6);
    }
}

#[test]
fn source_report_transport_preserves_native_exports_replay_and_rejected_comparisons() {
    let artifact = compiled("mint attack; wait(1);");
    let invoke = |action: &str, payload| {
        super::source_reports::dispatch(action, &serde_json::to_vec(&payload).unwrap())
    };
    let exported = invoke(
        "export_source_report",
        json!({"compiled":artifact,"seed":42}),
    )
    .unwrap();
    let native: ntesim_content::simulation::export::SourceReportExport =
        serde_json::from_str(exported["report_json"].as_str().unwrap()).unwrap();
    native.replay().unwrap();
    assert_eq!(
        exported["csv_tables"],
        serde_json::to_value(native.csv_tables().unwrap()).unwrap()
    );
    let replayed = invoke(
        "replay_source_report",
        json!({"report_json":exported["report_json"]}),
    )
    .unwrap();
    assert_eq!(replayed["reconciled"], true);
    let mut altered = artifact.clone();
    altered["engine_source_sha256"] = json!("changed");
    assert!(
        invoke(
            "export_source_report",
            json!({"compiled":altered,"seed":42})
        )
        .is_err()
    );
    let baseline = artifact["input"]["source"].as_str().unwrap();
    let request = json!({"schema_version":1,"seeds":[42],"max_events_per_run":1000,
        "max_total_events":4000,"max_receipt_bytes":1048576});
    for (candidate, complete) in [
        (baseline.to_string(), true),
        (baseline.replace("mint attack;", "mint burst;"), false),
    ] {
        let result = invoke(
            "compare_source_reports",
            json!({"baseline":baseline,"candidate":candidate,"request":request}),
        )
        .unwrap();
        assert_eq!(result["comparison"]["complete"], complete);
        assert_eq!(result["comparison"]["mean_dps_delta"].is_null(), !complete);
    }
    let search_request = json!({"schema_version":1,"experiment":request,
        "objective":{"metric":"mean_dps","direction":"maximize"},
        "candidates":[{"id":"baseline","source":baseline},
            {"id":"failed","source":baseline.replace("mint attack;", "mint burst;")}]});
    let prefix = invoke(
        "search_source_reports",
        json!({"request":search_request,"max_new_trials":1}),
    )
    .unwrap();
    assert_eq!(prefix["search"]["complete"], false);
    let resumed = invoke(
        "search_source_reports",
        json!({"request":search_request,
        "checkpoint_json":prefix["checkpoint_json"],"max_new_trials":1}),
    )
    .unwrap();
    let native = ntesim_research::trials::source::search::run(
        serde_json::from_value(search_request.clone()).unwrap(),
        None,
        2,
    )
    .unwrap();
    assert_eq!(resumed["search"], serde_json::to_value(native).unwrap());
    assert_eq!(resumed["search"]["complete"], true);
    assert_eq!(resumed["search"]["success"], false);
    assert_eq!(resumed["search"]["ranking"].as_array().unwrap().len(), 1);
    assert_eq!(resumed["search"]["ranking"][0]["candidate_id"], "baseline");
    assert_eq!(
        serde_json::from_str::<Value>(resumed["report_json"].as_str().unwrap()).unwrap(),
        resumed["search"]
    );
    let mut incompatible = prefix["search"]["checkpoint"].clone();
    incompatible["engine_source_sha256"] = json!("stale");
    assert!(
        invoke(
            "search_source_reports",
            json!({"request":search_request,
        "checkpoint_json":serde_json::to_string(&incompatible).unwrap(),"max_new_trials":1})
        )
        .is_err()
    );
}

#[test]
fn crit_overcap_rejects_invalid_chunks_atomically_in_json_and_binary() {
    use ntesim_content::simulation::ExactFraction;
    use ntesim_research::trials::studio::Observation;

    let artifact = compile_source(
        "options duration=3 iteration=2 strict=false seed=42;
        mint char lvl=80/80 awakening=0 talent=1; mint add stats cr%=1.05 atk=4000000000000001;
        target hp=9007199254740991 def=0 resist%=0; active mint; mint skill; wait(3);"
            .into(),
    );
    let chunk = call(
        "run_source_chunk",
        json!({"compiled": artifact, "start_offset": 0, "count": 2}),
    )
    .unwrap();
    let rows: Vec<Observation> = serde_json::from_value(chunk["observations"].clone()).unwrap();
    assert_eq!(rows[1].crit_overcap[0].stats.over_hits, 2);
    let add_json = |rows: &[Observation]| {
        call(
            "add_source_observations",
            json!({"observations": rows, "elapsed_ms": 0, "snapshot": true}),
        )
    };
    call("start_source_trials", artifact).unwrap();
    let reject = |bad: &[Observation]| {
        let mut frame = vec![0; 9]; // zero elapsed time, no snapshot
        frame.extend(super::obs_bin::encode(bad).unwrap());
        let binary = super::source_trials::add_source_observations_bin(&frame, true);
        assert_eq!(binary.err().as_deref(), Some("Invalid CRIT statistics"));
        assert_eq!(add_json(bad).unwrap_err(), "Invalid CRIT statistics");
    };
    let damage = rows[1].crit_overcap[0].stats.over_damage;
    assert_eq!(damage, 10_800_000_000_001_612);
    for forged in [damage + 1, damage - 1] {
        assert_eq!(forged as f64, damage as f64);
        let mut bad = rows.clone();
        bad[1].crit_overcap[0].stats.over_damage = forged;
        reject(&bad);
    }
    for (n, d) in [(1, u128::from(u64::MAX)), (1, 1 << 100), (1 << 100, 1)] {
        let mut bad = rows.clone();
        let stats = &mut bad[1].crit_overcap[0].stats;
        let excess = ExactFraction::new(n, d).unwrap();
        if n == 1 {
            stats.min_excess = excess;
        } else {
            stats.max_excess = excess;
        }
        stats.total_excess = stats.min_excess.add(stats.max_excess).unwrap();
        reject(&bad);
    }
    // Both seeds must still be available after every rejected chunk.
    assert_eq!(add_json(&rows).unwrap()["completed"], 2);
}

#[test]
fn binary_chunk_and_program_key_match_json_aggregation_parity() {
    let artifact = compiled("mint attack; wait(0.5);");

    let chunk_json_0 = call(
        "run_source_chunk",
        json!({"compiled": artifact.clone(), "start_offset": 0, "count": 2}),
    )
    .unwrap();
    let chunk_json_1 = call(
        "run_source_chunk",
        json!({"compiled": artifact.clone(), "start_offset": 2, "count": 1}),
    )
    .unwrap();
    call("start_source_trials", artifact.clone()).unwrap();
    call(
        "add_source_observations",
        json!({
            "observations": chunk_json_0["observations"],
            "elapsed_ms": 5.0,
            "snapshot": false,
        }),
    )
    .unwrap();
    let expected_agg = call(
        "add_source_observations",
        json!({
            "observations": chunk_json_1["observations"],
            "elapsed_ms": 12.5,
            "snapshot": true,
        }),
    )
    .unwrap();

    let run_bin_chunk = |req: Value| {
        let framed =
            super::source_trials::run_source_chunk_bin(&serde_json::to_vec(&req).unwrap(), true)
                .unwrap();
        assert_eq!(framed[0], 1);
        let meta_len = u32::from_le_bytes(framed[1..5].try_into().unwrap()) as usize;
        let meta: Value = serde_json::from_slice(&framed[5..5 + meta_len]).unwrap();
        let obs_bin = framed[5 + meta_len..].to_vec();
        (meta, obs_bin)
    };

    let (meta0, obs_bin0) = run_bin_chunk(json!({
        "compiled": artifact.clone(),
        "program_key": "run-key-1",
        "start_offset": 0,
        "count": 2,
    }));
    let (meta1, obs_bin1) = run_bin_chunk(json!({
        "program_key": "run-key-1",
        "start_offset": 2,
        "count": 1,
    }));
    assert_eq!(
        meta0["data"]["first_execution"],
        chunk_json_0["first_execution"]
    );
    assert!(meta0["data"].get("samples").is_none());
    assert_eq!(
        serde_json::to_value(super::obs_bin::decode(&obs_bin0).unwrap()).unwrap(),
        chunk_json_0["observations"]
    );
    assert!(meta1["data"]["first_execution"].is_null());
    assert!(meta1["data"].get("samples").is_none());
    assert_eq!(
        serde_json::to_value(super::obs_bin::decode(&obs_bin1).unwrap()).unwrap(),
        chunk_json_1["observations"]
    );

    assert!(
        super::source_trials::run_source_chunk_bin(
            &serde_json::to_vec(
                &json!({"program_key": "wrong-key", "start_offset": 0, "count": 1})
            )
            .unwrap(),
            true,
        )
        .is_err()
    );
    assert!(
        super::source_trials::run_source_chunk_bin(
            &serde_json::to_vec(&json!({"start_offset": 0, "count": 1})).unwrap(),
            true,
        )
        .is_err()
    );

    call("start_source_trials", artifact).unwrap();
    let feed_bin = |obs_bin: Vec<u8>, elapsed_ms: f64, snapshot: bool| -> Value {
        let mut buf = Vec::with_capacity(9 + obs_bin.len());
        buf.extend_from_slice(&elapsed_ms.to_le_bytes());
        buf.push(u8::from(snapshot));
        buf.extend_from_slice(&obs_bin);
        let bytes = super::source_trials::add_source_observations_bin(&buf, true).unwrap();
        serde_json::from_slice(&bytes).unwrap()
    };
    let mid = feed_bin(obs_bin0, 5.0, false);
    assert!(mid["data"].is_null());
    let final_resp = feed_bin(obs_bin1, 12.5, true);
    assert_eq!(final_resp["data"], expected_agg);

    // API-01: stateless chunk validates zero, oversized, and out-of-range counts before allocation.
    for bad in [
        json!({"program_key": "run-key-1", "start_offset": 0, "count": 0}),
        json!({"program_key": "run-key-1", "start_offset": 0, "count": 51}),
        json!({"program_key": "run-key-1", "start_offset": 2, "count": 2}),
    ] {
        assert!(call("run_source_chunk", bad).is_err());
    }

    // RES-02 & API-02: invalid chunk observations are rejected before mutating Collector state.
    let artifact_retry = compiled("mint attack; wait(0.5);");
    let valid_chunk = call(
        "run_source_chunk",
        json!({"compiled": artifact_retry.clone(), "start_offset": 0, "count": 2}),
    )
    .unwrap();
    let mut bad_row = valid_chunk["observations"][1].clone();
    bad_row["actors"].as_array_mut().unwrap().clear();
    call("start_source_trials", artifact_retry).unwrap();
    assert!(
        call(
            "add_source_observations",
            json!({
                "observations": [valid_chunk["observations"][0].clone(), bad_row],
                "elapsed_ms": 5.0,
                "snapshot": false,
            })
        )
        .is_err()
    );
    let snapshot_error = call(
        "add_source_observations",
        json!({
            "observations": valid_chunk["observations"],
            "elapsed_ms": -1.0,
            "snapshot": true,
        }),
    )
    .unwrap_err();
    assert!(snapshot_error.contains("finite elapsed time"));

    let retry_ok = call(
        "add_source_observations",
        json!({
            "observations": valid_chunk["observations"],
            "elapsed_ms": 5.0,
            "snapshot": true,
        }),
    );
    assert_eq!(retry_ok.unwrap()["completed"], 2);
}
