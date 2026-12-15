# Weapon level and breakthrough stats

`weapon-stats REQUEST.json` resolves base stats, progression and refinement identity from current typed constants.

The [combat formula contract](damage-and-stat-zones.md) owns stat units and zone composition. Weapon base ATK joins character base ATK; additive secondary stats join their corresponding stat sums. Refinement parameters do not become unconditional or independent multipliers.

For passive effects see the [weapon index](../weapons/README.md) and [refinement parameters](weapon-refinement-values.md).

## Input and interpretation

All fields in [the request example](../../../examples/weapon-constants.json) are mandatory: `schema_version: 1`, `content_id: "ntesim-current"`, `weapon_id: weapon:NATIVE_ID`, integer `level` (1..80), `breakthrough` (0..6) and `refinement` (1..5). Unknown fields, booleans, invalid ranges, unknown identities and unsupported packages fail. Native ASCII row references use case-insensitive lookup and return the canonical frozen ID; ambiguous case aliases or non-ASCII table keys fail rather than guessing FName semantics.

Each in-memory research overlay validates against its own schema and replaces its baseline in full.

| Source | Evidence ID | Consumed fields | Omitted fields |
| --- | --- | --- | --- |
| `DT_ForkItemData` | [`typed_weapon_definitions`](../../../crates/data/src/weapon_definitions/mod.rs) | Identities, display aliases, rarity, groups, progression packs and limits, exclusive owners shared by metadata and owner checks | Inventory, acquisition, source-only localization, artwork and models |
| `DT_ForkUpgradeData` | [`typed_weapon_upgrade_levels`](../../../crates/data/src/weapon_upgrade_levels.rs) | Modifier pack per level (1–80) in each referenced group | Unreferenced rows and `NeedExp` |
| `DT_ForkBreakthroughData` | [`typed_weapon_breakthrough`](../../../crates/data/src/weapon_breakthrough.rs) | Modifier pack and cap per stage (0–6, caps 20/30/40/50/60/70/80) | Currency and materials |
| `DT_ForkModifyData` | [`typed_weapon_modifiers`](../../../crates/data/src/weapon_modifiers/mod.rs) | Unconditional additive ATK from level and stage, secondary stat from stage | Unreferenced level packs and `SortKey` |
| `DT_ForkUpgradeStarDataTable` | [`typed_weapon_refinements`](../../../crates/data/src/weapon_refinements/mod.rs) | Row identity and provenance, ordered parameter names, percent hints and English descriptions for passives | Unused buff references, flags, costs, titles and source localization |

Level ATK is an integer. Explicit zero ATK stays present. Secondary stats use exact ten-thousandths of native units, including BI in points. Unsupported operations, conditions and malformed scalars fail validation.

The `ApplyGroupType` match controls equipping. In `DT_ForkItemData.ElementData`, the `ExclusiveCharacterIDArray` entries for `fork_exe` and `fork_elyms` identify Exe and Elyms. The linked `ExclusiveDesc` keys `forktips_13` and `forktips_12` describe weapon skins in both English and Chinese. These IDs appear in build evidence and impose no additional combat restriction.

Add the level pack to the selected terminal breakthrough pack once each. Historical breakthrough packs are prior states and are never all summed. Refinement changes the selected row and passive parameters, while these constant stats stay equal. For Dotted Horizon at level 20, `Fork_rank5_1_lv20` gives 128 ATK. Selecting `fork_exe_rank5_stage0` yields 128 + 0 = 128 ATK and 0.192 CRIT DMG. At the same level after breakthrough, stage 1 gives 128 + 26 = 154 ATK and 0.24 CRIT DMG. At level 80, stage 6 gives 416 + 154 = 570 ATK and 0.48 CRIT DMG.

Unknown/missing values, conditional modifier packs, unsupported operations, negative constants and checked arithmetic overflow fail explicitly. Values remain in native property units, with no display percentage conversion or rounding. Numerator/denominator strings preserve exact sums over the normalized JSON number representation parsed by serde_json. This does not claim to recover a native binary float's original precision. The frozen selected values fit this contract; future schemas need separate reviewed support.

The level cannot exceed the selected breakthrough's maximum or the item's declared limits. Full progression legality, character compatibility and release availability still need the complete build/release contracts. A stat preview does not certify that every lower-level/higher-breakthrough request is obtainable in game.

## Output, provenance and limits

Reports have `kind: weapon-constants-v1`, `schema_version: 1`, canonical weapon identity, explicit progression selection, exact `attributes`, the two selected modifier steps, the selected refinement row and six row evidence receipts. Each receipt supplies source ID, table, canonical row and escaped JSON pointer. Source-only buff-class arrays and their static build/team report echoes are removed; gameplay buffs remain owned by Rust adapters. Static reports keep explicit unvalidated-passive status, including with empty listed parameters.

The CLI binds the exact request SHA-256, engine version and engine source fingerprint. Evidence points to the typed rows consumed by the projection.

Quality stays `incomplete`, release stays `unverified`, and `passive_adapter_complete` and `full_build_legality_checked` stay false. This command cannot authorize a strict game run, calculate DPS, select optimal gear or establish weapon release from table presence.

Exit 0 means the requested constant-data compilation succeeded, while its gameplay quality remains incomplete. Invalid schema/requests, integrity failures or unsupported constant rules exit 1 before a report is printed. Strict scenario validation retains its independent rejection of absent adapters.

## Reproduction and checks

See the [runbook examples](../../RUNBOOK.md#structured-research-examples) for native invocation.

See the [weapon projection tests](../../../crates/data/src/constants/weapon/tests.rs) for progression and validation.
