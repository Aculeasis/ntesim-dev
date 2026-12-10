use std::{io, path::Path, process::Command};

#[test]
fn unwritable_output_returns_error_without_panicking() {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../presets/studio/s1.nte");
    for valid_command in [true, false] {
        let mut command = Command::new(env!("CARGO_BIN_EXE_ntesim"));
        if valid_command {
            command.arg("inspect-script").arg(&script);
        }
        // Close the reader before spawning the child so both writes fail even
        // if the child runs to completion before its parent is scheduled again.
        let (reader, writer) = io::pipe().expect("create output pipe");
        drop(reader);
        let status = command
            .stdout(writer.try_clone().expect("clone output pipe"))
            .stderr(writer)
            .status()
            .expect("run ntesim CLI");
        assert_eq!(status.code(), Some(1), "valid command: {valid_command}");
    }
}
