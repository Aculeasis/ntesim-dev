## MODIFIED Requirements

### Requirement: Script settings

Settings SHALL edit [timing options](../../../../../../docs/NTE_DSL.md#options) in source, preserving unrelated text and weapon-specific `fons`. Explain explicit and implicit switch delays, individual input hesitation and intentional waits.

#### Scenario: Edit timing
- **WHEN** a user applies input and swap delays
- **THEN** write positive delays in milliseconds at microsecond precision
- **AND** omit zero delays and reject invalid values without changing source
