# Proposal

## Why

An authored `wait(20ms)` ends automatic follow-up detection, so the preceding action can run to its ordinary completion before the 20 ms pause starts. Authors need a way to model a late button press while still using the timing window for the intended follow-up.

## What Changes

- Add `delay(duration)` to offset the next player input from its normal timing boundary, including the supported cancel window and any required cinematic release.
- Add the deterministic `input_delay` scenario option for player inputs after the first. Local delays add to the scenario value.
- Add **Input delay (ms)** to Studio Settings. The field reads the current script and defaults to `0`. Applying zero omits or removes `input_delay` from `options`.
- Recommend `delay()` in the DSL guide and Studio help for simulating hesitation between button presses. Explain how `wait()` models an intentional idle interval after ordinary action completion and can extend the end of a rotation.

## Capabilities

### New Capabilities

### Modified Capabilities

- `script-execution` covers delayed player inputs, the scenario default and the relationship to existing follow-up timing and explicit waits.
- `studio-application` covers editing the input delay through Settings and recommending `delay()` in the editor.

## Impact

The change affects Rust source validation, option editing, live timing and replay, plus the native CLI and Studio's WASM and Worker consumers. Studio Settings and editor help use the new source option and statement. The public DSL guide and shared timing reference explain when to use each time command.
