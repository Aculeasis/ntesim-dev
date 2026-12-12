# Design

## Context

The failures observed on `49f1a8b` were reproduced on `916b3ee` before implementation.

Use `python tools/cargo.py run -p ntesim-cli --locked --offline -- run-script presets/native/live-control.nte` with each option separately. `--stop-after-inputs 1` stops after one input with 80 damage and exit 2. `--stop-after-inputs=1` returns the full 1,848 and exit 0. `--cancel-file=README.md` ignores an existing signal, and `--resume=cache/nonexistent-token.json` can start fresh. Ensure the test path is absent.

## Goals / Non-Goals

Retain the public command surface, profile output safeguards, lifecycle JSON, checkpoint identity, interrupt precedence and existing exit codes. Leave WASM and engine logic alone.

## Decisions

The previous parser searched raw argv for each value returned by clap. A joined option has no separate value token, so the lookup silently dropped controls. Keep the root `ArgMatches` alive through profile setup and dispatch. Borrow required and optional values from its subcommand matches. The existing source controller still validates unsigned counts, reads checkpoints and applies cancellation at input boundaries. Clap passes negative counts to that same validation in either spelling.

Use clap's generated help, version and error output from `clap_app.rs`. Map informational output to exit 0 and parse failures to exit 1. Start profiling with create-new semantics only after clap accepts the command. Removing the separate usage list keeps `run-game-program` and the source controls discoverable.

## Risks / Trade-offs

Parser consumers include tests and profiling → check direct parse and process-level execution, both argument forms, values containing equals, invalid counts, missing files, duplicate flags, help and synthetic seed parsing. Allow generated usage wording to change while preserving valid output and stream selection.

## Migration Plan

Land the focused change and its checks together. Revert that unit if the acceptance comparison fails. No data migration or compatibility path is required.

Use repository fixtures and the reproducible inputs described here. No game client access, gameplay sessions, video or manual calibration.
