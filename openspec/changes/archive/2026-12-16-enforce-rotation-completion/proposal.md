# Proposal

## Why

A short rotation can silently divide its damage by the entire requested fight duration. A rejected input can leave the author converting internal timestamps and searching for the missing amount.

## What Changes

- **BREAKING** Reject early exhaustion of live timed scripts with surviving targets. Preserve explicit waits, normal action completion, target defeat and victory stopping.
- Explain rejected inputs with combat time, remaining lock or cooldown, and available, required and missing resources where known.

## Capabilities

### New Capabilities

### Modified Capabilities

- `script-execution` defines timed rotation completion and source diagnostics.

## Impact

Rust supplies diagnostics and eligibility to CLI, research, WASM and Studio. Intentional finite examples and tests must specify their intended stopping point.
