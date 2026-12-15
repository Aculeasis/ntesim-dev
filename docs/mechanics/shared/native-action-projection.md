# Action projection for research runs

The optional `action_projection` in `examples/native-built-game-research.json` extends [research build-to-run binding](native-build-projection.md). The policy `native_atk_coordinate_v1` binds consumed damage and action tables. Omitting the projection preserves caller action coefficients. `run-game-built` binds the combined request and engine identity.

## Packet selection and coefficients

For every ability invocation, the existing native damage-values compiler checks character configured-action membership, effect GAName ownership and the explicit zero-based array coordinate. The projection replaces the manual ATK rate with the exact selected `AtkRateBaseArray` receipt, without display-float conversion. Ability/effect IDs become canonical. Per-command receipts preserve the old rate, new rate and full source-bound damage report. Switch/wait commands retain their caller data. At least one invocation is required when the projection is enabled. Scenario action count is checked against the execution budget before compiling builds.

The shared projector preserves native ATK/DEF scaling and the [Fadia](../characters/fadia/action-damage.md#damage-and-resources) HP packets admitted by the kit, including Existence, Agony to Euphoria and Lilith follow-ups. A single nonzero term keeps its scalar stat/rate representation. Multiple nonzero terms compile to exact `mixed` ATK/DEF/HP weights and a whole-base rate of one; `compiled_atk_rate` retains the ATK component. Other HP owners still diagnose. A selected literal zero remains executable with its selected stat; an empty array remains `declared_empty`/null in source receipts and cannot establish a zero coefficient. If another term is nonzero, explicit zeros do not mask it. A row with no selected supported scaling coordinate diagnoses. Fixed-crit overrides require the declared probability model; packet damage channels retain their native identity independently from the actor's element. Unknown IDs and invalid coordinates fail before execution. These capability limits do not assert game rules.

Mixed weights survive preview profiling, action-list compilation, scenario export and native replay. Source-overlay counterexamples at coordinates 0/7/12 produce bases 380/780/1080. The fixture has 1000 ATK and 500 base DEF, and Mint's 20% entry bonus brings live DEF to 600. The selected DEF weight is 0.3 at each coordinate.

## Multiple targets and validation

Shared primary-AoE expansion copies the admitted packet's exact weights,
metadata, time and parent to every living eligible recipient. Only the target
and causal sequence differ; all copies share one energy opportunity. It does
not recompile secondary recipients from baseline coefficients after an explicit
source projection selected different weights.

Action-list projection is transactional. A late packet, skill selection or strict-policy failure leaves every original coefficient, coordinate and action identity intact. Retrying after correcting the input produces the same compiled scenario, receipts and seeded native report as a fresh compile.

This binds serialized coefficients, not gameplay reachability. Purchased skill level to array coordinate, passive/awakening modifications, dispatch/geometry/hit count, percentage/unit interpretation, costs/resource recipients and timings remain unresolved. Unconsumed source cost observations are omitted; caller energy costs remain explicit and are never inferred from absence. ChargeAdd, UnbalValue and FixedCritRate remain exact; executable application belongs to their owner policies. HeterochromeAdd is retained only for reached owner Cycle consumers and their explicit overlay checks; unbound values and StroyBlanceGERate stay cache-only. The all-hit element hypothesis and research crit/proc hypotheses remain separate explicit choices. This scalar projection does not establish gameplay completion; pending A/B/C/R/E work is scenario-specific.

## Talents, timing and action tags

Native build and runtime talent projection use the same typed coordinate and
resonance rules. Native ability identity stays separate
from effective talent coordinate: Baicang's triggered Words retain the configured
Burst slot, tags and evidence while their coefficient captures the effective
Burst talent. Their binding records an owner child rather than a new cast.

Reached Daffodil ordinary clock packets also expose exact typed HeterochromeAdd
through the separate shared Cycle ledger: one chain33.196, ordinary Skill10.098,
Echoes10.100, Finale0. AoE recipients do not multiply a causal opportunity;
Cycle efficiency, carry, cap and overflow stay independent of Ultimate Charge.
Unreached Branch/Entry Cycle values remain cache-only until their owner bindings.

The model `ability_index.primary_action_role_v1` maps
`DT_CharacterAbilityConfig.CharacterAbilityList[].Value.AbilityIndex` values
`1`, `2`, `3` and `4` to Normal, Redirect Skill, Ultimate and QTE, respectively.
The mapping supplies the input role. Timing, reachability, costs and weapon
triggers have their own rules and evidence.

Native action tags default to [typed consumed constants](../../../crates/data/src/ability_tags.rs). Native categories and absent rows remain independent
of `AbilityIndex` input roles. See [Chaos](../characters/chaos/action-damage.md#evidence-and-limits)
for the current Skill and Burst tags. ASCII case
aliases resolve without rewriting native row IDs, including `GA_lacrimosa`.
Evidence names
`typed:ability_tags` and hashes only consumed tag fields. Activation assets and
relive flags remain cache-only. Explicit tag overlays replace the default rather
than filling their missing/empty rows; other package identities require an
explicit overlay and receive no baseline fallback.

A research declaration can supply a missing packet type for metadata resolution.
The resulting classification is modeled. The packet keeps its canonical effect
ID, native source category, semantic tags, fixed crit and Break value. A
malformed type or an attempt to replace a present category or native scalar
fails resolution. Native coefficient projection still requires the source
row's own damage type.

## Projection checks

Native CLI integration tests reconcile two continuing mixed inputs across two
dummy recipients: four target packets consume four continuing critical draws,
with exact total `8625/14` for the checked seed. Seed-batch input/report hashes
replay against the exported weighted request. Failed admission and malformed
weights cannot enter successful statistics. This acceptance covers coefficient
transport and shared packet arithmetic, while each kit still owns its dispatch,
captures, resource rules and executable branches.

Rust projection tests independently check literal-zero versus empty coordinates, zero ATK alongside DEF/HP, and two continuing zero-damage invocations: no target HP loss or hit-energy award. Explicit research overlays supply these counterexamples without adding speculative runtime constants.

## Authored held Normal inputs

Native requests preserve `hold_inputs`, keyed by action index, alongside
`plunge_inputs`. A hold supplies `duration_us` and boolean `moving` intent;
it cannot specify the branch, coefficient, cooldown or recovery. Baicang's
owner selects a heavy from the current Normal/dodge state and binds its native
coefficient and metadata before admission. Invalid selectors produce a failed
ordinary action without spending or scheduling a new packet. Invalid indices,
foreign owners/packets and deadline overflow reject during request validation.

The [owner model](../characters/baicang/action-damage.md#actions-and-timing)
documents the .2 s threshold and release clock. Source `attack[hold=0.2,moving=true]`
lowers to this input. Native export and replay preserve the input map. Short
holds retain ordinary tap or Riposte selection.

The owner's cancel window changes the native recovery gate for
the requested input only. Baicang's Normal→Skill and `player_input`/`jump`
windows require the Word clock. Jump is an explicit native cancellation input,
with no supplied coefficient, implicit airborne profile or stamina refund.
Already emitted packets preserve their original command and live native talent
binding. Unsupported or expired windows fail. Native and WASM reports retain the
jump input receipts.

Native `interrupt_events` contain sorted absolute `timestamp_us`/`actor_index`
pairs. They are explicit scenario assumptions, independent of damage amounts,
stagger inference or player input. Baicang's separate forced-interruption model
checks native producer emission before cancelling pending deliveries, retains
committed costs and exposes typed `interrupt_receipts` with event and original
command identities. Equal-time hits and procs settle first, followed by ordinary
action admission and then interruption. Unsupported owners reject before execution.
The events and receipts survive native build/batch/replay and WASM transport;
The author can declare an [explicit interruption](../../NTE_DSL.md#scenario-damage-fixed-incoming-and-periodic-hurt-every) in source.

Zankou and Exe accept optional exact `armor_damage` pressure. Supplied pressure
uses the owner's per-action threshold and live state. Omitting it requests forced
cancellation. Both are normalized dummy fixtures with declared thresholds.
[Zankou's Hunt/A3 rules](../characters/zankou/action-damage.md#current-a3-and-a5-owner-bindings) · [Exe's Shader Compile and resonance rules](../characters/exe/action-damage.md#selected-combat-model)

## Mint purchased/effective levels

`native_mint_skill_level_v1` replaces both the caller coefficient and coordinate. Each actor build must provide `purchased_skill_levels`, a map from configured Mint ability IDs to purchased levels; each invoked ability needs an entry. All entries, including unused selections, are validated and ASCII case aliases cannot duplicate an ability. The legacy homogeneous `scenario.actors[].purchased_skill_level` is retained as caller data and is not the source of this policy's per-ability levels. Other characters use the separate `native_skill_level_v1` policy described below; this Mint-specific policy does not bind their bonuses.

The checked model assumes initial purchased level 1, native `LevelsCostItems.Level = L` buys level `L+1`, and effective level selects damage-array coordinate `level-1`. Mint's nine contiguous upgrade coordinates support purchased levels 1..10. Every reached upgrade must meet native breakthrough/awakening prerequisites using the compiled build breakthrough. Missing/malformed prerequisites and out-of-range levels fail. This is a visible hypothesis, not new proof of native dispatch; thirteen damage coefficients alone do not establish thirteen purchasable levels.

Mint's `resonance_3` adds one level to Melee, Skill and UltraSkill when three to six awakenings are selected. QTE receives no bonus. The compiler checks the complete three-entry modification list, uses `typed_resonance_levels` unless an explicit `1019AwakenEffect1` overlay replaces it, and records purchase steps, resonance source pointer, effective level, replaced coordinate and coefficient. Awakening >6, missing skills, source changes outside the supported model and extra selections under the old coordinate policy are errors. Separate levels are demonstrated in `examples/skill-level-built-game-research.json` and CLI tests.

The [skill-level model](../../../reviews/q10-game-action-binding/skill-level-model.json) records the source rationale.

Only coefficient/progression selection is implemented here. Mint's full kit, automatically reached awakening/passive behavior, action packet counts, costs and timing remain partial; full-combat and strict flags remain false.

The output retains incomplete status and false strict/DPS/acceptance flags. Native compiler reports continue to show null hit count/reachability and their unresolved gaps inside each command receipt. CLI exit 0 indicates report generation, with execution success/completion inspected separately.

## Reviewed owner packet identities

[Owner packet bindings](../../../crates/content/src/characters/action_packet_bindings.rs) govern both coefficients and metadata. `damage_values::compile_owner_packet` validates the configured initiating action and the row's declared child `GAName`. A child needs no separate proactive slot. Unbound mismatches fail even if suffixes match. Canonical identities preserve coefficients, causal parents and receipts across ASCII case aliases, including [Fadia's HP packets](../characters/fadia/action-damage.md#damage-and-resources).

Nanally's Underboss retains the initiating Normal, Skill or Support and captures the Burst coordinate separately. For Cat QTE, `GA_Nanally_QTE` alone can claim the native `GA_Nanally_UltraSkill` row. Coordinates 0 and 7 give **1.5 and 2.571**.

## Universal released character skill levels

`native_skill_level_v1` accepts 1–4 actors with `purchased_skill_levels` for 1–4 configured proactive abilities each. Typed `character_actions` retains identities, native indices and breakthrough prerequisites from `DT_CharacterAbilityConfig` for all released characters. It omits item and currency costs and noncombat groups.

After [purchase and resonance checks](character-progression.md#awakening-selection), `resonance_levels` adds one level to each listed `Melee`, `Skill`, `UltraSkill` or `QTE` at three or more selected awakenings. Coordinates equal `effective_level - 1`. Receipts identify `table:typed_resonance_levels` and point to the consumed fields. Explicit configuration and awakening overlays replace their respective baselines in full and retain prerequisite, schema, effect and modification validation.

The [multi-actor example](../../../examples/universal-skill-level-built-game-research.json) binds purchased skill levels for Mint and Sakiri.

## Universal weapon curves and refinement procs

`native_weapon_curve_v1` projects equipped native parameters from `DT_ForkUpgradeStarDataTable` and `CT_ForkBuff`. Each [weapon card](../weapons/README.md) defines the item's values, triggers, recipients and lifetime rules.

See the [multi-actor example](../../../examples/universal-weapon-curve-built-game-research.json) and [refinement checks](../../../crates/content/src/simulation/tests).
