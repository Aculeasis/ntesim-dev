## Context

Build compilation attaches assumption declarations. Combat checks and records reached assumptions in actions, hits, and callbacks. Report normalization, validation, and replay transport these values through native and WASM.

## Goals

- Keep executable constants, state transitions, and admission checks in the mechanics owners.
- Preserve the numeric and causal results for legal supported scenarios.
- Measure changes in runtime and peak memory under controlled single-core execution.

## Decisions

- Delete the hypothesis catalog and tracking at its call sites. Mechanics references own the reasoning. A short local comment can clarify an implementation that would otherwise be hard to understand.
- Use actual input validation and reached mechanic support for failure. Preserve source evidence, action and hit lineage, and the known distinctions between source-bound and partial runs.
- Use authored timing for supported direct packet inputs. The owning character selects timing for actions in live source and replay. Both use the same packet settlement.
- Use the existing gameplay resistance formula in the combat, Break and calibration evaluators. Keep the alternative negative-resistance formula and its numerical discrepancy in the mechanics reference.
- Remove obsolete fields from shared Rust and TypeScript contracts and update current consumers, fixtures, and tests together. Old payloads have no migration layer.
- Compare the same native release workload and seed sequence on one inherited logical CPU. Report simulation timing and OS peak resident memory along with the completed workload counts.

## Risks

- Hypothesis checks share functions with real admission checks. Keep the validation that protects legal inputs and diagnoses unsupported mechanics.
- Report metadata also carries mechanical lineage and exact source values. Preserve those fields and check source and replay transport.
- Process timing and peak residency include multiple phases. Use repeated runs and report the spread before interpreting small changes.
