# Native, WASM and Worker calibration

[Build current artifacts](RUNBOOK.md#browser-and-wasm) first.

```sh
node tools/web.mjs test web/tests/source_calibration.test.mjs
node tools/web.mjs verify-trials --out cache/verification/browser-trials.json
```

[Source calibration](../web/tests/source_calibration.test.mjs) compares the CLI, direct WASM and Studio Worker on [continuing baselines](NATIVE_BASELINES.md) with two contiguous seeds. It checks compilation, executed inputs, ordered events, selected-seed replay, aggregates, JSON and CSV exports, comparison failures and Unicode/CRLF diagnostics. Host timing and throughput vary.

`verify-trials` measures fixed and random live source trials against direct WASM. Use [Chrome](BROWSER_PERFORMANCE.md#reproduce) for UI and resource measurements. Agreement covers the tested artifacts. [Independent formula checks](../openspec/specs/calibration/reference.md) assess the model.
