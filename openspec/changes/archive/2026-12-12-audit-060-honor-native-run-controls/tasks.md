# Tasks

## 1. Control value ownership

- [x] 1.1 Reproduce the three option pairs in `design.md`. Extend `cli_cooperative_cancel_retains_prefix_and_resumes_from_relocated_checkpoint` in `crates/cli/src/tests/source.rs` to compare stopped input, signal before input zero, resumed prefix and exit status, including a path containing an equals sign.
- [x] 1.2 Read controls from a single clap parse across profile selection and dispatch. Remove the raw argv value lookup. Verify missing resume files fail with exit 1, invalid counts and duplicate options reject identically and the equals-form stop yields 80 damage and exit 2.

## 2. Command help and integration

- [x] 2.1 Derive usage from the live command definitions. Remove the stale usage list and check help, version, run-game-program and run-script controls against `docs/RUNBOOK.md`. Document equivalent spellings there.
- [x] 2.2 Run `python tools/cargo.py test -p ntesim-cli --locked --offline`. Confirm profile create-new protection, synthetic seeds, relocated continuation and standard output and error routing survive the parse change.

## 3. Integration

- [x] 3.1 Review the stable diff and run `python tools/openspec.py validate audit-060-honor-native-run-controls --strict --no-interactive` and `python tools/checkpoint.py run` serially. Resolve failures and rerun affected checks before delivery.

## Workflow follow-up

- After implementation and checks pass, run `python tools/openspec.py archive audit-060-honor-native-run-controls --yes` and check the synchronized requirements.
- Review the archived diff, run `python tools/openspec.py validate --archived --strict --no-interactive --concurrency 4` and repeat `python tools/checkpoint.py run` on the final tree.

## Verification notes

- On `916b3ee` all three joined options ran to completion with exit 0. The separate forms stopped at one input (80 damage, exit 2), cancelled at zero (exit 2) or rejected the missing checkpoint (exit 1).
- Compared both spellings through the native binary, including a relocated checkpoint, an existing signal on resume and zero or one additional input. Within one build the paired outputs were byte-identical. Across builds only the engine source hash and the checkpoint input hash changed. The prefix digest and execution details matched.
- CLI tests cover profile output protection, invalid counts, duplicate controls, synthetic seeds, generated help, version and process streams. This change touches the CLI only. No engine, WASM or performance comparison is needed.
