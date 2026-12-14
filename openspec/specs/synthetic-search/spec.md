# Bounded synthetic search

## Purpose

Rank a [finite list of synthetic candidates](reference.md) over common seeds using exact objective sums.

## Requirements

### Requirement: Explicit bounded candidates

Synthetic search SHALL evaluate only the declared finite candidate list and common seed list, rejecting invalid inputs or an excessive combined work estimate before simulation.

#### Scenario: Combined event budget exceeded
- **GIVEN** candidate and seed counts imply more than the allowed total events
- **WHEN** the search is preflighted
- **THEN** it rejects the request rather than evaluating a partial candidate set

### Requirement: Complete exact ranking

Ranking SHALL compare exact objective sums, preserve request order for ties and return all tied best IDs. Any incomplete seed or candidate SHALL suppress ranking.

#### Scenario: One pending candidate
- **GIVEN** one candidate finishes with a delayed hit still pending
- **WHEN** the search is reported
- **THEN** all candidate receipts remain visible while ranking and best candidate IDs are null
