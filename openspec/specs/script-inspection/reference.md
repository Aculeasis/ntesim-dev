# Rust script inspection and diagnostics

[Requirements](spec.md) · [CLI examples](../../../docs/RUNBOOK.md#current-cli-examples) · [WASM transport](../wasm-transport/reference.md)

## Inspect without running a rotation

CLI `inspect-script SCRIPT.nte` and WASM `inspect_script({source})` return `{party, diagnostics}`. Rust parses the whole script and validates bindings and configuration without lowering or executing the rotation. Syntax, binding or configuration errors yield a null party. An absent rotation, unbounded loop or later lowering failure can still permit inspection.

[PartyInspection](../../../crates/content/src/dsl/inspection.rs) returns the following data.

- `schema_version=1`, `content_id`, zero-based `active_actor_index` and `actors` in authored slot order.
- Each actor's zero-based `slot`, canonical `character_id`, declaration `loc`, `level`, `max_level`, explicit awakening selection, three purchased `talent_levels` in Normal/Skill/Burst order and separate `purchased_qte_level`. Inspection checks progression for all four purchases, including unused abilities. An invalid purchase points to its level expression on the character declaration.
- Optional `gender` on Zero records explicit `male` or `female`. Omission leaves the field absent and selects male in combat.
- Optional `weapon` (`id`, effective declared/default `level`, `max_level`, `refinement`) and `set` (`id`, `count`); absence is null. The Contemplative Cat weapon includes the authored integer `fons` when set, including zero. No character/equipment names, descriptions, catalogs or asset payloads are embedded.
- `static_stats` carries the same ATK, HP, DEF, crit, damage, healing, shield and intensity fields as native execution. Omitted zero fields use their serde defaults. Exact `Ratio` values use [fraction strings](../wasm-transport/reference.md#json-integer-preservation). Rust settles integer HP and DEF. `charge_efficiency` is the full multiplier.
- Optional `static_stats.combat_modifiers` carries permanent authored Attack, Skill, Burst and Summon damage bonuses, common resistance penetration and sparse `channel_penetration` overrides. These are separate from native attribute decomposition and unconditional damage totals. Channel keys match target resistance identities; explicit zero overrides remain present.
- `build_decomposition`: typed native attribute contributions from character,
  weapon, set, authored additions and unconditional character/weapon passives.
  Contributions add in order; a base override replaces its preceding attribute
  sum. Exact attribute totals and pre-quantization ATK/HP/DEF reconcile with the
  compiled static stats. Canonical attribute IDs and source kinds carry no display
  names or localized descriptions. Conditional runtime effects are excluded.
- `initial_hp`, `initial_energy`, `energy_capacity` and `initial_cycle` describe the starting build. [GameInitialResources](../../../crates/content/src/simulation/model/resources.rs) holds the [owner overrides](../../../docs/NTE_DSL.md#initial-parameters) in `initial_resources` before combat-entry grants. Omission leaves an empty map. Explicit zero survives.
- `additive_stats` maps canonical stat and combat-modifier IDs to exact authored totals. `unmodeled_attribute_ids` identifies attributes without modeled effects.

Static stats already include authored additions and unconditional equipment effects once. Runtime owns timed, conditional and team effects. Studio formats the supplied values without reapplying equipment or inferring combat outcomes.

## Compile and retain valid party information

Native `compile-script` and WASM `compile_source` return `SourceCompileResponse { compiled, party, options, diagnostics }`. Both use one parsed configuration. Successful compilation supplies the same party as inspection. If configuration succeeds but rotation validation fails, `compiled` is null, `party` and effective typed `options` remain available and diagnostics explain the failure. Configuration failure leaves all three null. A retained party never authorizes running a failed compilation. Native `validate-script` and WASM `validate_source` return diagnostic arrays.

[CompiledOptions](../../../crates/content/src/dsl/options.rs) records `trials`, `seed`, `crit`, `stop`, `relative_duration_us`, input and swap delays in microseconds, their declaration flags, optional workers and stamina. `duration_specified` distinguishes authored duration from omission. In victory mode the safety limit governs `.duration` even when the script supplies a duration. Artifact loading verifies options, party and executable identity against source.

WASM `weapon_choices` takes `{source, slot}` and returns `{choices, diagnostics}`.
For an inspectable party, `choices.ranks` maps every weapon in the actor's
group by canonical ID to S, A or B (orange, purple or blue). Rotation inputs
do not affect these choices or prevent unequipping. Failure to inspect the
configuration or an invalid slot yields null choices and diagnostics.

WASM `edit_character_build` takes `{source, changes}`. The complete editable
build in `changes` contains `slot`, `level`, `max_level`, `awakening`,
`talent_levels`, `purchased_qte_level`, `additive_stats` and the inspected `weapon`
and `set` objects or null to unequip. Supply `gender` to change Zero's avatar. Omit it to preserve the original choice. Supply the complete additive map with the
same canonical keys and reduced nonnegative ratios as inspection. An unchanged
map preserves authored expressions and line grouping. A changed map replaces
the selected character's additions with one declaration, retaining explicit
zero. An empty map removes all of that character's stat declarations. Rust
resolves equipment IDs, preserves comments and unrelated source, and verifies
the resulting build through configuration inspection.
Success returns the new source with empty diagnostics. Invalid edits return
null source and diagnostics. Neither editing operation executes the rotation.

WASM `edit_script_options` edits parsed configuration ranges without lowering or
executing the rotation. Syntactically valid live loops and rotation preflight
errors remain editable. Edits use UTF-16 expression ranges. Preserve unchanged expressions except for
delay literals normalized from microseconds to milliseconds and removal of
explicit normal timing. Blank duration removes the optional declaration in
victory mode. Time mode requires duration. All candidate
configuration changes validate atomically, preserving unrelated source text.

`CompiledSourceProgram` retains schema/engine/source-build identities, the exact source and work limits, requested trial count and canonical initial scenario. Its command list is empty: actions and live control flow execute per trial, rather than being unrolled into timestamps. Compilation checks bindings, configuration, supported action models and closed scalar wait/repeat inputs without executing loops or sampling RNG. Dynamic arithmetic, admission and nonprogress errors remain runtime diagnostics.

Native `run-compiled-script FILE.json` and WASM `run_compiled_source` consume the entire successful compile response. They reject failed compilations, schema/engine identity mismatches and scenario/trial/party metadata inconsistent with the authored source. They prepare the source under its saved work limits and use the same live runner as `run-script` and `run_script`.

## Source diagnostics

Diagnostics are typed `Diagnostic { code, message, loc }`. Frontend codes are `lexical`, `syntax`, `binding`, `configuration`, `evaluation`, `arithmetic`, `work_limit` and `action_limit`. Live execution additionally distinguishes `event_limit`, `admission`, `horizon` and `energy_gate`. Messages are human-readable; consumers use codes and coordinates without parsing text. Every location uses one-based `line`/`column` and zero-based UTF-16 `offset`/`length`, matching browser editors. CRLF and supplementary Unicode before a token preserve correct positions. EOF may have a zero-length range.

Source execution retains `failure_context { occurrence_index, command_index }` alongside `diagnostic`. Repeated ranges have distinct occurrence indices; a rejected implicit switch points to its actual native command. An expression/work/input-budget failure before yielding another input uses the attempted next occurrence index and no command. Admission details remain typed in `report.rejected_action`; an event-budget stop retains `report.limit_reached = {kind: event_count, limit}`. Neither a failed admission nor an exhausted work budget inserts elapsed wait time. A terminal safety-horizon/global drain failure without a current input points to the actual options declaration.

The frontend can return the first syntax or configuration error or several binding errors. File/JSON-envelope errors are adapter failures without an invented script line.

The scheduled `compile_script` response maps lowered commands and events to `actionLocations` and `incomingDamageLocations`. Live [source execution](../script-execution/reference.md) records each actual occurrence. See [runner diagnostics](../combat-execution/reference.md#waiting-and-idle-diagnostics).
