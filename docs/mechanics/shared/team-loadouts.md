# Static team loadouts and scenarios

`team-stats REQUEST.json` validates explicit dummy targets and compiles static actor loadouts against current typed content. The report describes the loadout and does not execute combat.

Each actor report retains the checked native group, selected refinement row and typed evidence pointers. `unresolved.weapon_passive_execution` identifies the static projection boundary.

## Example loadout

The example uses Watch Your Heads! (`fork_Kite`) T1 for Skia under native group compatibility; it is not a complete recommended combat build. Independent raw-export checks verify actor base-ATK sums and incompatible-group rejection.

## Request and interpretation

The [example request](../../../examples/team-loadout.json) specifies a complete 4-character team and combat scenario:

- Top-level fields:
  - `schema_version`: integer 1.
  - `content_id`: exact `"ntesim-current"`.
  - `actors`: array of 1 to 4 actor loadout specifications.
  - `targets`: array of 1 or more anonymous, script-authored stationary dummies.
  - `duration_us`: simulation horizon in microseconds (positive integer).
  - `active_actor_slot`: integer (0..`actors.len() - 1`), designating the initial on-field character (defaults to 0).
- Actor loadout specification:
  - `slot`: unique zero-based index below the team size.
  - `build`: static build request as specified in [the equipment contract](equipment-builds.md) (`character_id`, `weapon_id`, `weapon_tier`, `set_id`, `set_count`, and optional explicit `additive_attributes`).
  - `awakening`: integer from 0 to 6, defaulting to 0.
  - `initial_energy`: optional finite nonnegative float representing starting energy; capacity and execution remain unresolved in this static report.
  - `initial_hp_fraction`: optional float in range `[0.0, 1.0]` (defaults to 1.0).
- Target profile specification:
  - `id`: unique, nonblank string identifier (e.g., `"target_boss"`).
  - `level`: target level (1..120).
  - `base_hp`: base hit points (> 0).
  - `base_def`: base defense value.
  - `resistances`: optional map from element names to finite values in `[-1, 2]`. Defaults to `{}`.
  - `weakness`: optional elemental weakness identifier.
  - `break_gauge`: optional break gauge capacity.

### Validation and team legality rules

1. **Distinct characters:** all actors on the team must specify distinct native character identities. Duplicate characters are strictly rejected.
2. **Team size bounds:** a team consists of 1 to 4 actors. Empty actor arrays and teams exceeding four members fail validation.
3. **Slot uniqueness and active slot bounds:** each actor must have a unique slot index within `0..actors.len()`. `active_actor_slot` must be within valid team indices.
4. **Target constraints:** at least one target must be provided. Target IDs must be unique. Target `base_hp` must be positive.
5. **Static build validation:** character/weapon identity, group, progression, exact authored additions and set count (0..4). Only reached 2-/4-piece effects are added automatically. Console geometry, module allocation and specialization are outside the model.
6. **Awakening bounds:** `awakening` must be an integer between 0 and 6.

## Output and provenance

The JSON request uses native character, weapon and set IDs. NTE source uses
[case-sensitive script identifiers](../../NTE_DSL.md#characters-and-equipment).
Unknown fields are rejected. The compiler resolves each actor's element from the native character definition. Target resistance keys and `weakness` are strings and need no enum lookup. Explicit zero starting energy and HP fractions are retained.

The `static-team-scenario-v1` report includes the following fields.

- `team_size`: number of actors on the team.
- `team_elements`: array of elemental affiliations represented across the team.
- `team_base_atk`: exact fraction representing the sum of all actors' combined base attack (`character_base_atk` + `weapon_base_atk`).
- `active_actor_slot` and `active_character_id`: starting on-field character.
- `total_target_hp`: string decimal representation of combined enemy HP.
- `actors`: array of compiled actor reports, each containing:
  - Slot, character ID, level, breakthrough, element, awakening tier.
  - Weapon ID, level, refinement tier, group and refinement bindings, and set ID.
  - Release status and, for released characters, typed character-definition evidence.
  - Base attack fraction, derived stats (`hp`, `atk`, `def`, `charge_efficiency`, `crit_rate`, `crit_damage`, `break_intensity`), and known attributes.
  - Unresolved set buffs and passive execution flags.
- `targets`: echoing the validated target profiles.
- Identity fields record the original request SHA-256, engine version and engine source fingerprint.
- Quality boundaries: `quality: "incomplete"` and `status: "INCOMPLETE"`. Combat execution, dynamic buffs, and real-time skill dispatch remain unmodeled.

## Verification and reproduction

See the [runbook examples](../../RUNBOOK.md#structured-research-examples) for native invocation.

For this request, the four actor base-ATK values are 1094, 1206, 1032 and 1206, for a team total of `4538/1`. [The Rust tests](../../../crates/data/src/builds/team/tests.rs) cover static compilation and request validation.
