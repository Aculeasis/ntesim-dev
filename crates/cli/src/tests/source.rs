use super::parse;
use crate::commands::CliCommand;

struct Workspace(std::path::PathBuf);

impl Drop for Workspace {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

impl Workspace {
    fn join(&self, name: &str) -> std::path::PathBuf {
        self.0.join(name)
    }
}

fn workspace(case: &str) -> Workspace {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../cache");
    std::fs::create_dir_all(&root).unwrap();
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let directory = root.join(format!("source-{case}-cli-{}-{stamp}", std::process::id()));
    std::fs::create_dir(&directory).unwrap();
    Workspace(directory)
}

fn execute(args: &[String]) -> Result<(serde_json::Value, bool), String> {
    crate::commands::execute(&parse(args)?.command)
}

#[test]
fn cli_cooperative_cancel_retains_prefix_and_resumes_from_relocated_checkpoint() {
    let directory = workspace("control");
    let checkpoint = directory.join("moved=checkpoint.json");
    let signal = directory.join("cancel=now");
    let source = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/incoming-shield-cycles.nte"
    );
    let run = |controls: &[(&str, &str)]| {
        let mut separate = vec!["run-script".into(), source.into()];
        let mut joined = separate.clone();
        for (option, value) in controls {
            separate.extend([option.to_string(), value.to_string()]);
            joined.push(format!("{option}={value}"));
        }
        let result = execute(&separate).unwrap();
        assert!(execute(&joined).unwrap() == result, "{controls:?}");
        result
    };
    let (prefix, complete) = run(&[("--stop-after-inputs", "3")]);
    assert!(!complete);
    assert_eq!(prefix["checkpoint"]["completed_inputs"], 3);
    assert_eq!(prefix["execution"]["report"]["execution_completed"], false);
    std::fs::write(
        &checkpoint,
        serde_json::to_vec(&prefix["checkpoint"]).unwrap(),
    )
    .unwrap();
    std::fs::write(&signal, "cancel").unwrap();
    let cancel = ("--cancel-file", signal.to_str().unwrap());
    let (initial, complete) = run(&[cancel]);
    assert!(!complete);
    assert_eq!(initial["checkpoint"]["completed_inputs"], 0);
    assert_eq!(initial["execution"]["occurrences"], serde_json::json!([]));

    let resume = ("--resume", checkpoint.to_str().unwrap());
    let (cancelled, complete) = run(&[resume, cancel]);
    assert!(!complete);
    assert_eq!(cancelled, prefix);
    std::fs::remove_file(&signal).unwrap();
    let (continued, complete) = run(&[resume, cancel]);
    assert!(complete);
    let (full, complete) = execute(&["run-script".into(), source.into()]).unwrap();
    assert!(complete);
    assert_eq!(continued["execution"], full["execution"]);
    assert!(continued["checkpoint"].is_null());
}

#[test]
fn cli_exports_lossless_reports_and_replays_relocated_complete_and_failed_prefixes() {
    let directory = workspace("report");
    let source = directory.join("input.nte");
    let original = "options stop=victory; mint char lvl=80/80 awakening=0 talent=1 start_energy=0; target hp=100000000 def=0 resist%=0; active mint; mint skill;";
    for complete in [true, false] {
        let output = directory.join(if complete { "complete" } else { "failed" });
        std::fs::write(
            &source,
            if complete {
                original.into()
            } else {
                original.replace("mint skill;", "mint burst;")
            },
        )
        .unwrap();
        let args = [
            "export-script".into(),
            source.to_str().unwrap().into(),
            output.to_str().unwrap().into(),
        ];
        let (manifest, success) = execute(&args).unwrap();
        assert_eq!(success, complete);
        assert_eq!(manifest["execution_completed"], complete);
        for (file, hash) in manifest["files"].as_object().unwrap() {
            let bytes = std::fs::read(output.join(file)).unwrap();
            assert_eq!(ntesim_contracts::sha256(&bytes), hash.as_str().unwrap());
        }
        // Existing destinations are refused without overwriting any report.
        assert!(execute(&args).is_err());
        let relocated = directory.join(if complete {
            "relocated-complete.json"
        } else {
            "relocated-failed.json"
        });
        std::fs::copy(output.join("report.json"), &relocated).unwrap();
        std::fs::write(&source, "a later invalid draft").unwrap();
        let (replayed, verified) =
            execute(&["replay-script".into(), relocated.to_str().unwrap().into()]).unwrap();
        assert!(verified);
        assert_eq!(replayed["reconciled"], true);
        assert_eq!(replayed["execution_completed"], complete);
        assert_eq!(replayed["source_sha256"], manifest["source_sha256"]);
        if !complete {
            assert!(replayed["damage"]["total"]["dps"].is_null());
        }
    }
    let output = directory.join("invalid");
    let (invalid, success) = execute(&[
        "export-script".into(),
        source.to_str().unwrap().into(),
        output.to_str().unwrap().into(),
    ])
    .unwrap();
    assert!(!success);
    assert!(!invalid["diagnostics"].as_array().unwrap().is_empty());
    assert!(!output.exists());
}

#[test]
fn cli_flatten_writes_only_verified_new_scripts_with_authored_or_overridden_seed() {
    let directory = workspace("flatten");
    let input = directory.join("input.nte");
    let original = "options stop=victory seed=71;
        mint char lvl=80/80 awakening=0 talent=1 start_energy=0;
        target hp=100000000 def=0 resist%=0; active mint;
        let count=2; repeat count {mint attack;}";
    std::fs::write(&input, original).unwrap();
    for (name, args, seed, timing_comments) in [
        ("authored.nte", vec![], 71, true),
        ("override.nte", vec!["--seed".into(), "42".into()], 42, true),
        ("joined.nte", vec!["--seed=42".into()], 42, true),
        ("plain.nte", vec!["--no-timing-comments".into()], 71, false),
        (
            "plain-override.nte",
            vec!["--seed=42".into(), "--no-timing-comments".into()],
            42,
            false,
        ),
    ] {
        let output = directory.join(name);
        let mut command = vec![
            "flatten-script".into(),
            input.to_str().unwrap().into(),
            output.to_str().unwrap().into(),
        ];
        command.extend(args);
        let (verification, complete) = execute(&command).unwrap();
        assert!(complete);
        assert_eq!(verification["verified"], true);
        assert_eq!(verification["seed"], seed);
        let bytes = std::fs::read(&output).unwrap();
        let text = std::str::from_utf8(&bytes).unwrap();
        assert_eq!(text.contains("# at="), timing_comments);
        assert!(text.contains("# engine="));
        assert_eq!(
            verification["flattened_sha256"],
            ntesim_contracts::sha256(&bytes)
        );
        assert!(execute(&command).is_err());
        assert_eq!(std::fs::read(&output).unwrap(), bytes);
        // A generated script uses the ordinary CLI and needs no original source.
        let moved = directory.join(&format!("relocated-{name}"));
        std::fs::rename(&output, &moved).unwrap();
        let (rerun, complete) =
            execute(&["run-script".into(), moved.to_str().unwrap().into()]).unwrap();
        assert!(complete);
        assert_eq!(rerun["execution"]["report"]["seed"], seed);
    }
    for args in [
        vec!["--seed", "-1"],
        vec!["--seed=-1"],
        vec!["--seed=9007199254740992"],
        vec!["--seed=0.5"],
    ] {
        let output = directory.join("invalid-seed.nte");
        let mut command = vec![
            "flatten-script".into(),
            input.to_str().unwrap().into(),
            output.to_str().unwrap().into(),
        ];
        command.extend(args.into_iter().map(str::to_owned));
        assert!(execute(&command).is_err());
        assert!(!output.exists());
    }
    std::fs::write(
        &input,
        original.replace("let count=2; repeat count {mint attack;}", "mint burst;"),
    )
    .unwrap();
    let failed = directory.join("rejected.nte");
    let (verification, complete) = execute(&[
        "flatten-script".into(),
        input.to_str().unwrap().into(),
        failed.to_str().unwrap().into(),
    ])
    .unwrap();
    assert!(!complete);
    assert_eq!(verification["verified"], true);
    assert_eq!(verification["success"], false);
    assert!(failed.exists());
    std::fs::write(&input, original.replace("let count=2;", "let count=1/0;")).unwrap();
    let invalid = directory.join("invalid.nte");
    assert!(
        execute(&[
            "flatten-script".into(),
            input.to_str().unwrap().into(),
            invalid.to_str().unwrap().into(),
        ])
        .is_err()
    );
    assert!(!invalid.exists());
}

#[test]
fn cli_source_experiments_read_native_scripts_and_preserve_rejections() {
    let directory = workspace("experiment");
    let request_path = directory.join("seeds.json");
    std::fs::write(&request_path, r#"{"schema_version":1,"seeds":[42,43],"max_events_per_run":1000,"max_total_events":10000,"max_receipt_bytes":8388608}"#).unwrap();
    let source_path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../presets/native/live-control.nte"
    );
    let request = request_path.to_str().unwrap();
    let (batch, complete) =
        execute(&["batch-script".into(), source_path.into(), request.into()]).unwrap();
    assert!(complete, "{batch}");
    assert_eq!(batch["eligible_runs"], 2);
    assert_eq!(batch["runs"][0]["execution"]["report"]["seed"], 42);
    let (comparison, complete) = execute(&[
        "compare-scripts".into(),
        source_path.into(),
        source_path.into(),
        request.into(),
    ])
    .unwrap();
    assert!(complete);
    assert_eq!(comparison["mean_damage_delta"]["numerator"], "0");
    let failed_path = directory.join("failed.nte");
    let setup = "options duration=10 crit=fixed; mint char lvl=80/80 awakening=0 talent=1 start_energy=0; target hp=100000000 def=0 resist%=0; active mint;";
    for (rotation, code, detail) in [
        ("mint burst;", "admission", "100 missing"),
        ("wait(4);", "rotation_ended", "6s remaining"),
    ] {
        std::fs::write(&failed_path, format!("{setup} {rotation}")).unwrap();
        let (failed, complete) = execute(&[
            "batch-script".into(),
            failed_path.to_str().unwrap().into(),
            request.into(),
        ])
        .unwrap();
        assert!(!complete);
        assert_eq!(failed["eligible_runs"], 0);
        assert!(failed["mean_damage"].is_null());
        let diagnostic = &failed["runs"][0]["execution"]["diagnostic"];
        assert_eq!(diagnostic["code"], code);
        assert!(diagnostic["message"].as_str().unwrap().contains(detail));
    }

    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../research/tests/fixtures/source-mean-overflow");
    let victory = fixture.with_extension("nte").to_str().unwrap().to_owned();
    let seeds = fixture.with_extension("json").to_str().unwrap().to_owned();
    let (batch, complete) =
        execute(&["batch-script".into(), victory.clone(), seeds.clone()]).unwrap();
    assert!(!complete);
    assert_eq!(batch["complete"], false);
    assert_eq!(batch["eligible_runs"], 6);
    assert_eq!(batch["runs"].as_array().unwrap().len(), 6);
    assert_eq!(batch["runs"][5]["execution"]["report"]["seed"], 46);
    assert_eq!(batch["mean_damage"], "166/1");
    assert_eq!(batch["mean_dps"], serde_json::Value::Null);
    let (comparison, complete) =
        execute(&["compare-scripts".into(), victory.clone(), victory, seeds]).unwrap();
    assert!(!complete);
    assert_eq!(comparison["mean_damage_delta"]["numerator"], "0");
    assert_eq!(comparison["mean_dps_delta"], serde_json::Value::Null);
    assert_eq!(comparison["pairs"].as_array().unwrap().len(), 6);
}

#[test]
fn cli_searches_legal_equipped_sources_and_resumes_a_saved_trial_prefix() {
    let directory = workspace("search");
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let mut request: serde_json::Value =
        serde_json::from_slice(&std::fs::read(root.join("native-source-search.json")).unwrap())
            .unwrap();
    request["max_new_trials"] = 1.into();
    for candidate in request["candidates"].as_array_mut().unwrap() {
        candidate["source"] = root
            .join(candidate["source"].as_str().unwrap())
            .to_str()
            .unwrap()
            .into();
    }
    let request_path = directory.join("search.json");
    let checkpoint_path = directory.join("checkpoint.json");
    std::fs::write(&request_path, serde_json::to_vec(&request).unwrap()).unwrap();
    let path = request_path.to_str().unwrap();
    let (first, complete) = execute(&["search-scripts".into(), path.into()]).unwrap();
    assert!(!complete);
    assert_eq!(first["checkpoint"]["runs"].as_array().unwrap().len(), 1);
    assert!(first["ranking"].as_array().unwrap().is_empty());
    // Scale the byte budget to a single real trial so the CLI's indentation
    // crosses it without keeping a multi-megabyte fixture in the test suite.
    let compact_len = serde_json::to_vec(&first["checkpoint"]).unwrap().len();
    let mut formatted = Vec::new();
    crate::write_report(&mut formatted, &first["checkpoint"]).unwrap();
    assert!(formatted.len() > compact_len);
    std::fs::write(&checkpoint_path, formatted).unwrap();
    let restored: serde_json::Value =
        crate::checkpoint::read_with_limit(&checkpoint_path, compact_len).unwrap();
    assert_eq!(restored, first["checkpoint"]);
    assert!(
        crate::checkpoint::read_with_limit::<serde_json::Value>(&checkpoint_path, compact_len - 1)
            .is_err()
    );
    request["max_new_trials"] = 64.into();
    std::fs::write(&request_path, serde_json::to_vec(&request).unwrap()).unwrap();
    let (resumed, complete) = execute(&[
        "search-scripts".into(),
        path.into(),
        checkpoint_path.to_str().unwrap().into(),
    ])
    .unwrap();
    assert!(complete, "{}", resumed["candidates"]);
    let (full, complete) = execute(&["search-scripts".into(), path.into()]).unwrap();
    assert!(complete);
    assert_eq!(resumed, full);
    assert_eq!(full["ranking"].as_array().unwrap().len(), 2);
    assert_eq!(
        full["checkpoint"]["runs"][0]["execution"]["report"]["hits_settled"],
        166
    );
    request["experiment"]["seeds"] = serde_json::json!([43, 42]);
    std::fs::write(&request_path, serde_json::to_vec(&request).unwrap()).unwrap();
    assert!(
        execute(&[
            "search-scripts".into(),
            path.into(),
            checkpoint_path.to_str().unwrap().into()
        ])
        .unwrap_err()
        .contains("identity mismatch")
    );
}

#[test]
fn cli_compiles_and_validates_the_same_source_as_the_wasm_frontend() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../presets/studio/s1.nte");
    let args = vec!["compile-script".into(), path.into()];
    assert_eq!(
        parse(&args).unwrap().command,
        CliCommand::CompileScript {
            source: path.into(),
        }
    );
    let (response, valid) = execute(&args).unwrap();
    assert!(valid);
    let source = std::fs::read_to_string(path).unwrap();
    let native = ntesim_content::dsl::source::compile_response(
        &ntesim_content::dsl::compiler::SourceRequest {
            source,
            limits: Default::default(),
        },
    );
    assert!(response == serde_json::to_value(native).unwrap());
    let (inspection, valid) = execute(&["inspect-script".into(), path.into()]).unwrap();
    assert!(valid);
    assert_eq!(inspection["party"], response["party"]);
    assert_eq!(inspection["diagnostics"], serde_json::json!([]));
    let (diagnostics, valid) = execute(&["validate-script".into(), path.into()]).unwrap();
    assert!(valid);
    assert_eq!(diagnostics, serde_json::json!([]));
}

#[test]
fn cli_runs_source_directly_and_exports_the_same_native_trial() {
    for (fixture, hits) in [
        ("live-control", 20),
        ("finance-control", 0),
        ("resource-control", 43),
        ("nanally-reaction-control", 21),
        ("nanally-authority-control", 10),
        ("nanally-normal-control", 28),
        ("nanally-secondary-control", 16),
        ("nanally-burst-control", 212),
        ("nanally-plunge-control", 2),
        ("nanally-heavy-control", 14),
        ("nanally-cycle-control", 80),
        ("nanally-dodge-control", 14),
        ("nanally-full-kit", 275),
    ] {
        let path = format!(
            "{}/../../presets/native/{fixture}.nte",
            env!("CARGO_MANIFEST_DIR")
        );
        let args = vec!["run-script".into(), path.clone()];
        assert_eq!(
            parse(&args).unwrap().command,
            CliCommand::RunScript {
                source: path.clone(),
                stop_after_inputs: None,
                resume: None,
                cancel_file: None
            }
        );
        let (response, complete) = execute(&args).unwrap();
        assert!(complete);
        let source = std::fs::read_to_string(&path).unwrap();
        let native = ntesim_content::simulation::run_source(
            &ntesim_content::dsl::compiler::SourceRequest {
                source,
                limits: Default::default(),
            },
            &Default::default(),
        )
        .unwrap();
        assert!(response == serde_json::to_value(native).unwrap());
        assert_eq!(response["execution"]["report"]["hits_settled"], hits);
    }
}

#[test]
fn cli_runs_a_saved_compile_response_without_internal_scenario_edits() {
    let source_path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../presets/native/live-control.nte"
    );
    let (compiled, valid) = execute(&["compile-script".into(), source_path.into()]).unwrap();
    assert!(valid);
    let directory = workspace("artifact");
    let path = directory.join("compiled.json");
    std::fs::write(&path, serde_json::to_vec(&compiled).unwrap()).unwrap();
    let args = vec!["run-compiled-script".into(), path.to_str().unwrap().into()];
    let (actual, complete) = execute(&args).unwrap();
    let (expected, source_complete) = execute(&["run-script".into(), source_path.into()]).unwrap();
    assert!(complete && source_complete);
    assert!(actual == expected);
}

#[test]
fn cli_source_outcomes_survive_saved_artifacts_and_native_export_replay() {
    let directory = workspace("failure");
    let source_path = directory.join("failure.nte");
    let artifact_path = directory.join("compiled.json");
    for (rotation, completed) in [
        ("mint attack; let n=1/(.actor.energy-.actor.energy);", false),
        ("wait_for_energy(100); mint burst;", false),
        ("wait(21); mint attack;", true),
        ("mint burst;", false),
    ] {
        let source = format!(
            "options duration=20 crit=fixed; # 😀\n\
            mint char lvl=80/80 awakening=0 talent=1 start_energy=0;\
            target hp=100000000 def=0 resist%=0; active mint; {rotation}"
        );
        std::fs::write(&source_path, source).unwrap();
        let path = source_path.to_str().unwrap();
        let (expected, complete) = execute(&["run-script".into(), path.into()]).unwrap();
        assert_eq!(complete, completed);
        let (compiled, valid) = execute(&["compile-script".into(), path.into()]).unwrap();
        assert!(valid);
        std::fs::write(&artifact_path, serde_json::to_vec(&compiled).unwrap()).unwrap();
        let (saved, complete) = execute(&[
            "run-compiled-script".into(),
            artifact_path.to_str().unwrap().into(),
        ])
        .unwrap();
        assert_eq!(complete, completed);
        assert_eq!(saved, expected);
        let execution = &saved["execution"];
        let input = serde_json::to_vec(&execution["request"]).unwrap();
        let replay = crate::reports::game_runner_report(&input).unwrap();
        for (key, value) in execution["report"].as_object().unwrap() {
            assert_eq!(&replay[key], value, "saved export replay {key}: {rotation}");
        }
    }
}

#[test]
fn cli_runs_continuing_raging_flames_source_through_native_aggregation() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/raging-flames-redirect-cycles.nte"
    );
    let (response, complete) = execute(&["run-script".into(), path.into()]).unwrap();
    assert!(complete, "{}", response["execution"]["diagnostic"]);
    let execution = &response["execution"];
    let input = serde_json::to_vec(&execution["request"]).unwrap();
    let aggregate = crate::reports::game_runner_report(&input).unwrap();
    for (key, value) in execution["report"].as_object().unwrap() {
        assert_eq!(&aggregate[key], value, "native aggregation {key}");
    }
    assert_eq!(aggregate["final_actor_states"][0]["spent_energy"], 200);
    assert_eq!(
        aggregate["final_actor_states"][0]["fractional_resources"]["hathor.express_delivery_power"]
            ["current"],
        serde_json::json!("4/1")
    );
}

#[test]
fn cli_flatten_compact_prints_text_and_optionally_exports() {
    let directory = workspace("compact");
    let input = directory.join("team.nte");
    let output = directory.join("rotation.nte");
    let script = "options stop=victory seed=71;
        mint char lvl=80/80 awakening=0 talent=1 start_energy=0;
        target hp=100000000 def=0 resist%=0; active mint; mint attack:2;";
    std::fs::write(&input, script).unwrap();
    let run = |flags: &[&str]| {
        let mut args = vec!["flatten-script".into(), input.to_str().unwrap().into()];
        args.extend(flags.iter().map(|arg| arg.to_string()));
        execute(&args)
    };
    let path = output.to_str().unwrap();
    assert!(run(&[]).is_err());
    assert!(run(&[path, "--round-start=mint"]).is_err());
    assert!(run(&[path, "--compact", "--round-start=missing"]).is_err());
    assert!(!output.exists());
    let (view, complete) = run(&["--compact", "--seed=3"]).unwrap();
    assert!(complete);
    let mut bytes = Vec::new();
    crate::write_report(&mut bytes, &view).unwrap();
    assert_eq!(
        String::from_utf8(bytes).unwrap(),
        "Seed 3 · verified\n\nRotation\n  mint         N2\n"
    );
    assert_eq!(
        run(&[path, "--compact", "--seed=3", "--no-timing-comments"])
            .unwrap()
            .0,
        view
    );
    let exported = std::fs::read_to_string(&output).unwrap();
    assert!(exported.contains("options seed=3") && !exported.contains("# at="));
    assert!(run(&[path, "--compact"]).is_err());

    std::fs::write(&input, script.replace("attack:2", "burst")).unwrap();
    let (failed, complete) = run(&["--compact"]).unwrap();
    assert!(!complete);
    assert!(failed.as_str().unwrap().contains("verified rejection"));
}

#[test]
fn plan_console_outputs_compilable_script_lines() {
    let args = [
        "plan-console",
        "nanally",
        "lostradiance",
        "--recipe",
        "crit",
        "--main",
        "cd",
    ]
    .map(String::from);
    let (plan, ok) = execute(&args).unwrap();
    assert!(ok);
    let mut partial = args.to_vec();
    partial.extend(["--count".to_owned(), "2".to_owned()]);
    let (two, ok) = execute(&partial).unwrap();
    assert!(ok);
    assert_eq!(
        two["add_cartridge"],
        "nanally add cartridge=lostradiance count=2;"
    );
    assert_eq!(two["required_shapes"].as_array().unwrap().len(), 2);
    assert_eq!(plan["stats"]["useful_lines"], 19);
    assert_eq!(
        plan["stats"]["add_stats"],
        "nanally add stats atk=420 cd%=1.2 cr%=0.6 dmg%=0.1 hp=5600;"
    );
    let source = format!(
        "options duration=10;
         nanally char lvl=80/80 awakening=[] talent=8;
         nanally add weapon=fork_tigertally refine=1 lvl=80/80;
         {} {}
         target hp=1000000 lvl=80 resist%=0.2; active nanally; nanally attack;",
        plan["add_cartridge"].as_str().unwrap(),
        plan["stats"]["add_stats"].as_str().unwrap()
    );
    let temp = workspace("console");
    let file = temp.0.join("plan.nte");
    std::fs::write(&file, source).unwrap();
    let (diagnostics, valid) =
        execute(&["validate-script".into(), file.display().to_string()]).unwrap();
    assert!(valid, "{diagnostics}");
}
