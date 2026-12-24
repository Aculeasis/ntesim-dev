# Development workflow

## Purpose

Define how to [choose a workflow](../../../docs/DEVELOPMENT.md#choosing-a-workflow) and verify delivery.

## Requirements

### Requirement: Selected resumable change

New capabilities or mechanics, unresolved modeling choices, changes to shared contracts across subsystems and material changes to behavior, architecture or tooling SHALL use a tracked OpenSpec change. Keep scope in the proposal, decisions in the design, observable rules in applicable deltas and verifiable tasks in `tasks.md`.

#### Scenario: Resume work
- **WHEN** an interrupted change resumes
- **THEN** use `python tools/openspec.py view` for progress and resume unfinished tasks from the saved checklist

#### Scenario: Refine a selected change
- **WHEN** the expected outcome of a scenario changes within the selected scope before archive
- **THEN** update that change's delta, affected tasks and tests together and verify the revised outcome

#### Scenario: Small implementation with an open decision
- **WHEN** a single coefficient depends on an unresolved choice of damage owner
- **THEN** track the decision and its consequences in a full change

#### Scenario: Audit finding
- **WHEN** an audit reveals a material change
- **THEN** track that finding separately and continue unrelated maintenance directly

### Requirement: Direct local fixes

Audits, documentation, behavior-preserving refactors and local corrections within an established contract MAY proceed directly. Maintainers SHALL verify changes and review the diff.

#### Scenario: Known mechanic
- **WHEN** a local calculation disagrees with an unambiguous accepted rule
- **THEN** correct the calculation and verify the regression directly, leaving accurate documentation intact

### Requirement: Lightweight OpenSpec edits

A settled local change to an existing requirement outside the scope of a tracked change MAY use [lightweight OpenSpec](../../../docs/DEVELOPMENT.md#lightweight-openspec) when no full change is required. Maintainers SHALL update the owning specification and affected scenarios in place, verify coverage against the implementation and run strict validation. This path requires no planning artifacts or archive.

#### Scenario: Count notifications by category
- **WHEN** Studio should count one warning and two characters above the CRIT cap as two categories under an agreed display rule
- **THEN** update the existing scenario and check the displayed count in Studio tests

### Requirement: Single requirement ownership

Each accepted requirement SHALL have one owner in `openspec/specs/`. Link to specialized formats, evidence and user guidance where needed.

#### Scenario: Move a contract
- **WHEN** a capability takes ownership
- **THEN** update consumers and remove the obsolete contract and duplicate ledgers

### Requirement: Verification before completion

Delivery SHALL include affected checks and checkpoint. Both lightweight spec edits and tracked OpenSpec changes SHALL pass strict validation.

#### Scenario: Tooling and specs only
- **WHEN** checkpoint selects checks for Python tooling and OpenSpec edits
- **THEN** run static, Python and OpenSpec checks without claiming simulator or browser acceptance

### Requirement: Complete archive

Completed tracked changes SHALL synchronize deltas and retain completed tasks in the archive.

#### Scenario: Finish a change
- **WHEN** all tasks and applicable checks pass and the change is archived
- **THEN** accepted specs include its deltas and the archived checklist has no open tasks

### Requirement: Optional private development configuration

Shared setup and checks SHALL work without private settings. Local instructions and grants SHALL stay outside tracked inputs.

#### Scenario: Optional supplement
- **WHEN** `.local/AGENTS.md` exists
- **THEN** read it alongside the shared guide

#### Scenario: Clean checkout
- **WHEN** no local supplement exists
- **THEN** ordinary checks need only documented prerequisites

### Requirement: Explicit external acquisition inputs

Client readers SHALL require an explicit valid binary directory. Environment files SHALL be opt-in literal data and inherited values SHALL win.

#### Scenario: Missing or invalid directory
- **WHEN** a reader lacks a valid setting
- **THEN** name it and fail before reading client files or probing guessed paths

#### Scenario: Shell syntax
- **WHEN** a selected file contains shell metacharacters
- **THEN** pass them literally without evaluation or substitution

### Requirement: Repository portability and privacy validation

Checkpoint SHALL reject commit-eligible private configuration, proxy literals, machine paths and recognizable credentials. Preserve source attribution, public notices and synthetic rejection fixtures.

#### Scenario: Forced addition
- **WHEN** an ignored local file is staged
- **THEN** reject it even if normally ignored

#### Scenario: Evidence metadata
- **WHEN** metadata includes a developer's absolute path
- **THEN** report file, line and category without echoing the value

### Requirement: Justified capability retirement

Before retirement, maintainers SHALL identify purpose, requirements and consumers, migrate retained inputs, validation, tests and docs, and resolve material uncertainty about public removal with the user.

#### Scenario: No internal callers
- **WHEN** a documented public workflow has no internal caller
- **THEN** preserve that workflow

#### Scenario: Obsolete interface
- **WHEN** only a retired package needs an interface
- **THEN** remove its entry points, adapters, unused inputs and active docs together

### Requirement: Maintained tabular inputs

Shared tabular fixtures and presets SHALL use one CSV per dataset with documented schema, consumers and applicable provenance. Combat constants remain typed Rust.

#### Scenario: Shared dataset
- **WHEN** a CSV changes
- **THEN** all consumers load or bundle it without handwritten copies

#### Scenario: Parser literal
- **WHEN** a test isolates a malformed header or delimiter
- **THEN** a minimal literal is sufficient

### Requirement: Bounded test execution and verifier boundaries

Core checks SHALL target 60 seconds under the shared four-CPU cap. Verifiers SHALL use maintained inputs without private acquisition files or saved verification results. Routine checks SHALL NOT refresh DPS.

#### Scenario: Profile core checks
- **WHEN** measuring the target
- **THEN** report suite scope, prerequisites and elapsed time even if over budget

#### Scenario: Consolidate checks
- **WHEN** a slow or duplicate verifier is removed
- **THEN** preserve every distinct success, failure and incomplete case at its owning boundary

#### Scenario: Clean checkout
- **WHEN** verification starts in a fresh checkout
- **THEN** maintained inputs and their attribution suffice

#### Scenario: Local Studio edit
- **WHEN** only a saved result's source or engine hash is out of date
- **THEN** keep structural checks active without blocking development or recalculating DPS

### Requirement: Focused checks follow maintained inputs

Checkpoint SHALL select builds and validation by changed inputs. Rust success reuse SHALL depend on package sources, fixtures and transitive dependencies. New unsupported input categories SHALL fail.

#### Scenario: Test fixture
- **WHEN** a crate-local CSV fixture alone changes
- **THEN** invalidate and run dependent tests without unrelated browser or full regression checks

#### Scenario: Bundled input
- **WHEN** a bundled CSV changes
- **THEN** rebuild affected artifacts and run their focused checks

#### Scenario: Deleted configuration
- **WHEN** obsolete configuration is deleted
- **THEN** allow deletion with applicable tooling checks and still reject new unsupported files there

#### Scenario: Downstream edit
- **WHEN** only a downstream crate changes
- **THEN** reuse valid upstream successes and test affected packages

### Requirement: Single maintained Studio preset source

`presets/studio/index.json` and its `.nte` files SHALL be the sole maintained preset sources. Git SHALL ignore `web/src/generated/script-presets.json`.

#### Scenario: Regenerate on a fresh checkout
- **WHEN** the launcher prepares presets
- **THEN** the bundle contains exact script text, IDs, labels, order, selectability and default without a tracked copy

### Requirement: Automatic browser preset preparation

Build, dev, type and format checks, tests and Team list validation SHALL prepare presets before use without recalculating DPS.

#### Scenario: Missing bundle
- **WHEN** a command starts without generated JSON
- **THEN** generate it and make bundled scripts usable without repository access at runtime

#### Scenario: Live edit
- **WHEN** a preset changes during development
- **THEN** serve the new source

#### Scenario: Invalid preset
- **WHEN** the manifest is invalid or a script is missing or empty
- **THEN** surface the error instead of serving stale data

### Requirement: Rust architecture validation follows source edits

Rust source or build configuration changes SHALL select the architecture guard once.

#### Scenario: Guard failure
- **WHEN** shared hit calculation depends directly on a kit
- **THEN** checkpoint fails even on a Rust-only edit

#### Scenario: Full Python suite
- **WHEN** all Python tests are selected
- **THEN** run the guard there without a second invocation

### Requirement: Checkpoint validates maintained gameplay scripts

Checkpoint SHALL run native `validate-script` after building the CLI for added or edited gameplay scripts under `examples/` and `presets/`, without simulation or DPS refresh.

#### Scenario: Invalid edit
- **WHEN** a changed script fails
- **THEN** report its path and diagnostics and fail checkpoint

#### Scenario: Full selection
- **WHEN** the gameplay compiler changes or `--full` runs
- **THEN** validate all present commit-eligible gameplay scripts without legacy synthetic-fixture exclusions

### Requirement: Verifier execution requires a nonempty selection

Verifier execution SHALL explain an empty selection and exit nonzero. Listing MAY return zero matches successfully. The [verification CLI](../../../docs/RUNBOOK.md#native-checks) SHALL expose generic verifier selection without retired kit, weapon, source, scenario or mechanics categories and owner-specific aliases; Rust owns kit and weapon checks.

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

### Requirement: Independent translation maintenance

Ordinary development SHALL maintain English sources alone. Translation maintenance and its tests SHALL run separately on request, outside normal checks and checkpoint.

#### Scenario: Refresh translations
- **WHEN** a maintainer requests a language update
- **THEN** the workflow identifies missing, changed and obsolete entries and shows English guide changes since translation review
- **AND** the translator resolves game terms and UI before updating the guide and running dedicated checks

### Requirement: Rust development build storage

Checkpoint SHALL run pending Rust packages together while retaining valid per-package successes. Automatic cleanup SHALL be rate limited, require a recorded build configuration change and affect only workspace development artifacts before a planned native build.

#### Scenario: Pending packages
- **WHEN** several packages require testing and another has a valid success
- **THEN** test the pending packages in one invocation and reuse the valid success

#### Scenario: Failed group
- **WHEN** the grouped command fails
- **THEN** fail checkpoint without recording a new success for any member of that group

#### Scenario: Configuration change
- **WHEN** a native build is planned and a changed build configuration is due for cleanup
- **THEN** clean workspace development artifacts before compilation and preserve release builds, browser outputs and research inputs

#### Scenario: No recorded change
- **WHEN** the previous build configuration is unknown or unchanged
- **THEN** leave the existing artifacts in place
