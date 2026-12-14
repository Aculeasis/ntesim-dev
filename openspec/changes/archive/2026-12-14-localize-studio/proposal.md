# Proposal

## Why

Russian players need recognizable game terms and readable Studio controls. Translations must be able to follow English changes on their own schedule.

## What Changes

- Offer English by default and remember an explicit header selection. Load additional languages on demand.
- Localize Studio, including game labels, events and searchable DSL help. Preserve scripts and engine output.
- Introduce a separate agent workflow for translation diffs and verification.

## Capabilities

### New Capabilities

### Modified Capabilities

- `studio-application` supports language selection, translated presentation and help.
- `development-workflow` separates localization maintenance from English development.

## Impact

Affects React presentation, catalogs, Vite, offline caching, help and repository tooling. Rust, Worker messages and file formats remain unchanged.
