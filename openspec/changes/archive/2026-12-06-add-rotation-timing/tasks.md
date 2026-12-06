# Tasks

## 1. Live timing

- [x] 1.1 Parse the rotation policy and select the existing recovery path. Verify the default, recovery timing, delayed and guarded inputs, explicit windows, invalid values and native replay with focused source and option tests. Document the option in the DSL reference.

## 2. Studio

- [x] 2.1 Expose the policy in Settings using normal inspection and source editing. Verify implicit Normal and round-trip source edits through WASM.

## 3. Integration

- [x] 3.1 Review the stable diff and pass `python tools/checkpoint.py run`.

## Workflow follow-up

- Archive the completed change, verify the synced specs, and confirm the final tree with the checkpoint before committing.
