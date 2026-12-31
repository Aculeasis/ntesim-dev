# Proposal

## Why

Permanent account-wide bonuses such as real-estate CRIT Rate currently require copying the same additions into every character build. A shared declaration should survive roster and personal-build edits without double counting.

## What Changes

- Accept setup-only `party add stats` using existing stat keys, exact expressions and nonnegative validation.
- Apply repeated party additions once to every member of the final roster, alongside personal additions and Puka.
- Keep personal editable totals separate from party additions; preserve shared declarations during build edits and concrete-script export.
- Document the syntax and add an editor snippet and highlighting. Do not add a visible source breakdown, a party-stats form, a real-estate catalog or new options.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `script-execution`: shared permanent party stat additions and their execution/export semantics.
- `script-inspection`: accurate shared totals with independently editable personal additions.

## Impact

Rust DSL parsing, configuration, shared stat projection, provenance and flattened source; inspection consumers and Studio editor assistance. CLI and WASM use the same Rust implementation. No new dependency or runtime buff system is needed.
