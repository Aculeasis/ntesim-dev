## 1. Source execution

- [x] 1.1 Add both delay choices to live source admission and document the DSL timing model. Verify exact option parsing, explicit and implicit switch timestamps, first presses, local delay and native replay in the existing Rust tests.

## 2. Studio

- [x] 2.1 Update Rust Settings edits, compiled option types, and the Studio Settings fields. Verify exact decimal round trips, independent zero removal and invalid input handling in the existing Settings checks.
- [x] 2.2 Verify native, WASM and Worker parity for a source with both delay options and an implicit switch in the existing source calibration suite.

## Workflow follow-up

- Review the diff and run `python tools/checkpoint.py run` before archiving.
- Synchronize and archive the change, then validate the archived change and checkpoint the final tree.
