# Distribution

## Purpose

Build reproducible [native](../../../docs/NATIVE_DISTRIBUTION.md) and [Studio](../../../docs/BROWSER_DISTRIBUTION.md) artifacts and control release and publication.

## Release criteria

Apply the [baseline and rolling data policy](../product-scope/reference.md#first-usable-baseline) to the supported roster and scenarios. Check continuing builds, equipped effects, omissions, independent damage and event calculations, failed comparisons, replay and [native/WASM parity](../wasm-transport/spec.md). Exercise editing, import, export, cancellation, limits, accessibility, mobile layout and offline failures in [Chrome](../../../docs/BROWSER_PERFORMANCE.md). Review dependencies, evidence and artwork for each package. Exclude unresolved material. MIT covers original code only.

## Requirements

### Requirement: Reproducible artifacts

Artifacts SHALL include reproduction steps, current engine and input identities, notices and target limits. Commands SHALL use portable paths and pinned prerequisites.

#### Scenario: Relocated checkout
- **WHEN** a fresh supported checkout in a path containing spaces has no private settings
- **THEN** build and verification resolve inputs and notices without machine-specific paths, proxies or credentials

### Requirement: Explicit publication

Release tags, publication and deployment SHALL require explicit user authorization.

#### Scenario: Local validation
- **WHEN** an artifact passes without publication authorization
- **THEN** keep it local

### Requirement: Main-history Pages deployment selection

The [Pages workflow](../../../.github/workflows/deploy-pages.yml) SHALL deploy on tag pushes and manual dispatch from main. A supplied tag SHALL resolve by exact name to a commit reachable from fetched main. Invalid selections SHALL fail before publication without fallback.

#### Scenario: Tagged build
- **WHEN** a pushed or manually selected lightweight or annotated tag points to any commit in main history
- **THEN** build that commit and display the tag

#### Scenario: Blank manual tag
- **WHEN** a main dispatch omits the tag
- **THEN** build fetched main and display its short hash even if tagged

#### Scenario: Invalid selection
- **WHEN** dispatch uses another branch or a tag is missing, invalid, non-commit or outside main history
- **THEN** reject the selection

#### Scenario: Branch push
- **WHEN** an ordinary commit is pushed without a tag
- **THEN** do not trigger deployment

### Requirement: Single-job Studio Pages delivery

One job SHALL install pinned prerequisites, build Studio, upload and deploy the site without tests, checkpoint or DPS recalculation.

#### Scenario: Project subpath
- **WHEN** Studio loads or reloads under `/ntesim-dev/`
- **THEN** resolve assets, both WASM modules, Workers, notices and offline updates under that path

#### Scenario: Saved outcomes
- **WHEN** the job builds current WASM
- **THEN** retain committed Team list outcomes, unavailable states and calculation identities

#### Scenario: Build failure
- **WHEN** resolution, preparation, build or upload fails
- **THEN** skip deployment

### Requirement: GitHub deployment build CPU policy

Only GitHub Pages builds SHALL opt into runner CPU availability. All invocations SHALL preserve smaller caller limits.

#### Scenario: Runner
- **WHEN** both `GITHUB_ACTIONS=true` and `NTESIM_BUILD_CPUS=all` are set for deployment
- **THEN** leave runner affinity and pool defaults unrestricted by the project

#### Scenario: Local checks
- **WHEN** either condition is absent
- **THEN** share at most four logical CPUs with child processes

### Requirement: Studio hosting documentation

README SHALL link to [Studio](https://aculeasis.github.io/ntesim-dev/). Deployment instructions SHALL cover manual inputs and version selection.

#### Scenario: Configure Pages
- **WHEN** a maintainer follows the guide
- **THEN** it specifies GitHub Actions as source and environment rules for main and intended tag refs
