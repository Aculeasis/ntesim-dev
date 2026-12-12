# Tasks

## 1. Saved sample identity

- [x] 1.1 Confirm `audit-020-preserve-worker-trial-prefixes` is merged. Generate real completed, stopped, resumed and failed results with the merged Worker. Check their requested range and published order before editing import.
- [x] 1.2 Run the fresh Luna assignment in `design.md`. Verify its caller map and any conflicting case against the current tree before deciding the edit.
- [x] 1.3 Extend `web/tests/report-import-cases.mjs` with the independent mutations in the design. Validate every restored seed before state replacement. Check duplicates, gaps, reordered and foreign seeds, plus legitimate wide integers without Number rounding.

## 2. Failure evidence and import

- [x] 2.1 Bind optional failed execution to the bundle and preserve transport errors without an execution. Replace the contradictory success fixture with a coherent partial failure. Check wrong source, build, seed, success and cancellation contradictions separately.
- [x] 2.2 Round-trip JSON, compressed .nter and PNG through the existing report controls. Verify legitimate partial and stopped reports keep their status, malformed imports preserve both draft and result, and no import dispatches a simulation.
- [x] 2.3 Run `node tools/web.mjs test web/tests/report_controls.test.mjs web/tests/report-validation.test.mjs web/tests/studio.test.tsx` and verify the restored failure panel and resume eligibility.

## 3. Integration

- [x] 3.1 Review the stable diff and run `python tools/openspec.py validate audit-025-validate-restored-trial-identity --strict --no-interactive` and `python tools/checkpoint.py run` serially. Resolve failures and rerun affected checks before delivery.

## Workflow follow-up

- After implementation and checks pass, run `python tools/openspec.py archive audit-025-validate-restored-trial-identity --yes` and check the synchronized requirements.
- Review the archived diff, run `python tools/openspec.py validate --archived --strict --no-interactive --concurrency 4` and repeat `python tools/checkpoint.py run` on the final tree.
