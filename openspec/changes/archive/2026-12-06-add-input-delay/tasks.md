# Tasks

## 1. Script syntax and options

- [x] 1.1 Add `delay()` and the exact `input_delay` option to Rust binding, inspection and live source preparation. Keep the static compiler's supported source boundary explicit. Extend existing DSL tests for omitted and explicit zero, fractional millisecond values, and located errors for negative or sub-microsecond durations.
- [x] 1.2 Extend Rust's WASM-facing option input and source edit path. Verify that decimal milliseconds produce an exact source duration, zero leaves an absent option absent and removes an authored option, and an invalid value leaves the source unchanged. Extend the existing option edit tests and sync the compiled options contract consumed by Studio.

## 2. Live input timing

- [x] 2.1 Preserve the next-input gate through local delays in straight-line, repeated and live-guarded paths. Apply local and scenario durations at the selected press. Extend existing Rust source timing tests to verify the exact `+20 ms` and `+40 ms` attack starts, equivalence for action lists and `attack:3`, additive local delay, and separate implicit switch and ability timing.
- [x] 2.2 Resolve delayed inputs through normal event advancement and admission. Verify with existing Rust source and replay coverage that a queued event can affect admission after guard selection, a finite cinematic releases before its delayed follow-up, and the `stop=time` horizon can end the run before the press. Exercise a reached delay with no next input and preserve ordinary `wait()` timing, including a final idle interval.
- [x] 2.3 Update `docs/NTE_DSL.md` and the shared action-timing reference with the local and scenario syntax and the recommendation to use `delay()` for hesitation between inputs. Verify the guide distinguishes intentional idle time and the example matches the covered attack sequence.

## 3. Studio Settings

- [x] 3.1 Add **Input delay (ms)** and its help to Settings, using the existing source edit flow. Update the Studio language reference with the same `delay()` recommendation. Verify in Studio that an omitted option displays `0` and stays absent on Apply, `20.125` round-trips through the script, reset removes the key, invalid input leaves the draft unchanged, and the edited source is used for run and script sharing or export.

## 4. Integration and delivery

- [x] 4.1 Verify the shared native/WASM and Worker path with one delayed source fixture covering execution, exact action timestamps and replay. Use the existing source transport test or WASM smoke boundary, with the Rust tests owning the numeric timing expectations.
- [x] 4.2 Review the stable diff and run strict OpenSpec validation and `python tools/checkpoint.py run`. Confirm the selected native, WASM and web checks pass before committing.

## Workflow follow-up

- Archive the completed change after the implementation checks and verify that the accepted specs include both deltas.
