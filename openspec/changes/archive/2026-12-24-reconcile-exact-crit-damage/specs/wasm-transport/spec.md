## MODIFIED Requirements

### Requirement: Exact wide integers

Transport and JSON or CSV export SHALL preserve integers beyond JavaScript's safe range. [Compact observations](../../../../../specs/wasm-transport/reference.md) with CRIT statistics SHALL reconcile each actor's exact rounded damage with its over-cap subtotal and the sum of all actor totals with the exact damage bins.

#### Scenario: Wide damage total
- **WHEN** an exact total larger than 2^53 crosses WASM and is exported
- **THEN** retain every decimal digit

#### Scenario: Adjacent integers round to the same floating-point damage
- **GIVEN** all hits of one actor are over cap and deal 10800000000001612 total damage
- **WHEN** a JSON or binary chunk reports 10800000000001613 or 10800000000001611 over-cap damage
- **THEN** reject the entire chunk and allow the same seeds to be retried

#### Scenario: Another actor supplies the remaining damage
- **WHEN** a compact observation attributes more over-cap damage to an actor than that actor dealt
- **THEN** reject the chunk even if the team dealt enough damage to cover the subtotal
