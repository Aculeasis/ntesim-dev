---
name: ntesim-wasm-regression
description: Compare ntesim WASM performance across the Studio Team list for a date range, Git revisions or uncommitted changes. Use for performance regression checks, slowdowns and speedups, including “регрессия производительности”. Excludes DPS comparisons and native profiling.
---

# Compare WASM performance

**Zero points means stop immediately.** If the user supplies no endpoint or explicitly asks for zero points, do nothing. Never infer a comparison with HEAD in that case.

## Select the endpoints

- With one point, use the live working tree as A, including staged, unstaged and new source files. Use the supplied point as B. Pass just B to the script.
- With two points, preserve the requested order A → B. Use `WORKTREE` for an explicit current state. Resolve commits, tags, branches and `A..B` to individual revisions.
- Resolve dates yourself in the user's timezone. For a time span, take the branch state immediately before the interval and the last commit through its end. Include whole named days. Use `git rev-list --first-parent -1 --before="TIMESTAMP" REF` and check the boundary commits with `git show -s --format='%h %cI %s'`. Default to the current branch. Use explicit timezone offsets and verify relative dates. For a range explicitly ending now, use `WORKTREE`. Never substitute a different revision for an unresolved point.

## Run

Use Linux/WSL with taskset and the [Studio prerequisites](../../../README.md#local-studio). From the repository root, run one command directly with resolved endpoints.

```sh
python .agents/skills/ntesim-wasm-regression/scripts/compare.py END
python .agents/skills/ntesim-wasm-regression/scripts/compare.py START END
```

Keep the machine quiet. Builds use the normal Cargo wrapper. The timing phase runs outside the four-CPU validator limit. It uses Studio's automatic Worker count and assigns available physical cores first, then separate sibling threads. Preserve inherited affinity. Check the printed placement and mention any limit affecting the comparison.

Both release engines use their own generated bindings, the same current Studio controller and the same selectable scripts with authored settings. Only one pool runs at a time. Wall time covers the simulation request through the final result. Raw results stay under `cache/wasm-regression/`.

Dedicated-machine orchestration can call `scripts/measure.mjs OUTPUT CPU... --workers N --noise-percent PERCENT` after preparing `OUTPUT/A` and `OUTPUT/B` bindings. Omitted options preserve Studio's automatic Worker count and the default calibrated threshold. Explicit counts require enough distinct available CPUs. Calibrate the threshold on that machine and record both parameters; do not change Studio defaults or reuse another machine's threshold.

An optional `--controller-cpu CPU` reserves a separate CPU from the original inherited allocation for Node and runtime helper threads; the positional CPUs remain compute placement. All compute Workers start before the controller affinity is narrowed. This does not isolate those CPUs from host work.

For an explicitly calibrated measurement profile, `--warmup-pairs W` warms each side W times, alternating `AB` and `BA`. `--balanced-pairs P` measures P primary pairs in repeated `AB, BA, BA, AB` blocks; P must be a positive multiple of four. Confirmation uses P + 4 fresh pairs with each block's orders reversed. This balances both side order and position in the block. Record the actual protocol and recalibrate after changing it; the default protocol below is unchanged.

For each team, warm both pools with `AB`, then time `ABABAB`. Compute the median of the three paired wall-time changes, `100 × (B − A) / A`. Positive means B took longer. Negative means B took less time.

If the absolute median strictly exceeds `NOISE_PERCENT` in `scripts/comparison.mjs`, the helper immediately runs five more pairs in reverse order, `BABABABABA`. A remains the denominator. Confirm only if the second median independently exceeds the same threshold in the same direction. The threshold is the nearest-rank 95th percentile of absolute primary medians from three full identical-WASM passes on this machine, rounded up to a whole percent. Keep every selectable team, including unstable cases, and validate the selected profile in another independent identical-WASM pass. A p95 threshold is not a worst-case noise bound.

## Report in chat

Identify A and B, coverage, Worker count and threshold. Always report both summary changes when comparisons completed, even when no individual team qualifies.

- **Median team change** gives each team equal weight. Take the median of the teams' primary medians.
- **Total simulation time change** compares the sum of all primary B times with the sum of all primary A times. Slower scenarios contribute more here.

Exclude warmups, rechecks and failed teams from both summaries. State omissions and label partial coverage. Treat the per-team threshold separately from the summary metrics.

List only confirmed teams, largest absolute primary change first. Show the primary and reverse-pair medians together. Flag changed simulation samples as possible workload changes. If no team qualifies, omit the table. End with a short recommendation based on the evidence. Leave fixes, commits and publication to a separate request.
