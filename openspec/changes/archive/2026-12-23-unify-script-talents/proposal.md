# Proposal

## Why

Players often purchase all four talents at the same level. A single field can express both that choice and independent investments.

## What Changes

- **BREAKING** Require one `talent` field with a shared level or four ordered levels on every character.
- Read and write both forms in Studio and migrate shipped scripts and help.

## Capabilities

### New Capabilities

### Modified Capabilities

- `script-execution` defines the accepted talent expressions and validation.
- `script-inspection` covers invalid declarations and Studio edits.

## Impact

The Rust DSL serves native and WASM callers. Studio snippets, presets, examples and fixtures share the grammar. Combat rules and scenario data stay unchanged.
