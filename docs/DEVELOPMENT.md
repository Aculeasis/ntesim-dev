# Development

Start with [setup](../README.md#getting-started). Use [the runbook](RUNBOOK.md) for CLI commands, integration checks and checkpoint options. Ordinary checks require no game client or private configuration.

## Choosing a workflow

Resume a selected change first. Otherwise choose by the scope of the decision, even for a one-line fix. Use the full workflow whenever its conditions apply.

| What changes? | Workflow | Example |
| --- | --- | --- |
| The accepted contract stays the same | [Direct](#direct-workflow) | Restore a known damage coefficient |
| A settled local rule changes within an existing requirement | [Lightweight OpenSpec](#lightweight-openspec) | Count Studio notifications by category |
| A new capability or mechanic, an open modeling choice, a contract shared across subsystems or a material change to behavior, architecture or tooling | [Full OpenSpec](#openspec-workflow) | Decide which actor owns a hit or change a report field shared by Rust and Studio |

Use the [wrapper](../tools/openspec.py) for all OpenSpec commands. Run `python tools/openspec.py setup` once to install the pinned CLI in `cache/openspec-cli/` with Node ≥22.12 and npm.

## Direct workflow

Use this path for audits, documentation, behavior-preserving refactors and local fixes within the accepted contract. Correct inaccurate guidance at its [source](../openspec/README.md). Track material findings separately. Review the diff and run [affected checks](#choosing-checks).

## Lightweight OpenSpec

Use this path for a settled local rule. Independent edits can touch different capabilities. If several capabilities must agree on a changed contract, or a modeling choice remains open, use [full OpenSpec](#openspec-workflow).

Before editing the [owning requirement](../openspec/README.md), run `python tools/openspec.py view`. For each active change, check its `specs/` directory for a delta covering that requirement. If one exists, [refine the tracked change](#openspec-workflow) so its delta preserves the edit. Unrelated changes can proceed independently.

Update the requirement and affected scenarios in place, preserving unrelated guarantees. Skip planning artifacts and archive. Update the implementation and consumers together, extend tests for uncovered cases and run [affected checks](#choosing-checks).

For a quick check while editing, replace `CAPABILITY` with the owning capability's directory name.

```sh
python tools/openspec.py validate CAPABILITY --type spec --strict --no-interactive
```

Before delivery or commit, review the final diff and run `python tools/checkpoint.py run`. For spec edits, checkpoint includes strict validation of all current specs, active changes and archived changes.

## OpenSpec workflow

For full OpenSpec, use `python tools/openspec.py view` to find the selected change in `openspec/changes/`. Replace `CHANGE` below with its name. For refinements within the same scope, use `$openspec-update-change` to revise the active artifacts and recheck affected tasks before archive.

1. Plan with `$openspec-propose` using the [artifact rules](../openspec/config.yaml). For work without behavioral changes, set `skip_specs: true` in `.openspec.yaml`. For a **plan-only request**, finish with `python tools/openspec.py validate CHANGE --type change --strict --no-interactive`.
2. When authorized, implement with `$openspec-apply-change`. Update affected consumers and public guidance. Review new, changed and retained scenarios against the implementation and tests. Run [affected checks](#choosing-checks) and mark tasks in `tasks.md` as you verify them.
3. When the request includes delivery, continue through archive and checkpoint without another approval. At each stage, fix local failures and rerun affected checks.

Archive only after affected checks and strict validation pass and apply instructions report `state: all_done` and `progress.remaining: 0`. `status.isComplete` only describes artifact readiness.

```sh
python tools/openspec.py instructions apply --change CHANGE --json
python tools/openspec.py validate --all --strict --no-interactive --concurrency 4
```

Run `python tools/openspec.py archive CHANGE --yes` to synchronize deltas and archive the change. Review the final diff, including the synchronized specs, then run `python tools/checkpoint.py run` on that tree.

When upgrading the CLI pin, generate upstream skills in `cache/` and merge relevant changes into `.agents/skills/` to preserve local adaptations.

## Adding a mechanic

1. Check [DPS relevance](../openspec/specs/product-scope/reference.md#dps-relevance-and-modeling-boundary). Follow the [mechanics card guidelines](mechanics/README.md#responsibility-and-authority). Explain why any omission cannot affect DPS.
2. Trace the existing types, readers and writers across [content owners](ARCHITECTURE.md#content-ownership). Compare units, clocks, eligibility, rounding and failure order. Share calculations and keep exceptions with the owner.
3. Bind exact typed values. Test admission through delivery and the resulting receipt, including invalid inputs and causal order. Let scheduled effects settle or assert the cutoff.

| Extension | Start here |
| --- | --- |
| Packet Cycle | [Dispatch](../crates/content/src/registry/dispatch/combat.rs) converts the native grant. Override `CharacterKit::grants_packet_cycle` for eligibility, as in [Blackbird](../crates/content/src/characters/blackbird/kit.rs) or [Linko](../crates/content/src/characters/linko/kit.rs). Check groups and caps in the [ledger](../crates/content/src/simulation/cycle.rs). |
| Hit energy | Bind `OrdinaryHitEnergyBasis` through `hit_basis` and extend [energy tests](../crates/content/src/simulation/tests/ordinary_hit_energy.rs). For replacement Ultimates reuse the Energy gauge, `.energy` and `start_energy`. |
| Weapon | Register once in [gear](../crates/content/src/build/gear.rs). Follow [standard projections](../crates/content/src/build/gear/standard.rs) through [runtime](../crates/content/src/weapons/dotted_horizon/mod.rs), [refinement checks](../crates/content/src/build/tests/registered_weapon_adapters.rs) and [native cast tests](../crates/content/src/build/tests/native_weapon_damage.rs). |
| Research | Bind critical eligibility to admitted primary effects from the registry. A preview can identify a child packet. |

## Local configuration

Keep machine instructions in ignored `.local/AGENTS.md` and private grants under `.local/` or in user settings. Pass paths and secrets through the environment or an explicit file.

```sh
python tools/check.py --env-file .local/.env -- python tools/python_tests.py
```

Use literal `KEY=VALUE` lines with optional matching quotes. Blank lines and whole-line `#` comments are ignored. No expansion, escapes, inline comments, `export` or multiline values. Inherited settings win. Checkpoint flags private files, machine paths, proxy literals and recognizable credentials without printing their values.

## Studio Team list generation

Edit the [manifest](../presets/studio/index.json) or its scripts. The web launcher regenerates ignored `script-presets.json`. Studio loads current source alongside the last saved mean DPS in [team-list.json](../web/src/generated/team-list.json). Refresh after changes to selectable IDs, labels or order, or to update results.

```sh
python tools/cargo.py build -p ntesim-wasm --release --target wasm32-unknown-unknown --locked --offline
node tools/web.mjs teams
node tools/web.mjs teams-check
```

The [generator](../tools/studio_teams.mts) requires current WASM. It processes selectable scripts serially with the [120-relative-second profile](../presets/studio/teams.md). It caches results in `cache/studio-teams/` by script, engine, WASM and generator. Use `teams --fresh` to bypass reuse. [Release preparation](BROWSER_DISTRIBUTION.md#build-and-exercise) does this automatically. Ordinary builds and Pages use the committed catalog.

## Opt-in throughput measurements

Use [throughput benchmarks](THROUGHPUT.md) to isolate prepared execution, collection or Worker scheduling costs.

## Choosing checks

Extend an existing test for each uncovered risk. Keep numerical and causal expectations in Rust. Repeat a case across layers only for distinct file, transport, replay, packaging or UI behavior.

| Change | Focused check |
| --- | --- |
| Rust owner | `python tools/cargo.py test -p ntesim-content --locked --offline -- blackbird_cycle` (replace the filter and confirm it selects the intended tests) |
| Check selection | `python tools/check.py -- python tools/python_tests.py --pattern test_check_selection.py` |
| Worker ordering and resume | [Prepare CLI and WASM](RUNBOOK.md#browser-and-wasm), then `node tools/web.mjs test tests/streaming_trials.test.mjs` |
| Production browser | [Chrome and Playwright](BROWSER_PERFORMANCE.md#reproduce) |
| ZIP | Verify the [native](NATIVE_DISTRIBUTION.md) or [browser](BROWSER_DISTRIBUTION.md) archive |

Use [checkpoint](RUNBOOK.md#agent-checkpoints) to see which checks the diff selects. Run `python tools/cargo.py test --workspace --all-features --locked --offline` for feature-gated cases. Review duplicate warnings against both callers before sharing code.
