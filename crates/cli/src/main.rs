mod checkpoint;
mod clap_app;
mod commands;
mod profiling;
mod report_context;
mod reports;

use clap_app::build_cli;
use commands::execute;
use serde_json::Value;
use std::{
    io::{self, Write},
    process::ExitCode,
};

fn write_report(writer: &mut impl Write, value: &Value) -> io::Result<()> {
    serde_json::to_writer_pretty(&mut *writer, value)?;
    writer.write_all(b"\n")
}

fn main() -> ExitCode {
    let matches = match build_cli().try_get_matches() {
        Ok(matches) => matches,
        Err(error) => {
            let _ = error.print();
            return if error.use_stderr() {
                ExitCode::from(1)
            } else {
                ExitCode::SUCCESS
            };
        }
    };
    let profile = match profiling::Profile::start(&matches) {
        Ok(profile) => profile,
        Err(error) => {
            let _ = writeln!(io::stderr().lock(), "{error}");
            return ExitCode::from(1);
        }
    };
    match execute(&matches) {
        Ok((value, valid)) => {
            if let Some(profile) = profile
                && let Err(error) = profile.finish(&value, valid)
            {
                let _ = writeln!(io::stderr().lock(), "profiling failed: {error}");
                return ExitCode::from(1);
            }
            if let Err(error) = write_report(&mut io::stdout().lock(), &value) {
                let _ = writeln!(io::stderr().lock(), "failed to write JSON report: {error}");
                return ExitCode::from(1);
            }
            if valid {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(2)
            }
        }
        Err(error) => {
            let _ = writeln!(io::stderr().lock(), "{error}");
            ExitCode::from(1)
        }
    }
}

#[cfg(test)]
mod tests;
