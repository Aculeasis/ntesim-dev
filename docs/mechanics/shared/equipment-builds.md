# Authored console stats and equipped set effects

The public build artifact is the shared NTE script. Enter totals from an existing layout or the [console planner](#planning-a-console) with [`add stats`](../../NTE_DSL.md#additional-stats). The script compiler does not infer a layout or add module stats and specialization automatically. See the [authored build requirements](../../../openspec/specs/runtime-content/spec.md#requirement-authored-console-stats).

`cartridge count=2/4` activates the corresponding set effects, including static stat bonuses. Do not also include those set bonuses in authored additions. Dynamic effects remain owned by their [set mechanic](../sets/README.md).

Party-dependent bonuses use the complete script roster before initial HP is set. For example, [A Time Will Come](../weapons/koinobori/passive.md) at T1 gives level 80 Adler in the [three-element script](../../../examples/koinobori-shield-cycles.nte) 14,302 × 1.10 = 15,732.2 HP, rounded once to 15,732. Replacing Zero with Sakiri leaves two elements and 14,302 HP. A standalone character preview has no party and excludes the conditional bonus.

## Planning a console

The optional [native planner](../../RUNBOOK.md#console-planning) uses
[typed geometry and specialization data](../../../crates/research/src/console/data.rs)
to prepare script additions. The [Team list tables](../../../presets/studio/teams.md#console-specialization)
identify the client sources and show how to count the fitted modules.
Every required piece also counts toward
specialization if its size matches. The layout assumes all 20 cells are unlocked
and uses only the listed shape orientations. Repeated shapes assume separate
copies, as seen in `DT_TrialEquipmentSlotsDataTable` for Nanally and Zero.
Zero uses the shared `EquipmentSlots_Female` board for both avatars.

At level 20, orange `CT_EquipmentBaseAttribute` rows for `AtkAdd` and
`HPMaxAdd` scale with size at 21 ATK and 280 HP per cell. The
[stat calculation](../../../crates/research/src/console/stats.rs) adds optional
cartridge mains and comparison rolls independently. Inventory, roll availability
and the best DPS allocation remain outside the search.

## Puka Boot Camp

Set the team level once with `options duration=120 puka=20;`. Exclude training from each character's `add stats` totals to avoid counting it twice.

`DataAssets/DataAssetSet/Tycoon/DT_TycoonPukalandTraining.AttributeID` selects `None` at level 0 and a single `PukalandTraining_1` through `_20` row at higher levels. Each row in `DT_PukalandTrainingModifyData` has an empty condition list and additive modifiers. The [typed rows](../../../crates/data/src/puka.rs) store flat ATK, DEF, HP, Cycle Intensity and Break Intensity in points and the two critical fractions in thousandths. At level 20 a character with 1,000 base ATK and +30% ATK reaches 1,000 × 1.30 + 28 = 1,328 ATK. A 5% critical rate becomes 7.5%.

Section 5 of `ST_GameplayDec.TycoonGameplay_Dec` limits bonuses to deployed characters in both English and Chinese. We include off-field party members. The single pack per level and repeated values across adjacent levels support using the selected row as the cumulative total. For example, levels 1 and 2 both grant 2 flat ATK, so a level 2 script grants 2 ATK per member. The script supplies the attained level directly and skips City Tycoon unlocks and Fons costs.

## Static build report

`build-stats REQUEST.json` compiles character and weapon constants, authored console stats and declared set effects. Filesystem loading and package auditing belong to the native CLI; Rust owns stat composition. Its static report does not by itself establish complete passive or gameplay coverage.

## Internal static-build transport

`build-stats` and equipped research adapters use a strict request with `schema_version`, `content_id`, `character_id`, `weapon_id`, `weapon_tier`, `set_id`, `set_count` (0..4) and optional `additive_attributes` of exact rational receipts. Character/weapon level and breakthrough may be declared explicitly; supported defaults are level 80, breakthrough 6.

The compiler combines typed character constants, weapon constants, explicit additions and reached 2-/4-piece set packs. Authored `MagBase` and `UnbalIntensityBase` receipts represent flat Cycle and Break Intensity points, respectively. A zero innate Cycle Intensity can be absent from the character report. In that case the full authored amount still contributes.

The shared [damage and stat zones](damage-and-stat-zones.md) combine weapon ATK with character base ATK and sum percentages before adding flat ATK. For example, 1,094 base ATK with +50% ATK and +100 flat ATK gives 1,741 ATK.

The twelve [typed set definitions](../../../crates/data/src/set_definitions.rs)
preserve 2-/4-piece thresholds, static pack references, null buffs and the exact
buff paths checked by owner projectors. English titles/descriptions serve
Studio aliases and tooltips through its catalog export. Source localization
metadata, game icons and relive flags stay cache-only. Only the planner needs
module geometry. Definition evidence uses
`table:typed_set_definitions`; explicit test/research overlays remain separate.
Diabolos and Street Boxer four-piece effects use their owner projectors and
runtime handlers. Street Boxer's unconditional `Lakshana_4_1` crit fraction is
also compiled once into static `CritBase` at four pieces, with its exact typed
parameter evidence. The [Street Boxer](../sets/street-boxer/passive.md)
window adds a separate `Lakshana_4_2` bonus to that baseline. Raw legacy
requests without a compiled baseline receive both contributions at runtime.
Unused source asset paths remain omitted.

Static set packs come from [consumed typed Rust modifiers](../../../crates/data/src/set_modifiers.rs).
Exact hundredths preserve fractional bonuses without binary-float conversion.
Only packs referenced by supported sets are retained; unused rookie packs and
the original `DT_EquipmentModifyData` export remain cache-only. Receipts identify
`typed_set_modifiers`; explicit modifier overlays retain separate provenance
and validation, including zero, missing rows and conditional-pack rejection.

Implemented dynamic set parameters come from [typed single-key values](../../../crates/data/src/set_parameters.rs).
Their provenance is `typed_set_parameters`; source `CT_Equipmentbuff` is
cache-only. The common projector preserves exact coordinate-one values while
each owner interprets ratios, stack counts and seconds and enforces its unit
bounds. Explicit overlays do not fill their missing rows from the baseline.

Unknown stats, retired layout/allocation fields, invalid identities/progression and set counts above four diagnose. Authored console additions cannot replace character/weapon base stats. Additive set packs must explicitly have empty conditions and supported operations. A four-piece proc below count four is rejected; an unequipped four-piece effect is not installed.
