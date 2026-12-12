# Design

## Context

No prerequisite change. Evidence comes from `49f1a8b`.

Save the following as `cache/index.nte`. Use `python tools/cargo.py run -p ntesim-cli --locked --offline -- compile-script cache/index.nte` and the real `compile_source` client in `web/tests/wasm_contract.test.mjs` on identical text and matching engine hashes.

```text
options duration=5;
mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
target hp=100000000 def=0 resist%=0; active mint;
incoming mint at=1s damage=1000 source=4294967296;
mint attack;
```

Also replace `mint` with `hathor` throughout and replace the incoming line with `dummy proximity at=100ms in_proximity=true target=4294967296;`.

Before the fix, matching builds (engine SHA-256 prefix `93ed50595642`) reproduced the alias for both `4294967296` and `4294967295+1`. Native reported `Unknown target 't4294967296'.` at the literal or the plus operator. WASM set `incoming_dummy_sources[0]` and the proximity event's `target_index` to 0. Both rejected `t4294967296` at the identifier, but WASM reported malformed syntax while native reported the unknown target.

## Goals / Non-Goals

Use the declared dummy count. Keep defaults, duplicate-field diagnostics, actor binding, identifier-only action targets and exact expression evaluation. No JavaScript target logic.

## Decisions

In `crates/content/src/dsl/{dummy,incoming}.rs`, both declaration compilers narrow a safe integer with `as usize` before checking range. Move declaration reference resolution beside `action_parameters::target_name`. Parse canonical tN in a fixed-width unsigned domain, preserving canonical spelling checks. Validate numeric values and named indices against count before checked conversion to usize. Keep the original value and expression location in errors. Do not feed numeric expressions into `action_parameters::target`, whose grammar is narrower.

## Risks / Trade-offs

A native-only regression test still passes with a truncating cast → extend actual wasm32 compilation parity on the two declarations. Keep 0, t0, the first absent index, malformed names, fractional and negative inputs as controls.

## Migration Plan

Land the focused change and its checks together. Revert that unit if the acceptance comparison fails. No data migration or compatibility path is required.

**Luna skipped** — The change is confined to the named call sites and direct checks cover the decision.

Use repository fixtures and the reproducible inputs described here. No game client access, gameplay sessions, video or manual calibration.
