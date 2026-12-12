# Spec Delta

## MODIFIED Requirements

### Requirement: Stop and verified resume

Stopping SHALL retain delivered work; resume SHALL reconstruct and verify that prefix in a fresh Worker before executing remaining seeds. Every published partial result SHALL contain the contiguous sequence from the requested first seed, with samples and aggregates covering exactly that sequence.

#### Scenario: Resume with an edited draft
- **GIVEN** a stopped run has delivered seeds and the draft has since changed
- **WHEN** the user resumes that run
- **THEN** Rust verifies the delivered prefix using the executed source and continues its remaining seeds

#### Scenario: An earlier chunk is delayed
- **GIVEN** seed 42 is published and seed 45 finishes before seed 43
- **WHEN** the user stops while 43 is outstanding
- **THEN** the retained result covers only seed 42 and resume starts new work at 43 after verification
- **AND** resumed samples and statistics match uninterrupted execution excluding wall-clock measurements

#### Scenario: A later failure arrives first
- **GIVEN** two requested seeds fail and the later failure arrives first
- **WHEN** the run reports a simulation failure
- **THEN** the detailed failure identifies the earliest failing seed in request order
- **AND** only completed preceding seeds contribute to the partial result and the failed run cannot resume
