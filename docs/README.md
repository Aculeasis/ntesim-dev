# Documentation map

[Getting started](../README.md#getting-started) covers the first native trial and local Studio build. The [capability index](../openspec/README.md) links accepted requirements and their detailed references. Use current tests to check executable coverage.

| Task | Start here | Follow through |
| --- | --- | --- |
| Author or inspect a script | [Language help](NTE_DSL.md) and [Studio presets](../presets/studio/README.md) | [CLI examples](RUNBOOK.md#current-cli-examples) |
| Add a mechanic | [Scope](../openspec/specs/product-scope/reference.md) and [mechanics evidence](mechanics/README.md) | [Implementation steps](DEVELOPMENT.md#adding-a-mechanic) and [content owners](ARCHITECTURE.md#content-ownership) |
| Trace a result | [Execution report](../openspec/specs/combat-execution/reference.md#reports-failures-and-horizon) | [Trial collection](ARCHITECTURE.md#research-and-migration) and [Studio replay](WEB_ARCHITECTURE.md#trace-a-report) |
| Review a design | [Rust boundaries](ARCHITECTURE.md) and [Studio boundaries](WEB_ARCHITECTURE.md) | [Decisions](decisions/README.md) and [gcsim comparison](GCSIM_REFERENCE.md) |
| Change the project | [Contribution rules](../AGENTS.md) and [workflow](DEVELOPMENT.md#openspec-workflow) | [Check selection](DEVELOPMENT.md#choosing-checks) and [checkpoint commands](RUNBOOK.md#agent-checkpoints) |
| Reproduce a measurement | [Native calibration](NATIVE_BASELINES.md) and [browser calibration](BROWSER_CALIBRATION.md) | [Engine throughput](THROUGHPUT.md) and [browser performance](BROWSER_PERFORMANCE.md) |
| Build and verify a ZIP | [Distribution requirements](../openspec/specs/distribution/spec.md) | [Native CLI](NATIVE_DISTRIBUTION.md) or [portable Studio](BROWSER_DISTRIBUTION.md#build-and-exercise) |
