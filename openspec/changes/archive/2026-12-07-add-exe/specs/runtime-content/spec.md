# Spec Delta

## ADDED Requirements

### Requirement: Released roster and Exe runtime identity

The shared released character catalog SHALL expose 26 characters, including Exe (`character:1074`, slug `exe`, script name `Exe`), and SHALL enumerate 14,950 distinct four-member compositions. Script builds and Studio SHALL expose Exe's Chaos element, Plasma Arc compatibility, supported progression and localized combat actions.

#### Scenario: Compile one Exe build through both entry points
- **WHEN** a user inspects or runs a legal Exe build in the native CLI or Studio
- **THEN** both entry points resolve the same identity, progression, talent and awakening selection, legal equipment, actions and starting state
- **AND** Studio resolves the Exe portrait, localized names and any ordinary-hit energy source label used by the engine
- **AND** the enumerated four-member compositions include Exe exactly once per unique eligible lineup

#### Scenario: Author the console and equip Exe's Arc
- **WHEN** an Exe build equips Dotted Horizon, authors its console contribution and declares Diabolos pieces
- **THEN** the compatible Plasma Arc is accepted, the authored stats count once, and the declared set effects resolve through their existing rules

### Requirement: Exe and Ethereal Bond combat pairing

Exe's eligible Chaos skill hits SHALL advance the existing Dotted Horizon stack effect. Exe's Summon DMG packets SHALL consume the applicable wearer bonus while keeping their own action and source classification.

#### Scenario: Resolve an Exe normal, an Echo and an allied summon
- **GIVEN** Exe wields Dotted Horizon with active stacks
- **WHEN** his ordinary attack, a Digital Echo attack and an allied summon attack deal damage
- **THEN** Exe's qualifying ordinary and Echo packets benefit from the wearer's active summon modifier, and the allied summon receives none of that wearer's modifier
- **AND** each eligible Chaos skill hit builds stacks only at the existing after-hit boundary under the gear's own trigger and cap rules

## MODIFIED Requirements

### Requirement: Released Character Registry Includes Akane Rin

`ntesim-data`, `ntesim-content`, `ntesim-research`, and Studio contracts SHALL include Akane Rin (`character:1057`, slug `akane`, script alias `Akane Rin`) within the released roster, supporting `start_string_energy`, live `weapon:fork_prism` pairing, `'akane'` portrait mapping, `akane_hit` energy attribution, and regenerated catalog/name assets while preserving `recommended-gear.csv` unchanged.

#### Scenario: Expanded released roster, research combinations, and DSL catalog
- **WHEN** callers query released characters, four-character team combinations, resonance parity fixtures, or script catalogs
- **THEN** the current released catalog and its four-member combinations include `character:1057` (`akane` / `Akane Rin`)
- **AND** `presets/research/recommended-gear.csv` remains unchanged

#### Scenario: Far Side of the Moon character pairing and Studio bundle parity
- **WHEN** `Akane Rin` equips `weapon:fork_prism` (*Far Side of the Moon*) or Studio loads localization and portrait assets
- **THEN** `Synced Resonance` (`RedirectSkill`) and `Perfect Pitch` (`Category E`) interoperate with `weapon:fork_prism` triggers
- **AND** `'akane'` resolves to `characters_akane-rin.webp` and `akane_hit` resolves in energy attribution reports alongside regenerated Studio catalog and name bundles

### Requirement: Elyms runtime content and identity parity

`ntesim-data`, `ntesim-content`, `ntesim-research`, and Studio contracts SHALL include Elyms (`character:1090`, slug `elyms`, script alias `Elyms`) in the released roster, supporting live `weapon:fork_elyms` pairing, `Aim` binding, `FOLLOW_UP_DAMAGE_TAG` on `Remembrance` packets, `elyms_hit` energy attribution, and regenerated `catalog.json`/`names.json` assets while preserving `recommended-gear.csv` unchanged.

#### Scenario: Enumerate 25 released characters and 12650 combinations including Elyms
- **WHEN** `ntesim-data`, `ntesim-research`, `ntesim-wasm`, and Studio catalog/localization tests query released characters and four-member combinations
- **THEN** the released catalog and compositions use the current counts from the released roster requirement and include `character:1090` (`elyms` / `Elyms`)
- **AND** `presets/research/recommended-gear.csv` remains unmodified

#### Scenario: Resolve Elyms trace energy and signature weapon follow-up parity
- **WHEN** Elyms casts `On the Line` / `Remembrance` (`XieTongSkillA1`/`B1`) while wielding `weapon:fork_elyms` or emits `elyms_hit` energy receipts
- **THEN** `Remembrance` carries `State.Damage.Followup` under `GA_Elyms_UltraSkill` so `weapon:fork_elyms` (`Echoes on Hold`) activates its post-Ultimate follow-up procs
- **AND** Studio maps `elyms_hit` through `energy-sources.ts` cleanly without unknown-source errors
