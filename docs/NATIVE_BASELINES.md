# Native source baselines and calibration

Use the [packager’s recipe list](../tools/native_distribution.py) for the exact ZIP contents. It combines the [baseline directory](../examples/baselines/) with the [Mint](../examples/mint-native-cycles.nte), [Chaos](../examples/chaos-native-cycles.nte) and [Nanally](../presets/native/nanally-full-kit.nte) scenarios. Each script declares its equipment, resources, targets and rotation. Use the [CLI examples](RUNBOOK.md#current-cli-examples) to run or compile one and [export and replay](RUNBOOK.md#export-and-replay) to inspect a saved run.

These A0 integration scenarios exercise continuing cycles without resetting resources, cooldowns, effects, dummies or RNG. Long periods allow natural expiry and energy recovery. [Blackbird](../examples/baselines/blackbird.nte) adds charge efficiency to fund both transformation and the evolved finisher. The recipes establish neither optimal rotations nor measured game DPS.

## Independent checks and limits

The [source baselines](../crates/content/src/simulation/tests/source_baselines.rs) compare execution before and after compilation and reload. [Browser parity](BROWSER_CALIBRATION.md) checks integration with the same engine. Independent mechanics evidence comes from the underlying calculations, such as [Mint’s first hit](../crates/content/src/simulation/tests/source_mint.rs) of `190.65046` and [Chaos’s form expiry](../crates/content/src/simulation/tests/source_forms.rs). Equipping an item does not establish that its proc triggered.

[Formula calibration](../openspec/specs/calibration/reference.md) retains complete
reference inputs, applicable source context and explicit tolerances. Negative
RES models remain distinguishable hypotheses; Nightmare/Scorch discrepancies
retain their selected executable rules and unresolved game interpretation.
No applicable captured game rotation was acquired. Seed variance describes RNG,
not model uncertainty. Strict readiness and native/browser agreement remain
separate from completed disclosed source execution.
