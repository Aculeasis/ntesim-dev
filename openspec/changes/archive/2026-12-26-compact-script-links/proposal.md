# Proposal

## Why

Exact Studio snapshots spend much of a link on annotations and repeated script syntax. Players need a shorter way to share an editable rotation and its builds.

## What Changes

- Offer Short and Full beside Copy script link, explaining the loss of comments and layout.
- Encode Short as a self-contained binary script and restore readable source on open.
- Compare complete URLs against ordinary compression on Studio profiles and separate scripts.
- **BREAKING** Reject text operands in equality tests. Quoted selections still work in supported fields.

## Capabilities

### New Capabilities

### Modified Capabilities

- `studio-application` gains a compact script snapshot alongside exact snapshots and Team list links.
- `script-execution` restricts the operands of equality expressions.

## Impact

Studio's menu, share transport, isolated codec Worker and script guidance change. Existing links remain readable. The Rust evaluator changes for CLI and WASM. Report formats and saved drafts stay unchanged.
