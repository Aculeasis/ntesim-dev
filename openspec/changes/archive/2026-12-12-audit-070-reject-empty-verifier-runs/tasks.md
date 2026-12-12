# Tasks

## 1. Discovery versus execution

- [x] 1.1 Use isolated discovery in `tests/test_ntetool.py` to reproduce an empty kit and weapon selection through direct and nested --all forms. Verify empty listing still succeeds without a runner.
- [x] 1.2 Reject an empty execution before allocating workers. Check exit 1 and stderr guidance for each empty category, a general filter with no match and unknown named requests. Ensure no child runs.
- [x] 1.3 Use a controlled nonempty runner to check success and failure propagation, then run `python tools/check.py --verbose -- python -m unittest discover -s tests -p test_ntetool.py`. Review command help and verify both suggested Rust filters select real owner checks.

## 2. Integration

- [x] 2.1 Review the stable diff and run `python tools/openspec.py validate audit-070-reject-empty-verifier-runs --strict --no-interactive` and `python tools/checkpoint.py run` serially. Resolve failures and rerun affected checks before delivery.

## Workflow follow-up

- After implementation and checks pass, run `python tools/openspec.py archive audit-070-reject-empty-verifier-runs --yes` and check the synchronized requirements.
- Review the archived diff, run `python tools/openspec.py validate --archived --strict --no-interactive --concurrency 4` and repeat `python tools/checkpoint.py run` on the final tree.
