## ADDED Requirements

### Requirement: Independent translation maintenance

Ordinary development SHALL maintain English sources alone. Translation maintenance and its tests SHALL run separately on request, outside normal checks and checkpoint.

#### Scenario: Refresh translations
- **WHEN** a maintainer requests a language update
- **THEN** the workflow identifies missing, changed and obsolete entries and shows English guide changes since translation review
- **AND** the translator resolves game terms and UI before updating the guide and running dedicated checks
