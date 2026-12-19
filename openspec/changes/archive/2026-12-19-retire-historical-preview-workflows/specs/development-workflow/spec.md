## MODIFIED Requirements

### Requirement: Verifier execution requires a nonempty selection

Verifier execution SHALL explain an empty selection and exit nonzero. Listing MAY return zero matches successfully. The [verification CLI](../../../../../../docs/RUNBOOK.md#native-checks) SHALL expose generic verifier selection without retired kit, weapon, source, scenario or mechanics categories and owner-specific aliases; Rust owns kit and weapon checks.

#### Scenario: Unmatched verifier filter
- **WHEN** a verifier name or filter selects nothing
- **THEN** execution reports that no checks ran and fails without launching a child
- **AND** listing the same selection succeeds with zero matches

#### Scenario: Empty kit or weapon suite
- **WHEN** a caller tries to execute a retired kit or weapon verifier suite
- **THEN** argument parsing or empty selection fails without launching a child
- **AND** the maintained kit and weapon checks remain Rust owner tests rather than a successful empty verifier suite

#### Scenario: Retired owner-specific alias
- **WHEN** a caller requests `verify-kit`, `verify-weapon` or a verifier category option
- **THEN** argument parsing rejects it without launching a child
