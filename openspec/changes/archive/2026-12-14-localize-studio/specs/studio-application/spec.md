## ADDED Requirements

### Requirement: Studio display language

Studio SHALL start in English without prompting or detecting browser language. The header SHALL offer Russian and English, remember the selection locally where possible and fetch additional languages only on demand. Missing translations SHALL fall back to English.

#### Scenario: Select Russian
- **WHEN** a player switches while inspecting a run
- **THEN** controls, game labels, events and presentation of numbers use Russian conventions without losing the draft, run or selection
- **AND** scripts, identifiers, native diagnostics and report data remain unchanged

#### Scenario: Offline access
- **WHEN** installing the English app
- **THEN** unused languages are absent from initial downloads including offline installation
- **AND** the app can reuse a previously cached language offline or remain usable in English when unavailable

#### Scenario: Consult translated help
- **WHEN** a Russian reader follows a contextual help link
- **THEN** the matching translated section opens with searchable prose and unchanged code samples
- **AND** English help remains available as fallback
