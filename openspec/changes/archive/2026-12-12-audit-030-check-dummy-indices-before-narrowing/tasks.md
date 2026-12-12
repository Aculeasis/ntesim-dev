# Tasks

## 1. Declaration references

- [x] 1.1 Run the two declaration examples in `design.md` on matching native and WASM builds. Record the wrapped target and compare diagnostics for numeric expressions and named references.
- [x] 1.2 Share checked index resolution between `dsl/dummy.rs` and `dsl/incoming.rs`. Extend `incoming_tests.rs` and `simulation/tests/hathor_gaze.rs` for 2³², its computed form, t4294967296, boundary indices, malformed names, fractions and negative values. Verify location and original index on failure.
- [x] 1.3 Run `python tools/cargo.py test -p ntesim-content --locked --offline -- incoming hathor_gaze` and inspect both callers for truncating conversions before bounds checks. Preserve canonical t0 and numeric zero.

## 2. Actual wasm32 parity

- [x] 2.1 Extend `web/tests/wasm_contract.test.mjs` using the identical source bytes for both declarations. Rebuild with `python tools/checkpoint.py run --wasm-smoke` and run `node tools/web.mjs test web/tests/wasm_contract.test.mjs`. Verify the matched engines reject invalid references and preserve the same valid target.

## 3. Integration

- [x] 3.1 Review the stable diff and run `python tools/openspec.py validate audit-030-check-dummy-indices-before-narrowing --strict --no-interactive` and `python tools/checkpoint.py run` serially. Resolve failures and rerun affected checks before delivery.

## Workflow follow-up

- After implementation and checks pass, run `python tools/openspec.py archive audit-030-check-dummy-indices-before-narrowing --yes` and check the synchronized requirements.
- Review the archived diff, run `python tools/openspec.py validate --archived --strict --no-interactive --concurrency 4` and repeat `python tools/checkpoint.py run` on the final tree.
