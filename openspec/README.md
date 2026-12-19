# OpenSpec capabilities

Choose [Direct or OpenSpec](../docs/DEVELOPMENT.md#direct-workflow). Find the capability below and read the affected requirement with its scenarios.

- `spec.md` owns observable guarantees and representative scenarios. Keep numbers that are part of the guarantee; link to the owners of formulas and kit timings.
- Add a `reference.md` only for material with a separate use, such as a wire format, numerical method or API. Link to it from the requirement. User syntax belongs in the [DSL guide](../docs/NTE_DSL.md).
- [Mechanics cards](../docs/mechanics/README.md) explain sources, modeling decisions and uncertainty. Rust owns executable values.
- Use `changes/archive/` for historical investigation. Current requirements stand on their own.

| Capability | Requirement owner |
| --- | --- |
| Product scope and modeling | [product-scope](specs/product-scope/spec.md) |
| Event and resource kernel | [simulation-kernel](specs/simulation-kernel/spec.md) |
| Execution safety | [execution-safety](specs/execution-safety/spec.md) |
| Combat execution and reports | [combat-execution](specs/combat-execution/spec.md) |
| Live script execution | [script-execution](specs/script-execution/spec.md) |
| Script inspection and diagnostics | [script-inspection](specs/script-inspection/spec.md) |
| Synthetic seed batches | [synthetic-batches](specs/synthetic-batches/spec.md) |
| Paired synthetic comparisons | [synthetic-comparison](specs/synthetic-comparison/spec.md) |
| Finite cycle evaluation | [cycle-evaluation](specs/cycle-evaluation/spec.md) |
| Causal state observations | [state-observations](specs/state-observations/spec.md) |
| Synthetic rotation timelines | [synthetic-rotations](specs/synthetic-rotations/spec.md) |
| Source-bound research batches | [source-bound-batches](specs/source-bound-batches/spec.md) |
| Budgeted research experiments | [research-batches](specs/research-batches/spec.md) |
| Studio application | [studio-application](specs/studio-application/spec.md) |
| Native WASM and Worker transport | [wasm-transport](specs/wasm-transport/spec.md) |
| Data package interfaces | [data-packages](specs/data-packages/spec.md) |
| Runtime content and authored builds | [runtime-content](specs/runtime-content/spec.md) |
| Distribution requirements | [distribution](specs/distribution/spec.md) |
| Independent calibration and arithmetic checks | [calibration](specs/calibration/spec.md) |
| Bounded synthetic search | [synthetic-search](specs/synthetic-search/spec.md) |
| Repository workflow | [development-workflow](specs/development-workflow/spec.md) |

The project skills retain [OpenSpec attribution](THIRD_PARTY_NOTICES.md).
