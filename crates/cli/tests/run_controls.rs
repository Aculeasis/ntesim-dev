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
    for count in ["invalid", "-1", "18446744073709551616"] {
        let error = cli(&["run-script", SOURCE, "--stop-after-inputs", count], 1);
        assert!(error.contains("unsigned integer"));
        let joined = format!("--stop-after-inputs={count}");
        assert_eq!(cli(&["run-script", SOURCE, &joined], 1), error);
    }
    for option in ["--stop-after-inputs", "--cancel-file", "--resume"] {
        let joined = format!("{option}=1");
        let error = cli(&["run-script", SOURCE, option, "1", option, "1"], 1);
        assert!(error.contains(option));
        assert_eq!(cli(&["run-script", SOURCE, &joined, &joined], 1), error);
    }
}

#[test]
fn help_and_version_use_stdout_and_missing_commands_show_usage_on_stderr() {
    let help = cli(&["--help"], 0);
    let usage = cli(&[], 1);
    for command in [
        "run-game-program",
        "run-synthetic",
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
fn retired_manual_preview_commands_are_not_advertised_or_executed() {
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
    ] {
        assert!(!help.contains(command));
        assert!(cli(&[command], 1).contains("unrecognized subcommand"));
    }
    for command in [
        "compositions",
        "recommended-gear",
        "verify-tabular",
        "batch-game-built",
    ] {
        assert!(help.contains(command));
        assert!(cli(&[command, "--help"], 0).contains("Usage:"));
    }
}
