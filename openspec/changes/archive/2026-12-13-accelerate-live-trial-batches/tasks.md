# Tasks

## 1. Baseline

- [x] 1.1 Screen all selectable teams, select the six slowest controller runs and record a four-core baseline with a CPU profile and explicit speedup assumptions.

## 2. Live execution

- [x] 2.1 Implement bounded compact trial groups with audited admission, per-seed settlement and ordered scalar fallback. Compare results with ordinary Rust trials including stochastic and HP-dependent cases.
- [x] 2.2 Route native measurement, WASM chunks and live sessions through the shared Rust path. Verify detailed first samples, failure order, resume and full observations.
- [x] 2.3 Improve Worker utilization and transport with focused ordered streaming and cancellation tests. Update the architecture and measurement references.
- [x] 2.4 Verify pending Nova contributions and single-target Exe against independent trials. Check independent execution costs and preserve detailed rollback on late errors.
- [x] 2.5 Reduce the wait for the first visible result by deferring the hidden replay view. Check direct timeline inspection, tab state, exports and first-open cost.

## 3. Evaluation and delivery

- [x] 3.1 Compare the old and new builds on the same four cores, check all Team list results and report speed, memory and limitations.
- [x] 3.2 Review the diff, run strict OpenSpec validation and run `python tools/checkpoint.py run` with appropriate native and WASM integration coverage.
