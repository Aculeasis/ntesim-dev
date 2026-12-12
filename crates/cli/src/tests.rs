mod source;

use serde_json::json;
use std::io::{self, Write};

fn matches(args: &[String]) -> Result<clap::ArgMatches, String> {
    crate::build_cli()
        .try_get_matches_from(std::iter::once("ntesim").chain(args.iter().map(String::as_str)))
        .map_err(|error| error.to_string())
}

#[test]
fn json_report_write_returns_broken_pipe() {
    struct ClosedPipe;

    impl Write for ClosedPipe {
        fn write(&mut self, _buffer: &[u8]) -> io::Result<usize> {
            Err(io::Error::new(io::ErrorKind::BrokenPipe, "closed"))
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    let error = crate::write_report(&mut ClosedPipe, &json!({"report": true})).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::BrokenPipe);
}

#[test]
fn json_report_write_preserves_pretty_json_and_trailing_newline() {
    let mut output = Vec::new();
    crate::write_report(&mut output, &json!({"report": true})).unwrap();
    assert_eq!(output, b"{\n  \"report\": true\n}\n");
}

#[test]
fn parse_command_recognizes_structured_commands() {
    use crate::commands::{CliCommand, parse_command};

    let args = vec!["run-game".into(), "scenario.json".into()];
    assert_eq!(
        parse_command(&matches(&args).unwrap()).unwrap(),
        CliCommand::RunGame {
            input: "scenario.json"
        }
    );
    assert!(matches(&["audit".into()]).is_err());
    assert!(
        crate::reports::composition_enumeration_report(Some(std::path::Path::new(
            "missing-research-input.csv"
        )))
        .unwrap_err()
        .contains("missing-research-input.csv")
    );

    for seed in [vec!["--seed", "42"], vec!["--seed=42"]] {
        let mut args = vec![
            "run-rotation-synthetic".into(),
            "fixture.json".into(),
            "rot.nte".into(),
        ];
        args.extend(seed.into_iter().map(String::from));
        assert_eq!(
            parse_command(&matches(&args).unwrap()).unwrap(),
            CliCommand::RunRotationSynthetic {
                input: "fixture.json",
                rotation: "rot.nte",
                seed: Some(42),
            }
        );
    }
    let invalid = matches(&[
        "run-rotation-synthetic".into(),
        "fixture.json".into(),
        "rot.nte".into(),
        "--seed=bad".into(),
    ])
    .unwrap();
    assert!(parse_command(&invalid).unwrap_err().contains("seed"));
}
