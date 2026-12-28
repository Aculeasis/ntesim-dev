# Combat execution

## ADDED Requirements

### Requirement: Haniel's team ATK grants

[Haniel](../../../../../../docs/mechanics/characters/haniel/action-damage.md) SHALL grant Hootie's flat team ATK at creation before its associated impact. Paranormal Ace SHALL add both the base ATK contribution at effective Skill rank and the flat contribution at effective Ultimate rank. Each bonus SHALL retain its own lifetime.

#### Scenario: An unbuffed throw connects twice
- **GIVEN** Haniel has no Hootie or Ace
- **WHEN** her Skill connects at startup and on the throw
- **THEN** the first hit uses her initial ATK and the second includes Hootie's grant
- **AND** an interruption before the throw prevents this new grant

#### Scenario: Different effective talent levels
- **GIVEN** Haniel has 1000 base ATK, effective Skill level 6 and effective Ultimate level 4
- **WHEN** she activates Ace with Hootie present
- **THEN** Hootie contributes 150 ATK and Ace contributes another 150.13 ATK to each team member
- **AND** the Ultimate hit still uses its level 4 damage rate

### Requirement: Blow up the Crowd across field changes

[Blow up the Crowd](../../../../../../docs/mechanics/weapons/bit-game/passive.md) SHALL retain its activated Psyche bonus and earned Psyche stacks on wearer damage after departure. Re-entry SHALL clear earned Psyche and ally ATK stacks. Each eligible damage event SHALL check its stack cooldown after the cue delay.

#### Scenario: A delayed attack lands after departure
- **GIVEN** a T1 wearer has gained one Psyche stack
- **WHEN** the wearer leaves and deals delayed Psyche damage
- **THEN** that damage includes 14 percentage points of Psyche bonus
- **AND** after returning the wearer starts with 12 points again

#### Scenario: The wearer begins on the bench
- **WHEN** a wearer deals Psyche damage before their first field entry
- **THEN** the front bonus is absent and the active ally receives the applicable off-field benefits

#### Scenario: Two simultaneous targets
- **WHEN** an eligible attack connects on two targets with a ready stack cooldown
- **THEN** both hits use the pre-grant stats
- **AND** only one stack is granted after the delay

## MODIFIED Requirements

### Requirement: Nitsa's replacement inputs and converted stacks

[Nitsa](../../../../../../docs/mechanics/characters/nitsa/action-damage.md) SHALL spend 100 Scattered Thoughts to replace Sow Fear with Hyperempathy and earn up to three Condensed Emotion through Dread Manifest. Checkmate and Fractured Psyche SHALL spend the same store. Unraveled Alter Ego SHALL use the live Reforged Self and Renewed Resolve counts at cast for their respective Psyche and Mental enhancements and consume them at completion.

#### Scenario: Convert on field
- **GIVEN** Nitsa has 100 Scattered Thoughts and no Ultimate enhancements
- **WHEN** she uses Skill to enter Hyperempathy, completes three Dread Manifest attacks and holds Normal
- **THEN** Checkmate benefits from all three buff thresholds during its own attacks
- **AND** she finishes with three Renewed Resolve and no Condensed Emotion or Reforged Self

#### Scenario: Convert after departure
- **GIVEN** Nitsa leaves with two Condensed Emotion
- **WHEN** an ally casts a qualifying multi-hit Redirect Skill and later uses a Normal
- **THEN** Fractured Psyche consumes one stack for the cast, grants one Reforged Self and leaves one Condensed Emotion available on return
- **AND** the unused Dread Manifest sequence cannot resume without rebuilding Scattered Thoughts

#### Scenario: Charge after a completed spend
- **GIVEN** Nitsa has three Condensed Emotion
- **WHEN** Lockdown hits during a running Sow Fear cooldown
- **THEN** it reduces the cooldown without building Scattered Thoughts at the cap
- **AND** after spending one Emotion off field she can build Thoughts again
- **AND** converting the remainder with Checkmate clears accumulated Thoughts and leaves the running cooldown intact

#### Scenario: Holding from rest
- **GIVEN** Nitsa has two or three Condensed Emotion and no open combo, Dodge or attack
- **WHEN** a sustained Normal starts Checkmate
- **THEN** the first Lockdown contact precedes the held branch and its second contact is cancelled
- **AND** Checkmate pauses the World clock once at the branch and converts the remaining Emotion on completion

#### Scenario: Holding without Emotion
- **GIVEN** Nitsa has zero Condensed Emotion and no open combo
- **WHEN** she holds Normal
- **THEN** both Lockdown 1 contacts remain available
- **AND** she gains ordinary Scattered Thoughts without a Checkmate pause or conversion

#### Scenario: Dread Manifest's direct transition
- **WHEN** Nitsa holds Normal for 300 ms within the final Dread Manifest's direct transition
- **THEN** Checkmate can start directly with no new Lockdown opener
- **AND** a shorter hold cannot use that early transition

#### Scenario: Haniel's Redirect Skill connects
- **GIVEN** Nitsa is off field with Condensed Emotion when Haniel uses Skill
- **WHEN** the first qualifying direct damage from the throw lands
- **THEN** Fractured Psyche spends one Emotion at that contact and uses the active ATK bonuses
- **AND** additional targets and later contacts of the same cast cannot repeat the spend
- **AND** an interruption before any such contact leaves the Emotion available
