mod source;

use serde_json::json;
use std::io::{self, Write};

fn parse(args: &[String]) -> Result<crate::commands::Cli, String> {
    use clap::Parser;

    crate::commands::Cli::try_parse_from(
        std::iter::once("ntesim").chain(args.iter().map(String::as_str)),
    )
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
fn typed_parser_recognizes_structured_commands() {
    use crate::commands::CliCommand;

    let args = vec!["run-game".into(), "scenario.json".into()];
    assert_eq!(
        parse(&args).unwrap().command,
        CliCommand::RunGame {
            input: "scenario.json".into()
        }
    );
    assert!(parse(&["audit".into()]).is_err());
}
