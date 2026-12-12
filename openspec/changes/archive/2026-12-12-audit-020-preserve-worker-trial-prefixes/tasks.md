# Tasks

## 1. Ordered publication

- [x] 1.1 Preserve the matched release reference and manifest under `cache/` before changing the affected path. Verify that the workloads in the linked timing guide complete.
- [x] 1.2 Run the fresh Luna assignment in `design.md`. Verify its caller map and any conflicting case against the current tree before deciding the edit.
- [x] 1.3 Use the controlled fixture in `web/tests/streaming_trials.test.mjs` to hold offset 1 past a flush while later work finishes. Capture the old gap and require each published aggregate and sample list to describe the same prefix starting at 42.
- [x] 1.4 Replace arrival-order draining in `parallel.ts` with bounded contiguous delivery. Check wrong offsets, counts and seed ranges, immutable previous callbacks, progress past a blocked range and the existing twice-worker-count limit.
- [x] 1.5 Stop with a hole, change the draft and resume in a fresh Worker. Compare every retained and final seed, row order, exact statistics and first execution with a one-Worker reference. Keep rejection of a tampered prefix.

## 2. Failure and cancellation

- [x] 2.1 Replace the reordered-failure range assertion with the earliest requested failure. Exercise a failure inside a chunk, hold a lower offset and confirm only preceding successes are published and no later work leaks.
- [x] 2.2 Exercise stop and transport failure with buffered chunks and a pending acknowledgement. Verify termination without waiting for missing chunks, no stale callbacks and no resume after simulation failure.
- [x] 2.3 Run `node tools/web.mjs test web/tests/streaming_trials.test.mjs web/tests/configured_workers.test.mjs` against the current WASM build. Check the publication rules against section 4 of `openspec/specs/wasm-transport/reference.md`.

## 3. Integration

- [x] 3.1 At the integration milestone compare matched releases using the timing guide, including the affected path. Record work counts, permitted differences and any substantial slowdown separately.
- [x] 3.2 Review the stable diff and run `python tools/openspec.py validate audit-020-preserve-worker-trial-prefixes --strict --no-interactive` and `python tools/checkpoint.py run` serially. Resolve failures and rerun affected checks before delivery.

## Workflow follow-up

- After implementation and checks pass, run `python tools/openspec.py archive audit-020-preserve-worker-trial-prefixes --yes` and check the synchronized requirements. Repair the timing guide link for the archived directory depth.
- Review the archived diff, run `python tools/openspec.py validate --archived --strict --no-interactive --concurrency 4` and repeat `python tools/checkpoint.py run` on the final tree.
