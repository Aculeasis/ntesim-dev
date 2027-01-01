# CLI and verification

Run from the checkout root after [setup](../README.md#getting-started). Build `target/debug/ntesim` (`ntesim.exe` on Windows) with `python tools/cargo.py build -p ntesim-cli --locked`. Keep `target/` at its default location. `--offline` requires cached dependencies and the pinned compiler.

## Current CLI examples

```sh
target/debug/ntesim inspect-script presets/studio/s1.nte
target/debug/ntesim validate-script presets/native/live-control.nte
target/debug/ntesim run-script presets/native/live-control.nte
target/debug/ntesim compile-script presets/native/live-control.nte > target/program.json
target/debug/ntesim run-compiled-script target/program.json
```

[Inspection](../openspec/specs/script-inspection/reference.md) returns the ordered party, static stats and initial resources without running the rotation. Validation returns diagnostics. Pass the entire successful UTF-8 compile response to `run-compiled-script`. See [native examples](../presets/native/README.md) and [calibration](NATIVE_BASELINES.md).

The CLI writes JSON to stdout by default. Exit 0 means the command succeeded, 2 preserves a failed or incomplete result, and 1 signals an input, engine or I/O error. Check report quality separately. See `--help` and [command definitions](../crates/cli/src/commands/definition.rs).

### Console planning

Use character and cartridge slugs from a script. By default the planner fits the four
[required shapes](../presets/studio/teams.md#four-piece-module-requirements),
maximizes specialization across the whole board, then prefers more Type II modules.
Use `--count 2` to compare all pairs of distinct required shapes from the same
cartridge. The selected pair appears in `required_shapes`.

```sh
target/debug/ntesim plan-console haniel shadowcreed
target/debug/ntesim plan-console haniel shadowcreed --count 2
target/debug/ntesim plan-console nanally lostradiance --recipe crit --main cd
```

In `grid`, each letter identifies one piece in `modules` and `#` marks a
blocked cell. The first example gives Haniel three II, two III and two IV
modules. Her two III modules add 20% ATK. Copy `add_cartridge` and
`stats.add_stats` into the build in place of its previous console lines.
Decimal strings use [DSL units](NTE_DSL.md#additional-stats). The simulator
applies set effects separately. Run `validate-script` on the complete build
after replacing the lines. The planner only sees the console. If validation flags excess
CRIT Rate, reallocate CRIT Rate lines, change the cartridge main or
[run in relaxed mode](NTE_DSL.md#when-an-input-fails).

- With no flags the report includes level-20 orange module mains and
  specialization only. See [planning assumptions](mechanics/shared/equipment-builds.md#planning-a-console).
- `--main` adds a level-20 orange cartridge main. Use `cr`, `cd`, `atk`, `hp`,
  `def`, `ci`, `bi`, `heal`, `mental` or an elemental bonus key without the
  percent sign. `mental` adds Mental damage and `psyche` adds Psyche damage.
- `--recipe` adds [comparison substats](../presets/studio/teams.md#console-substats)
  from `crit`, `support`, `ci`, `bi` or `hp-bi`. The S cartridge gets three
  useful lines. Each module gets both recipe stats at its size's roll values.
  `stats.useful_lines` reports `3 + 2 × module count` with no overall cap.

### Cancellation and resume

```sh
target/debug/ntesim run-script examples/mint-native-cycles.nte --stop-after-inputs 13 > target/prefix.json
python -c "import json,pathlib; p=pathlib.Path('target'); (p/'token.json').write_text(json.dumps(json.loads((p/'prefix.json').read_bytes())['checkpoint']))"
target/debug/ntesim run-script examples/mint-native-cycles.nte --resume target/token.json
```

The first command intentionally exits 2 on cancellation. Controlled runs return `{execution, checkpoint}`. Save only `checkpoint` (4 KiB input limit). `--stop-after-inputs N` counts additional complete inputs, including zero for an immediate stop. Alternatively create the file named by `--cancel-file PATH` and remove it before resuming.

[Native cancellation](../crates/cli/src/commands/dispatch/source_control.rs) checks after initialization, between complete inputs and before the final drain. An implicit switch and action count together. A long wait, control evaluation, drain or prefix reconstruction can delay cancellation. Admission failures, exhausted limits and completed trials have no resume token.

Resume requires identical source bytes, seed, compiled inputs, limits and engine/content identity. It replays and verifies the prefix to restore pending events, clocks, RNG, scopes and counters. Moving files is safe. Repeated short stops can take quadratic work. [Studio Stop](WEB_ARCHITECTURE.md#run-and-resume) retains whole trials.

### Batches and comparisons

```sh
target/debug/ntesim batch-script examples/mint-native-cycles-r1.nte examples/native-source-experiment.json
target/debug/ntesim compare-scripts examples/mint-native-cycles-r1.nte examples/mint-native-cycles.nte examples/native-source-experiment.json
```

Each explicit seed starts fresh. Comparisons pair equal seeds and require common targets, stop, incoming damage, initial party resources and critical policy. The baseline runs first. The candidate receives the remaining event and receipt budgets after deducting events charged and receipt bytes retained by the baseline. Reserve each trial's event allowance before starting it.

Mean DPS averages exact per-trial rates over actual relative combat time. Failed, ineligible or unretained trials withhold both means. Overflow of a `u128` rational nulls only the affected mean or delta. Inspect `halt_diagnostic` and retained runs on exit 2. Deltas are candidate minus baseline, with signed fraction terms encoded as decimal strings.

### Export and replay

```sh
target/debug/ntesim export-script examples/mint-native-cycles-r1.nte target/mint-report
target/debug/ntesim replay-script target/mint-report/report.json
```

Use a new directory. Export writes `report.json`, `manifest.json` and [seven CSV tables](../crates/content/src/simulation/export/csv.rs) covering packets, contributions, state, healing, energy, input time and builds. Preserve exact integer terms and quoted JSON cells. Source is limited to 4 MiB and replay JSON to 64 MiB.

A compile failure creates no directory. Partial exports exit 2. Replay verifies identities, the full source rerun and native replay. Exit 0 means the saved outcome reconciled, even for an incomplete trial. Inspect `success` and `execution_completed`.

### Concrete rotation scripts

```sh
target/debug/ntesim flatten-script presets/native/live-control.nte cache/live-control-linear.nte --seed 42
target/debug/ntesim run-script cache/live-control-linear.nte
```

`flatten-script SOURCE OUTPUT [--seed SEED] [--no-timing-comments]` exports one concrete rotation without variables, branches or loops. Omission uses the authored seed; `--no-timing-comments` omits per-input time/source comments.

The output is verified by a same-engine rerun matching commands, timing, RNG, final state and termination. Existing files are refused; both scripts are limited to 4 MiB. Verified admission failures exit 2; other failed/incomplete runs or mismatches create no output.

Use `--compact` to print the verified rotation as plain text. Omit the output
path for a preview or supply it to also save the standalone script.

```sh
target/debug/ntesim flatten-script presets/studio/shinku-elyms.nte --compact --round-start elyms
```

Each row covers one character visit. `N3` means three Normal presses,
`E` a Skill and `Q` an Ultimate. `(E N)×4` repeats the pair four times.
Parameters and waits remain visible. A `.time` marker preserves ordinary
action completion before the next input. Use `.time;` at that point when
copying the rotation into a script. A delay before `swap` applies to the
switch and can come from timing alignment during export.

By default the first switch that recurs at the same source location starts
each round. Earlier inputs form the opening. With no repeated switch the
view shows a single rotation. Use `--round-start ACTOR` to start a round on
every switch to that character. The last round can end mid-sequence.

### Search and checkpoints

`target/debug/ntesim search-scripts examples/native-source-search.json` ranks 1–64 authored candidates by `mean_damage` or `mean_dps`, minimizing or maximizing. Paths are relative to the request. Ties keep authored order. Only candidates eligible on every seed rank. `complete` means all trials ran. `success` also requires every candidate to qualify.

`max_new_trials` (1–64,000) pauses between trials. Save the returned `checkpoint` as UTF-8 JSON and run `search-scripts REQUEST.json CHECKPOINT.json`. Only `max_new_trials` may change. Resume verifies the ordered prefix, inputs, builds, engine and cumulative budgets. Pauses, budget stops and rejected candidates exit 2.

Historical manual-preview commands (`published-variants`, `built-variants`, `profile-audit`, `search-builds`, `acceptance-spec`, `pilot`, `acceptance-run` and `validate-finalist`) are retired. Author explicit builds and rotations in `.nte`, inspect them with `inspect-script`, and use source batches, comparisons and search instead. No preview defaults or optimized builds are inferred.

The source search checkpoint file can retain the CLI's indentation. The reader allows 65 MiB excluding JSON whitespace outside strings and 260 MiB on disk. The separate `max_receipt_bytes` budget still applies.

### Structured research examples

Prefix each command with `target/debug/ntesim`.

| Command and request | Interface |
| --- | --- |
| `lifecycle-stats examples/lifecycle-scenario.json` | [Actor lifecycle](mechanics/shared/actor-lifecycle.md) |
| `dispatch-stats examples/dispatch-scenario.json` | [Callback dispatch](mechanics/shared/buffs-and-callbacks.md) |
| `timing-stats examples/timing-scenario.json` | [Clocks and timing](mechanics/shared/clocks-and-action-timing.md) |
| `reaction-stats examples/reaction-scenario.json` | [Synthetic reaction harness](mechanics/shared/reaction-and-break-harness.md) |
| `execution-stats examples/execution-scenario.json` | [Execution safety](../openspec/specs/execution-safety/reference.md) |
| `team-stats examples/team-loadout.json` | [Team loadout](mechanics/shared/team-loadouts.md) |
| `weapon-stats examples/weapon-constants.json` | [Weapon progression](mechanics/shared/weapon-progression.md) |
| `damage-values examples/mint-skill-values.json` | [Scalar damage projection](mechanics/shared/native-damage-values.md) |

`run-game-suite` accepts 1–512 independent requests (16 MiB), returns ordered reports and identifies invalid requests by index. `project-studio-actors` accepts 1–512 requests (4 MiB). For a [live program](../openspec/specs/combat-execution/reference.md) use `run-game-program PROGRAM.json`.

`recommended-gear` retains the explicit recommendation dataset without inferring executable rotations. Synthetic fixture/timeline commands, `batch-game`, `batch-game-built`, `compositions` and `verify-tabular` are retired. Use authored-source batches and comparisons; independent formula checks live in the owning Rust tests.

## Agent checkpoints

```sh
python tools/checkpoint.py plan
python tools/checkpoint.py run
python tools/checkpoint.py verify
```

`plan` shows selection. `run` reuses successful checks by command, dependencies, environment and artifacts, including each Rust package's upstream dependencies. Static and privacy checks run fresh. A receipt requires unchanged inputs and HEAD. `verify` rejects stale receipts and partial staging. Install the optional hook with `python tools/checkpoint.py install-hook`.

- `run --wasm-smoke` includes the WASM and Worker API smoke check.
- `run --full` selects the full suite. Add `--fresh` to disable reuse.
- `run --extra-checks cache/checkpoint/extra-checks.json` accepts argument arrays such as `[["node","tools/web.mjs","verify-trials","--browser"]]` without shell expansion.
- Inspect `cache/checkpoint/timings.json` for durations, exits and reuse. Fix failures with [focused checks](DEVELOPMENT.md#choosing-checks), then rerun. Keep reusable successes, receipts and diagnostics through commit.

Checkpoint passes all pending Rust packages to one Cargo test command. After a successful run it saves each package's result if its inputs stayed unchanged. A failed group leaves every pending package due for retry.

### Rust development storage

The development profile keeps incremental compilation and source locations for backtraces. For a debugger session that needs local variables, set `CARGO_PROFILE_DEV_DEBUG=full` for that invocation. This creates a separate build variant.

When checkpoint plans a native CLI build, it compares Cargo manifests, the lockfile, toolchain pin and project Cargo configuration with the baseline in `target/.ntesim-dev.json`. The first run records the baseline. If the configuration differs and the baseline is at least seven days old, checkpoint runs the following command before the Rust checks. You can also run it manually.

```sh
python tools/cargo.py clean --workspace --profile dev --locked --offline
```

Cargo removes development artifacts for workspace members, including current variants and the CLI. Release, browser and research outputs remain in place. Checkpoint rebuilds the CLI when validation succeeds. After manual cleanup, use the [native build command](../README.md#native-cli). Automatic cleanup skips linked output directories. A failed cleanup stops checkpoint and leaves the baseline unchanged for retry.

## Native checks

```sh
python tools/cargo.py test --workspace --locked --offline
python tools/cargo.py fmt --all -- --check
python tools/cargo.py clippy --workspace --all-targets --locked --offline -- -D warnings
python tools/check.py -- python tools/python_tests.py
```

Use `--verbose` or `cache/tool-logs/` for full output. The Python runner isolates files and accepts `--pattern test_agent_checkpoint.py`. `python tools/ntetool.py verify --list` lists maintained verifiers; select by name or `--filter REGEX`. Selected verifiers run serially and an empty execution fails. Kit and weapon checks run through Rust tests, not verifier categories or owner-specific aliases.

## Browser and WASM

After [Studio setup](../README.md#local-studio), rebuild both artifacts for integration tests.

```sh
python tools/cargo.py build -p ntesim-cli --locked --offline
python tools/cargo.py build -p ntesim-wasm --release --target wasm32-unknown-unknown --locked --offline
node tools/web.mjs check
node tools/web.mjs format-check
node tools/web.mjs test
```

Cargo generates bindings under `target/wasm-bindgen/`. Vite bundles these into `target/web/`. Select files with `node tools/web.mjs test tests/wasm_contract.test.mjs`. Offline tests trigger a production build. Set `NTESIM_TEST_LOOPBACK=1` to test URL loading over local HTTP. The default uses in-process Fetch. Override the overall timeout with `NTESIM_TEST_TIMEOUT_MS`.

The [parity check](../openspec/specs/wasm-transport/reference.md) compares complete retained source and structured game reports without generated research-batch inputs. Keep S3/S5 source bytes and line endings intact for UTF-16 locations.

```sh
python tools/check.py -- python tools/verify_wasm_parity.py --output cache/verification/wasm-parity.json
node tools/web.mjs build
python -m http.server 5174 --bind 127.0.0.1 --directory target/web
```

See [Worker calibration](BROWSER_CALIBRATION.md), [browser checks](BROWSER_PERFORMANCE.md), [CLI profiling](NATIVE_PERFORMANCE.md), [throughput](THROUGHPUT.md) and [release requirements](../openspec/specs/distribution/spec.md).
