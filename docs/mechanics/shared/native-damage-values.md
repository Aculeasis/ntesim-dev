# Native damage coefficients

`damage-values REQUEST.json` binds
explicitly selected native damage rows and an explicit array coordinate to
audited evidence. It does not schedule hits or compute game damage/DPS.
This supplies scalar evidence for the [S1 review](../characters/mint/build-candidate-context.md) and Q1;
all gameplay execution claims remain INCOMPLETE.

For the way these values enter research actions see [packet selection](native-action-projection.md#packet-selection-and-coefficients). Each [character](../characters/README.md) defines the sequence of delivered hits.

## Request and source binding

The schema-1 request requires `content_id: ntesim-current`, a
`character:native_id`, one configured `ability_id`, 1..64 distinct explicit
`effect_ids`, and a nonnegative integer `array_index`. Unknown fields fail.
The coordinate is **zero-based native array indexing**, not a purchased or
effective skill level. There is no implicit level conversion, awakening
bonus, interpolation, or default coordinate.

The CLI resolves the selected rows from the [typed Rust damage constants](../../../crates/data/src/native_damage/), using the same packet IDs as the character cards. Damage coefficients use integer millionths. The original `DT_SkillDamageData` export remains cache-only.
Consumed action identities and purchase prerequisites come from typed Rust
`character_actions`; the original configuration export is cache-only.
Typed character definitions and action
ownership must match. Damage IDs use the existing checked ASCII
native lookup, and duplicate canonical selections fail. The CLI checks
`GAName` in the typed row and retains selection order. The
[owner packet projector](native-action-projection.md#reviewed-owner-packet-identities)
also accepts declared child relationships.

Some typed rows carry a modeled owner. For example, `GAName = None` for
`GE_Reaction_3_new_1057_Damage`. The typed row binds
[Akane's Perfect Pitch](../characters/akane/action-damage.md) to
`GA_Akane_Skill`. Its constant ATK rate is 1.5 at all thirteen coordinates.
The typed binding alone cannot establish that casting the Skill triggers
this packet.

`GAName` alone does not prove an owner branch is executable. Retained rows
serve existing dispatch, Support or explicit packet/callback boundaries;
an unsupported branch still diagnoses before execution. Source-only test
and unconsumed candidates are omitted rather than offered as runtime content.
Effect-class asset paths and mapping indices are omitted: no simulation
consumer used them. Their original export and source identity remain cache-only.
Damage row identity and `GAName` ownership still bind each selected coefficient.

## Damage categories

Common packet categories include `A` (Normal, hold, branch and switch), `E` (Skill), `Q` (Burst), `H` (Support), `X` (plunge) and `Z` (Critical Riposte). Use the packet's category even when it differs from the initiating action.

## Values and unknowns

Each selected row reports the typed damage type and category and exact nonnegative
fractions for `ChargeAdd`, `UnbalValue` and `FixedCritRate`.
The scalar report omits `HeterochromeAdd`, `StroyBlanceGERate` and destruction/impulse fields. The [Cycle model](cycles-and-break.md) consumes eligible `HeterochromeAdd` values independently.
Every value of the selected `AtkRateBaseArray`, `DefRateBaseArray` and
`HPRateBaseArray` is checked before selecting the coordinate. Missing,
malformed, negative or overflowing values fail. Nonempty arrays require an
in-range coordinate; no fixed array length is assumed. A declared empty
array reports `declared_empty` and a null selected value, not zero damage.

The unbound `GACost`/`GAStrengthCost` source observation is omitted: no
simulation consumer used it. The original table and source identity are
cache-only. Executable action costs remain owned by the existing owner and
scenario rules; omitting a source observation does not make an action free.

At array coordinate 7, the bundled Mint skill row
`GE_Player_Mint_Skill1_Damage_New` has `AtkRateBaseArray = 771/500 = 1.542`,
`ChargeAdd = 49/20 = 2.45`. The raw row also records `HeterochromeAdd = 41/10 = 4.1`.
`GE_Player_Mint_UtraSkill1_Damage_New` has `AtkRateBaseArray = 2273/1000`.
The cache-only cost evidence records ultimate cost 100 and strength cost 0;
the skill has no cost row. These historical source fields are omitted from
the runtime package and reports.

The earlier `DT_GlobalValueMintData.Mint_Skill_1_1` curve gives 127 at
coordinate 8. That is a different serialized curve from the damage array.
Neither this difference nor the similar coordinate numbers establish patch
conflict, percentage units, runtime level dispatch or formula application.
Do not substitute the display/global curve for the damage row or infer that
purchased skill level 8 necessarily selects array coordinate 7.

Reports preserve typed source IDs and pointers, the original request hash,
engine version and engine source fingerprint. `reached_by_action`,
`hit_count` and resource recipients remain null.
`quality: incomplete`, `status: INCOMPLETE`,
`combat_adapter_complete: false` and `game_dps_computed: false` are explicit.
Release/hotfix/decoder applicability, delivery, geometry, capture/crit,
rounding and clocks remain separate evidence requirements. Exit 0 confirms
report generation; invalid requests or evidence exit 1.

## Verification and reproduction

See the [runbook examples](../../RUNBOOK.md#structured-research-examples) for native invocation.

[The scalar Rust tests](../../../crates/data/src/constants/damage_values/tests.rs) check row binding, coordinate selection and invalid requests.
