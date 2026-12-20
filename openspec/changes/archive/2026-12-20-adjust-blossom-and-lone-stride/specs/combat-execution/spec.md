## ADDED Requirements

### Requirement: Copied Blossom timing and live mitigation

[Iroi's Mirror Image](../../../../../../docs/mechanics/characters/iroi/action-damage.md) SHALL use its own first launch delay and repeat interval. Original and copied [Blossom](../../../../../../docs/mechanics/shared/cycles-and-break.md#blossom) hits SHALL apply the preserved owner's live general DEF Ignore at impact.

#### Scenario: An uninterrupted copy
- **WHEN** Iroi creates a copy and its activity proceeds without interruption or replacement
- **THEN** the copy launches twenty shots on its own schedule even if the original expires

#### Scenario: A party bonus expires
- **WHEN** the owner's DEF Ignore expires between two impacts from one generation
- **THEN** only the earlier hit benefits from that bonus and both hits retain their original owner and Cycle Intensity

### Requirement: Lone Stride hit timing

[Shinku's Lone Stride](../../../../../../docs/mechanics/characters/shinku/action-damage.md) SHALL grant the ATK stack and start its cooldown at eligible Charge activation. Damage and on-hit resources SHALL resolve after the timed effect.

#### Scenario: Charge precedes a stance change
- **WHEN** Shinku enters Surging Crimson after Charge and before the delayed hit connects
- **THEN** the connected emission credits Fading Reason once across its targets
- **AND** the prior Charge event gives no early hit credit to Shinku
