# Tasks

## 1. Exact arm finalization

- [x] 1.1 Reproduce the six-seed victory run in `design.md`. Extend `crates/research/src/trials/source/tests.rs` using independently reduced fractions to check eligible rows, mean damage 166/1 and an unrepresentable exact relative rate.
- [x] 1.2 Make finalization depend on both checked means and retain separate failure causes and operands. Verify valid exact batches, failed prefixes, zero-relative kills and receipt budget limits keep their current semantics.

## 2. Comparison and consumers

- [x] 2.1 Compare the victory arm to itself with `compare-scripts`. Preserve zero damage delta and paired rows while naming the missing rate operand. Run `python tools/cargo.py test -p ntesim-research --locked --offline -- trials::source` including `comparisons_retain_completed_runs_when_exact_mean_delta_overflows`.
- [x] 2.2 Update the source experiment contract in `docs/RUNBOOK.md` and the existing CLI source experiment check. Run `python tools/cargo.py test -p ntesim-cli --locked --offline -- cli_source_experiments` and confirm exit 2 with intact receipts and no approximate fallback.
- [x] 2.3 Check the paired object and report_json through `crates/wasm/src/source_trials_tests.rs`. Run `python tools/cargo.py test -p ntesim-wasm --locked --offline -- source_trials_tests` and confirm both mark the comparison incomplete while retaining available values.

## 3. Integration

- [x] 3.1 Review the stable diff and run `python tools/openspec.py validate audit-050-require-exact-source-batch-means --strict --no-interactive` and `python tools/checkpoint.py run` serially. Resolve failures and rerun affected checks before delivery.

## Workflow follow-up

- After implementation and checks pass, run `python tools/openspec.py archive audit-050-require-exact-source-batch-means --yes` and check the synchronized requirements.
- Review the archived diff, run `python tools/openspec.py validate --archived --strict --no-interactive --concurrency 4` and repeat `python tools/checkpoint.py run` on the final tree.

## Verification notes

- Confirmed the old exit 0 and reproduced the failed completion assertion before the fix. Independent fractions place the first failed sum at seed 46.
- The focused research, CLI and WASM checks passed. Both native commands exited 2. Compared with the controls, the retained runs and pair deltas matched after excluding the engine source hash. The WASM object matched its parsed export.
- Verified truncated retention, failed runs, zero relative duration, final division overflow, missing means on one or both arms and genuine delta overflow. Search and combat execution remain outside the change.
- The stable diff review, strict change validation and pre-archive checkpoint passed. The CLI unit test covers dispatch, and direct process runs verified exit code 2 for both commands.
