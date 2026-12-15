# Equipment projection for research runs

The optional `gear_projection` step compiles equipment parameters in `run-game-built`/`batch-game-built`, preserving caller and native source receipts. The [build projector](native-build-projection.md) validates static loadouts; the [refinement reader](weapon-refinement-values.md) resolves native parameters.

## Supported effects

The supported owner, scope, values, triggers, units and lifetimes for `native_mind_royale_curve_v1` and `native_mind_royale_fireflies_solo_v1` are documented in [Mind Royale](../weapons/mind-royale/passive.md) and [Fireflies](../sets/fireflies/passive.md). These policies run in built research scenarios. Strict execution rejects research gear projections.

## Compilation and receipts

Check actor/build identity, weapon group, selected refinement, equipped set/shape conditions, level and initial vitals before projection. Resolve exactly the policy's named native parameters with their declared percent hints. Additional unknown parameters, duplicate proc configuration, unsupported wearer/scope and mismatched equipped identities fail. Parameter unit conversion must be exact: resource units integral, seconds converted to positive integral microseconds, and all values/deadlines representable. Never round unresolved units into supported inputs.

Replace an existing matching proc at its original position or insert it once; retain `replaced_proc:null` for insertion. The receipt preserves actor slot, item identity, refinement where applicable, old and new configurations and the native parameter report. The Mind Royale receipt sets `runtime_execution_validated` to `true` for its modeled cast trigger. The separate Fireflies receipt sets it to `false`. Neither flag establishes native execution parity. Other caller proc hypotheses and static/action projection assumptions retain separate identities. Compilation never mutates caller inputs.

`batch-game-built` compiles the same receipts once, hashes the canonical scenario including projected proc values and executes the requested seed/timing rows without a pilot. Failure/statistics follow the [built batch contract](../../../openspec/specs/source-bound-batches/reference.md). Every output retains incomplete quality and `game_dps_computed:false`.

## Consumers and verification

[Mind Royale example](../../../examples/native-gear-built-game-research.json) and [restricted Fireflies example](../../../examples/native-fireflies-built-game-research.json) deliberately replace caller parameters. The owner tests exercise source replacement and reached proc behavior.

Record unresolved native applicability in the matching [equipment owner](../weapons/README.md) or [shared evidence reference](evidence-applicability.md).
