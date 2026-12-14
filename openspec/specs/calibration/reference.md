# Tabular verification contract

`verify-tabular [FIXTURE.json]` evaluates the [default cases](../../../crates/research/src/verification/tabular/reference_cases.rs) or a JSON array of [cases](../../../crates/research/src/verification/tabular/model.rs) up to 1 MiB. See [requirements](spec.md).

## Inputs and arithmetic

Supply attacker level, base/percentage/flat ATK, CR/CD, damage bonus, hit ratio and flat term, target DEF/RES, DEF shred and ignore, expected noncritical damage, optional critical damage and `tolerance_pct`. Include source kind, reference, description, applicability and tolerance rationale. IDs must be unique. Required text and any supplied discrepancy note must be nonblank. Empty arrays fail.

The [evaluator](../../../crates/research/src/verification/tabular/evaluation.rs) compares `raw_damage` before quantization for a physical packet without crit and optionally with guaranteed crit. Expected damage and tolerance must be finite and nonnegative. For positive references use `abs(engine - reference) / reference × 100`. A zero reference requires zero damage. Any other result against zero is an input error.

## Status and report interpretation

Use the largest percentage difference across the supplied references. Apply the first matching status.

- `exact_match` when all supplied references match exactly.
- `within_tolerance` when it is within the caller's tolerance.
- `discrepancy_documented` when it exceeds tolerance and a discrepancy note exists.
- `failed` otherwise.

Only the first two statuses set `passed` and increment `passed_cases`. Documented discrepancies have their own count. The CLI exits 0 if all pass, 2 for a report with any discrepancy or failure and 1 for invalid input or evaluation errors.

Schema 2 retains each complete input `case`, results and engine identity. The [CLI](../../../crates/cli/src/reports/acceptance.rs) adds `request_sha256` over the supplied bytes or the literal `default-tabular-battery`. JSON parsing uses `float_roundtrip` to preserve zero-tolerance comparisons.

## Evidence limits

The default cases allow `1e-10` percent for binary floating-point evaluation. For example, `1151 × 2.014725 × 1.542 × 1.1 × 0.5 × 0.8 = 1573.360161318`. Multiplying by `1.94` gives `3052.31871295692` on crit. The flat-ATK case gives `(1200 × 1.5 + 100) × 1.3 × 0.5 × 0.8 = 988`, or `1976` on crit. With 30% DEF shred the independent example gives `1000 × 1080 / (1080 + 756) = 10000/17`.

The report retains `status=INCOMPLETE`, incomplete quality, `game_dps_computed=false` and `acceptance_ready=false`. Arithmetic agreement establishes neither action timing nor kit or team DPS. See the [calculator evidence](../../../docs/DRIVE_CALCULATOR_RESEARCH.md) and [resistance model](../../../docs/mechanics/shared/damage-and-stat-zones.md#resistance).
