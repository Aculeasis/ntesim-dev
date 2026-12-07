# Tasks

## 1. Equipment input and damage

- [x] 1.1 Resolve `fons` only on `fork_mamen` in the shared equipment compiler. Carry the exact optional input through the typed build and projected `MamenFons` effect. Extend existing DSL/build tests for expression values, explicit zero, omission, and invalid or misplaced fields. Update the DSL equipment table and grammar.
- [x] 1.2 Read Fons from the wearer's projected effect at damage delivery. Update the Contemplative Cat hypothesis description and mechanics references. Run the existing Mamen damage/cycle tests with their threshold and refinement inputs migrated. Cover separate values on two wearers, other elements, Chiz resource changes, and the reached missing-value diagnostic.

## 2. Source, transport, and Studio

- [x] 2.1 Delete global Fons from scenario options, source editing/export, the native request and damage context, and both `.team.fons` evaluation paths. Expose configured Fons on the inspected weapon. Update the execution and inspection references and existing option, inspection, and compiled-source tests. Check explicit zero, unsupported legacy syntax, and the resulting native payloads.
- [x] 2.2 Update the WASM/Worker and TypeScript contracts and remove the Studio Settings field and global editor assistance. Update existing settings and WASM fixtures to verify that scenario settings edits preserve weapon `fons` and that source inspection and execution agree across native and WASM.

## 3. Maintained scripts and Team List

- [x] 3.1 Migrate maintained example, baseline, preset, research, and test inputs. Remove Fons checks from the Chiz finance scripts while preserving their Grain, Loan and stock checks. Run the migrated native source tests and use a tracked-file search to check that old names remain only in history and explicit removal or rejection coverage.
- [x] 3.2 Put `fons=1000000` on `fork_mamen` in standard team scripts, including `chiz-charge`, and document the assumption in `presets/studio/teams.md`. Remove the obsolete field from saved catalog metadata and update the Team List test to check current loaded/inspected source. Run `python tools/check.py -- node tools/web.mjs teams-check` and compare every saved DPS/status and calculation identity against the previous catalog. Skip the DPS generator.

## 4. Affected-boundary verification

- [x] 4.1 Run the selected native tests, current WASM/Worker smoke and Studio checks sequentially as described in `docs/DEVELOPMENT.md`. Verify compiled export and replay retain the weapon's Fons and report the same outcome for the same source.
- [x] 4.2 Review the stable diff and run `python tools/checkpoint.py run`. Record the checks and the fact that displayed Team List DPS still comes from the earlier inputs.

## Workflow follow-up

- After implementation checks, archive and sync the deltas under the repository workflow.
- Leave the result uncommitted at the user's request.
