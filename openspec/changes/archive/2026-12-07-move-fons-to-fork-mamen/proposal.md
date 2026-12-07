# Proposal

## Why

Contemplative Cat is the only combat mechanic that reads the scenario-wide Fons option. The value is fixed throughout combat and belongs with the weapon whose damage it affects.

## What Changes

- **BREAKING** Remove the global `start_fons` option, `.team.fons` query, and corresponding fields in native and Studio contracts. Remove the Fons control from Studio Settings.
- **BREAKING** Author the passive's input on the equipped weapon, for example `chiz add weapon=fork_mamen refine=1 fons=1000000;`. Preserve exact integer values, explicit zero, and the diagnostic when a reached passive lacks an authored value.
- Keep the passive's wearer-only Cosmos bonus, refinement scaling, and stack thresholds. Migrate maintained scripts, examples, presets, fixtures, and generated Studio metadata. Keep the Chiz finance checks focused on Grains and Grain Loans.
- Set Contemplative Cat's Fons to 1,000,000 wherever a maintained standard team equips it, including Team List. Retain the committed DPS values and the provenance of those calculations.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `script-execution` retires global Fons syntax and defines the equipment declaration field.
- `script-inspection` exposes the configured Fons on the inspected Contemplative Cat weapon and removes it from party and scenario options output.
- `runtime-content` defines the scope and behavior of Contemplative Cat's authored Fons input.
- `studio-application` removes global Fons editing, keeps weapon Fons in the script, and updates the curated Team List assumption.

## Impact

The change affects Rust source parsing, build projection, runtime damage calculation, native scenario and compiled source payloads, and WASM/Worker consumers. Studio Settings, editor assistance, Team List metadata, example and preset scripts, tests, and current DSL and mechanics references must move together. Legacy source and payloads require migration.
