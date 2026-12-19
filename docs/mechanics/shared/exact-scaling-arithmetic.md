# Exact scaling arithmetic

The in-memory `formula` module evaluates nonnegative rational scaling expressions. It provides technical arithmetic for later reviewed adapters; it does not assert an NTE damage formula, percentage convention, crit policy, defense/resistance curve or game rounding rule.

Game stat and damage-zone semantics belong to the [combat formula contract](damage-and-stat-zones.md); ordered technical stages do not imply that each gear bonus is an independent multiplier.

## Expression and rounding

Inputs explicitly declare an output `unit`, a rational `flat` amount, ordered `terms` (`stat` name and rational `coefficient`), ordered `stages` (`id` and rational `multiplier`), and one final `rounding` policy. A separate map supplies the referenced stat values as rational quantities. Numerators and denominators in inputs are unsigned 64-bit integers. No denominator scale, rounding policy, coefficient or stat defaults are supplied.

```text
base  = flat + sum(stats[term.stat] * term.coefficient)
exact = base * stages[0].multiplier * ... * stages[last].multiplier
amount = quantize(exact, rounding)
```

Supported final policies are `floor`, `ceil` and `nearest_ties_even`. All terms and stages retain exact reduced fractions; rounding occurs once, after the entire expression. Multiplication cancels common numerator/denominator factors before checked products. Addition reduces shared denominator factors before forming the denominator product. Intermediate arithmetic is bounded by `u128`; a checked intermediate overflow rejects evaluation even if a different symbolic rearrangement might fit. Final amounts must fit `u64` for the existing pool/health quanta.

## Results and validation

Evaluations include the flat value, each scaled term, summed base, each ordered stage, final exact fraction, rounding policy, output unit and quantized amount. Exact numerators/denominators serialize as decimal strings so a JSON consumer need not support `u128` or convert them to floating point. The unit is a caller declaration; dimensional consistency and stat/target capture rules remain the adapter's responsibility.

Empty units/stat names/stage IDs, missing referenced stats, duplicate stage IDs, zero denominators, overflow and unknown JSON fields fail. A referenced stat is required even when its coefficient is zero. Later stages are validated even if an earlier multiplier is zero. Unused stat values remain outside this formula's dependency closure. Explicit zero values are valid; unknown values have no representation as implicit zero. Signed stat derivation and per-stage quantization are outside this initial contract.
