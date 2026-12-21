mod checkpoint;
mod commands;
mod profiling;
mod report_context;
mod reports;

use clap::Parser;
use commands::{Cli, execute};
use serde_json::Value;
use std::{
    io::{self, Write},
    process::ExitCode,
};

fn write_report(writer: &mut impl Write, value: &Value) -> io::Result<()> {
    // Compact rotation reports are already formatted for the terminal.
    if let Value::String(text) = value {
        return writer.write_all(text.as_bytes());
    }
    serde_json::to_writer_pretty(&mut *writer, value)?;
    writer.write_all(b"\n")
}

fn main() -> ExitCode {
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(error) => {
            let _ = error.print();
            return if error.use_stderr() {
                ExitCode::from(1)
            } else {
                ExitCode::SUCCESS
            };
        }
    };
    let profile = match profiling::Profile::start(cli.profile.as_deref()) {
        Ok(profile) => profile,
        Err(error) => {
            let _ = writeln!(io::stderr().lock(), "{error}");
            return ExitCode::from(1);
        }
    };
    match execute(&cli.command) {
        Ok((value, valid)) => {
            if let Some(profile) = profile
                && let Err(error) = profile.finish(&value, valid)
            {
                let _ = writeln!(io::stderr().lock(), "profiling failed: {error}");
                return ExitCode::from(1);
            }
            if let Err(error) = write_report(&mut io::stdout().lock(), &value) {
                let _ = writeln!(io::stderr().lock(), "failed to write report: {error}");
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
