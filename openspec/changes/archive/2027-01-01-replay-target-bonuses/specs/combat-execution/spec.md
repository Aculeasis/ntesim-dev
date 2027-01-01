## ADDED Requirements

### Requirement: Personal damage bonuses against a target

Detailed [actor inspection](../../../../../specs/combat-execution/reference.md#reports-failures-and-horizon) SHALL attribute eligible damage bonuses to the attacking slot and affected living target at the recorded boundary. Include the exact bonus, damage channel, source, condition and applicable expiration in its clock. Keep these observations outside general actor stats and target debuffs. Recording SHALL preserve settled hits, RNG and event order.

#### Scenario: An attack applies a mark
- **WHEN** Skia A3 marks an unmarked target after dealing damage
- **THEN** the committed state shows her eligible bonus against that target while the applying hit retains its original damage factors
- **AND** the bonus reflects how many living targets carry her mark

#### Scenario: Weapon and target conditions
- **WHEN** the owner has an active Watch Your Heads! window and only one of two targets has Remora or Stain
- **THEN** only that pair receives a Lakshana damage observation, bounded by the weapon window and qualifying status
- **AND** the actor's ATK observation keeps its own deadline

#### Scenario: Evaluate a target independently
- **WHEN** a character or weapon bonus depends on Rose Pact, a linked target, Broken, boss classification or the target's HP
- **THEN** detailed inspection uses the same eligibility and exact values as the damage rule for that pair, including any elemental restriction
- **AND** changes and removal are visible through sparse slot replacements
