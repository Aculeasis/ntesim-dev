use serde_json::Value;
use std::{fs, path::Path, process::Command};

fn cli(args: &[&str], code: i32) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_ntesim"))
        .args(args)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(code), "{args:?}");
    let (message, unused) = if code == 1 {
        (output.stderr, output.stdout)
    } else {
        (output.stdout, output.stderr)
    };
    assert!(unused.is_empty(), "{args:?}");
    String::from_utf8(message).unwrap()
}

const SOURCE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../presets/native/live-control.nte"
);

#[test]
fn run_controls_preserve_exit_status_and_profile_output() {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../cache/source-profile-cli")
        .join(std::process::id().to_string());
    fs::create_dir_all(&directory).unwrap();
    let output = directory.join(format!(
        "stop={}.json",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let path = output.to_str().unwrap();
    assert!(cli(&["--profile", path, "run-script", "--help"], 0).contains("--resume"));
    assert!(!output.exists());
    let separate = cli(
        &[
            "--profile",
            path,
            "run-script",
            SOURCE,
            "--stop-after-inputs",
            "1",
        ],
        2,
    );
    let report: Value = serde_json::from_str(&separate).unwrap();
    assert_eq!(report["execution"]["report"]["total_damage_exact"], "80/1");
    assert_eq!(report["checkpoint"]["completed_inputs"], 1);
    let bytes = fs::read(&output).unwrap();
    let metrics: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(metrics["operation_success"], false);
    assert_eq!(metrics["serialized_report_bytes"], separate.len());
    let joined = [
        "run-script",
        SOURCE,
        "--stop-after-inputs=1",
        &format!("--profile={path}"),
    ];
    assert!(cli(&joined, 1).contains(path));
    assert_eq!(fs::read(&output).unwrap(), bytes);
    fs::remove_file(&output).unwrap();
    assert_eq!(cli(&joined, 2), separate);
    let cancel = format!("--cancel-file={path}");
    let initial = cli(&["run-script", SOURCE, "--cancel-file", path], 2);
    assert_eq!(cli(&["run-script", SOURCE, &cancel], 2), initial);
    let initial: Value = serde_json::from_str(&initial).unwrap();
    assert_eq!(initial["checkpoint"]["completed_inputs"], 0);

    fs::remove_file(&output).unwrap();
    let missing = cli(&["run-script", SOURCE, "--resume", path], 1);
    assert!(missing.contains(path));
    let resume = format!("--resume={path}");
    assert_eq!(cli(&["run-script", SOURCE, &resume], 1), missing);

    fs::write(&output, report["checkpoint"].to_string()).unwrap();
    let continued = cli(&["run-script", SOURCE, "--resume", path], 0);
    assert_eq!(cli(&["run-script", SOURCE, &resume], 0), continued);
    fs::remove_file(&output).unwrap();
}

#[test]
fn invalid_counts_and_duplicate_controls_are_errors_in_both_forms() {
    for count in ["invalid", "-1", "-0", "18446744073709551616"] {
        let error = cli(&["run-script", SOURCE, "--stop-after-inputs", count], 1);
        assert_eq!(error, "stop-after-inputs must be an unsigned integer\n");
        let joined = format!("--stop-after-inputs={count}");
        assert_eq!(cli(&["run-script", SOURCE, &joined], 1), error);
        // Unsigned validation still precedes file access, rather than becoming a
        // different clap error or silently reaching source execution.
        assert_eq!(cli(&["run-script", "", &joined], 1), error);
    }
    for option in ["--stop-after-inputs", "--cancel-file", "--resume"] {
        let joined = format!("{option}=1");
        let error = cli(&["run-script", SOURCE, option, "1", option, "1"], 1);
        assert!(error.contains(option));
        assert_eq!(cli(&["run-script", SOURCE, &joined, &joined], 1), error);
    }
}

#[test]
fn zero_stops_before_execution_and_positive_signed_counts_retain_the_same_prefix() {
    let initial = cli(&["run-script", SOURCE, "--stop-after-inputs", "0"], 2);
    assert_eq!(
        cli(&["run-script", SOURCE, "--stop-after-inputs=0"], 2),
        initial
    );
    let report: Value = serde_json::from_str(&initial).unwrap();
    assert_eq!(report["checkpoint"]["completed_inputs"], 0);
    assert_eq!(report["execution"]["occurrences"], serde_json::json!([]));
    assert_eq!(report["execution"]["report"]["total_damage_exact"], "0/1");
    assert_eq!(report["execution"]["report"]["execution_completed"], false);

    let prefix = cli(&["run-script", SOURCE, "--stop-after-inputs=1"], 2);
    for controls in [
        vec!["--stop-after-inputs", "+1"],
        vec!["--stop-after-inputs=+1"],
    ] {
        assert_eq!(
            cli(&[&["run-script", SOURCE][..], &controls].concat(), 2),
            prefix
        );
    }
}

#[test]
fn retained_command_positionals_preserve_order_and_arity() {
    for (command, required, optional) in [
        ("project-studio-actor", "request", ""),
        ("project-studio-actors", "requests", ""),
        ("character-stats", "request", ""),
        ("weapon-stats", "request", ""),
        ("weapon-passive-values", "request", ""),
        ("damage-values", "request", ""),
        ("build-stats", "request", ""),
        ("team-stats", "request", ""),
        ("combat-stats", "request", ""),
        ("lifecycle-stats", "request", ""),
        ("dispatch-stats", "request", ""),
        ("timing-stats", "request", ""),
        ("reaction-stats", "request", ""),
        ("execution-stats", "request", ""),
        ("export-script", "source output", ""),
        ("replay-script", "input", ""),
        ("batch-script", "source request", ""),
        ("search-scripts", "request", "checkpoint"),
        ("compare-scripts", "baseline candidate request", ""),
        ("inspect-script", "source", ""),
        ("compile-script", "source", ""),
        ("run-script", "source", ""),
        ("run-compiled-script", "input", ""),
        ("validate-script", "source", ""),
        ("run-game", "scenario", ""),
        ("run-game-program", "program", ""),
        ("run-game-suite", "scenarios", ""),
        ("run-game-built", "request", ""),
    ] {
        let positions: Vec<_> = required.split_whitespace().collect();
        let mut usage = positions
            .iter()
            .map(|name| format!("<{name}>"))
            .collect::<Vec<_>>()
            .join(" ");
        if !optional.is_empty() {
            usage.push_str(&format!(" [{optional}]"));
        }
        let help = cli(&[command, "--help"], 0);
        assert!(help.contains(&usage), "{command}: {help}");
        let missing = cli(&[command], 1);
        assert!(
            missing.contains("required arguments"),
            "{command}: {missing}"
        );
        assert!(missing.contains(&usage), "{command}: {missing}");
        let paths: Vec<_> = (0..positions.len() + usize::from(!optional.is_empty()))
            .map(|i| {
                format!(
                    "cache/cli-missing-input-{}-{i}/request.json",
                    std::process::id()
                )
            })
            .collect();
        let mut args = vec![command];
        args.extend(paths.iter().map(String::as_str));
        // Complete positional arguments reach the native file adapter.
        let error = cli(&args, 1);
        assert!(error.contains("os error"), "{command}: {error}");
        assert!(!error.contains("Usage:"), "{command}: {error}");
        args.push("unexpected-extra-position");
        assert!(cli(&args, 1).contains("unexpected argument"));
    }
}

#[test]
fn help_and_version_use_stdout_and_missing_commands_show_usage_on_stderr() {
    let help = cli(&["--help"], 0);
    let usage = cli(&[], 1);
    for command in [
        "run-game-program",
        "run-script",
        "batch-script",
        "compare-scripts",
        "search-scripts",
    ] {
        assert!(help.contains(command));
        assert!(usage.contains(command));
    }
    assert!(cli(&["search-scripts", "-h"], 0).contains("<request> [checkpoint]"));
    assert!(cli(&["run-game-program", "--help"], 0).contains("<program>"));
    let controls = cli(&["run-script", "--help"], 0);
    for option in [
        "--stop-after-inputs",
        "--resume",
        "--cancel-file",
        "--profile",
    ] {
        assert!(controls.contains(option));
    }
    assert_eq!(
        cli(&["--version"], 0).trim(),
        concat!("ntesim ", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn retired_commands_are_not_advertised_or_executed() {
    let help = cli(&["--help"], 0);
    for command in [
        "published-variants",
        "built-variants",
        "profile-audit",
        "search-builds",
        "acceptance-spec",
        "pilot",
        "acceptance-run",
        "validate-finalist",
        "run-synthetic",
        "run-rotation-synthetic",
        "batch-rotation-synthetic",
        "compare-rotation-synthetic",
        "search-rotation-synthetic",
        "check-cycles-synthetic",
        "batch-game",
        "batch-game-built",
        "compositions",
        "verify-tabular",
    ] {
        assert!(!help.contains(command));
        assert!(cli(&[command], 1).contains("unrecognized subcommand"));
    }
    for command in [
        "recommended-gear",
        "studio-build-catalog",
        "batch-script",
        "run-game-built",
    ] {
        assert!(help.contains(command));
        assert!(cli(&[command, "--help"], 0).contains("Usage:"));
    }
}
