# Proposal

## Why

Replay hides useful observations in long JSON blocks and transient tooltips. Rotation debugging depends on keeping the current playback stage intact.

## What Changes

Show a compact party and target inspector, recorded stats, effects, resources and a persistent event explanation with copy and executed source navigation. Remove the sample report preparation and CSV controls and technical build details. Keep ordinary report downloads, failure diagnostics and native export APIs.

## Capabilities

### Modified Capabilities

- `combat-execution` records per-slot stats and owner counters.
- `studio-application` covers playback inspection, sample controls and readable build stats.

## Impact

Rust records additional actor observations in sparse reports. Studio consumes them through the existing WASM, Worker and saved report paths. Combat rules and playback controls stay unchanged.
