# Weapon refinement parameters

`weapon-passive-values REQUEST.json` binds an explicit native weapon ID and T1–T5 to [typed refinement definitions](../../../crates/data/src/weapon_refinements/definitions.rs) and [typed weapon curves](../../../crates/data/src/weapon_curves/curves.rs). To resolve a tier, use the [example request](../../../examples/weapon-passive-values.json) with the desired native ID and refinement. When reading Rust, start from the Arc's [item definition](../../../crates/data/src/weapon_definitions/definitions.rs) to find the refinement pack, then look up its ordered parameter IDs and curves. The command does not execute passives or establish released equipment availability. Original `DT_ForkUpgradeStarDataTable` and `CT_ForkBuff` exports remain cache-only.

[Weapon cards](../weapons/README.md) describe which events apply the selected values. [Weapon progression](weapon-progression.md) covers base stats independently of refinement.

## Binding and selection

Schema 1 requests use `ntesim-current`, one `weapon:native_id` and refinement 1–5 within the item limit. Native FName lookup is case-insensitive and rejects ambiguous table identities. The weapon's `UpgradeStarPackID` selects exactly the requested refinement row. Each ordered `DataList` entry retains its source pointer and `bIsPercent` hint without dividing or otherwise converting the value. English description text/keys remain available for owner guards and reports. Unused buff-class arrays/flags, costs, titles and localization fields are omitted; raw source-language report echoes are removed. Actual buffs execute through their Rust owners.

`CT_ForkBuff` stores sparse linear keys. For each legal integer refinement T, use the key at T or interpolate between its neighbors. For example, `buff_Elyms_AtkUp` has 0.15 at T1 and 0.2625 at T4. T2 gives 0.15 + (0.2625 − 0.15) / 3 = 0.1875 in native units. The simulator assumes the requested tier is the curve coordinate. The native runtime consumer remains unverified.

The typed table stores integer-tier samples in ten-thousandths and uses `RCIM_Constant` between equal endpoints of flat curves. Receipts identify the selected key, index, mode and pointer in `table:typed_weapon_curves`. An exact typed key can represent a value interpolated from the client. Explicit research overlays supply their own rows. The reader accepts exact coordinates and supports an interior coordinate only in Constant mode, where it selects the preceding key. It never extrapolates or fills missing rows from the baseline.

[Tears Beneath the Mask](../weapons/nest-bird/passive.md) also consumes the unlisted `buff_NestBird_down` and `buff_NestBird_CD1` curves. The reduction stays signed until the owner converts its magnitude. The unused CD2 curve stays outside the typed table.

The generic parameter reader requires a nonempty curve, strictly increasing unsigned integer coordinates and nonnegative exact scalar values for every key. Missing curves, duplicate or non-ASCII parameter IDs and malformed percent hints fail closed. At most 32 listed parameters are supported. An empty list can still have passive behavior. The CLI limits request bytes to 1 MiB.

The [Mind Royale owner card](../weapons/mind-royale/passive.md) explains why its listed values mean Energy points and seconds, and when its passive consumes them.

## Reports, verification and quality

The CLI binds the exact request SHA-256, engine version and engine source fingerprint. Definition/curve constants are typed Rust inputs. Exit 0 means the listed parameter values resolved successfully; status remains `INCOMPLETE` with `quality:incomplete`, `game_dps_computed:false`, `passive_adapter_complete:false` and `release_status:unverified`. `listed_parameters_resolved:true` refers only to the DataList, not complete effect dependencies or behavior.

See the [parameter projection tests](../../../crates/data/src/constants/weapon_passive_values/tests.rs) for sparse curves, bounds and invalid source data.

Native release status, actual curve consumer, units/percent semantics, triggers, recipients, refresh/ICD, resources, clocks, off-field behavior and stat application remain unresolved. This numeric binding closes none of the full passive, adapter or strict Reference guide gates.
