## MODIFIED Requirements

### Requirement: Team list entry and scenario selection

Studio SHALL keep Simulator, Results and Replay as left-aligned view tabs and place an independent Team list dialog button at the horizontal center of the navigation. Team list SHALL offer the curated complete team collection. Selecting a row SHALL load its exact source into Simulator, close the dialog and require an explicit Run to execute.

#### Scenario: Separate view tabs from the centered catalog button
- **WHEN** Studio is viewed on desktop
- **THEN** Simulator, Results and Replay remain grouped at the left edge as view tabs
- **AND** Team list is centered independently of their width and remains outside the view tablist
- **AND** narrow screens can place the centered Team list button on a separate row without horizontal overflow

#### Scenario: Browse and dismiss without changing the draft
- **WHEN** the user opens Team list from any Studio view and then closes it
- **THEN** the existing draft, active view and executed results remain unchanged
- **AND** the dialog is available before any simulation has run

#### Scenario: Select a bundled team
- **GIVEN** Team list contains the curated complete teams
- **WHEN** the user activates a row by pointer or keyboard while no simulation or sample execution is running
- **THEN** Simulator becomes active with the complete source belonging to that row, including builds, targets, options and actions
- **AND** each character declaration contains `qte=8`
- **AND** the dialog closes without starting a simulation or relabeling previous results as results of the selected team
- **AND** Load configuration is no longer shown in the editor

### Requirement: Studio build source navigation

Studio SHALL replace the upper-right static game title with a small GitHub icon linking to `https://github.com/Aculeasis/ntesim-dev` and a separately linked build identifier opening that repository at the build's commit or explicit deployment tag. Both links SHALL have accessible names and keyboard focus. The header SHALL remain usable without horizontal overflow on narrow screens.

#### Scenario: Local main build
- **GIVEN** main has checked-out HEAD `bb887a5` and may contain uncommitted edits
- **WHEN** Studio is built or its development server starts locally
- **THEN** the identifier is `bb887a5` and links to `https://github.com/Aculeasis/ntesim-dev/tree/bb887a5`
- **AND** it identifies HEAD rather than HEAD's parent, a guessed future commit or a tag discovered locally

#### Scenario: Local branch build
- **GIVEN** the checked-out branch is `some/branch` at HEAD `bb887a5`
- **WHEN** Studio is built or its development server starts locally
- **THEN** the identifier is `some/branch/bb887a5`
- **AND** its link opens the commit tree rather than the moving branch tip

#### Scenario: Local tag checkout
- **GIVEN** local HEAD is detached at a commit bearing tag `v1.2.3`
- **WHEN** Studio starts locally without an explicit deployment identity
- **THEN** it displays the commit's short hash without a fabricated branch prefix or tag label

#### Scenario: Explicit deployment tag
- **GIVEN** a deployment builds the validated tag `v1.2.3`
- **WHEN** its Studio header renders
- **THEN** the identifier is `v1.2.3` without a branch or hash suffix
- **AND** its link opens `https://github.com/Aculeasis/ntesim-dev/tree/refs/tags/v1.2.3`
- **AND** tag names containing slashes or reserved URL characters retain their exact ref meaning in the link

#### Scenario: Keyboard navigation and narrow header
- **WHEN** the header is navigated by keyboard or viewed at a 390 pixel viewport width
- **THEN** the repository icon and version link are separately reachable with visible focus
- **AND** a long branch or tag name remains inspectable without causing page-level horizontal overflow
- **AND** a compact disclosure may contain the build links and timestamp on phones

### Requirement: Statistical report layout

Studio SHALL present a clean, compact report with execution metadata, native statistical summaries, and adaptive charts without redundant static notes or overflow.

#### Scenario: Clean card and panel layout
- **WHEN** a run delivers completed trials on desktop or mobile screens
- **THEN** summary cards and chart panels display primary metrics and controls without redundant static footer captions or duplicated trial notes
- **AND** the result metadata row displays total processed events alongside iterations, duration, seed range, and target count
- **AND** summary cards and subsequent overview panels maintain distinct vertical spacing without card collision
- **AND** interactive inspection remains available through hover, focus and inspector views

#### Scenario: Sample combat playback layout
- **WHEN** the Replay view is active
- **THEN** the playback stage displays the replay timeline and actor cues without redundant static seed/event notes or concatenated text readouts

#### Scenario: Source damage foldable view
- **GIVEN** a run produces a Source DPS or Source Damage Instances chart with 20 or more entries
- **WHEN** the chart is initially rendered
- **THEN** only the first 15 entries are displayed
- **AND** a clickable full-width toggle strip with a centered chevron icon is rendered at the bottom of the chart
- **AND** the toggle strip preserves the card panel background with a subtle border and centered chevron tab
- **AND** clicking anywhere on the strip toggles between the truncated view and the full list, changing the chevron orientation

#### Scenario: Desktop report
- **WHEN** a run delivers completed trials on a desktop screen
- **THEN** summary cards appear in three columns, the Damage Timeline chart spans the report width, three contribution distributions share a row, and actions and field time share a row
- **AND** energy source rows show each character's contribution to the selected gross, retained or overflow accounting without duplicate labels for specialized actions

#### Scenario: Damage timeline view and victory horizon
- **WHEN** a run completes under `stop=victory`
- **THEN** the Damage Timeline chart displays damage over time and cumulative damage toggled via a selector
- **AND** the timeline X-axis bounds to the actual elapsed duration of the run rather than the maximum safety horizon

#### Scenario: Narrow report
- **WHEN** the report is viewed at a 390 pixel viewport width
- **THEN** chart panels stack into one column, statistics remain readable, and controls and charts stay within the viewport

#### Scenario: Results view export and compact header
- **WHEN** the Results view is active
- **THEN** the top action bar displays an Export report dropdown button in place of the Run button
- **AND** clicking Export report opens its format menu without an intermediate dialog
- **AND** selecting an available format directly downloads the generated report file
- **AND** the downloaded report file name includes a timestamp in `YYYY-MM-DD_HH-mm-ss` format and a descriptive suffix
- **AND** the view heading, intro text, and action controls share a compact header row without dead empty space above results
- **AND** the redundant iteration toolbar below party cards is omitted

### Requirement: Reproducible corrected Insight result

The corrected Insight preset SHALL retain its stable identity, equipment, roster and fifteen-line comparison budget, with Sakiri's selected-node substitution documented. Its ranked result SHALL come from all 1000 supported, complete trials over 120 relative seconds using current engine/source identities. Exact source loading, Worker execution and Replay SHALL agree.

#### Scenario: Regenerate after the combat correction
- **WHEN** the corrected source and engine are delivered
- **THEN** its catalog result is regenerated from the exact source and current WASM rather than reusing the old simplified rotation's score
- **AND** affected shared-engine results are refreshed while other authored preset bytes, including S5, remain unchanged
- **AND** incomplete trials, missing form prerequisites and unsupported dependencies cannot produce a successful numeric ranking

#### Scenario: Explain Sakiri's measured contribution
- **GIVEN** matched runs of the corrected rotation with Sakiri A4 absent or selected
- **WHEN** the contribution is reviewed under identical gear, resources, seeds and horizon
- **THEN** the comparison retains actual ATK grants, recipients, buff uptime and affected damage alongside the total-DPS difference
- **AND** the delivered preset has exactly Sakiri `[4]` and Daffodill `[3,4,5]` without increasing either character's selected-node count

#### Scenario: Clock-policy change invalidates prior scores
- **GIVEN** a retained catalog score uses the previous clock identity or absolute-duration policy
- **WHEN** the current engine evaluates its eligibility for comparison
- **THEN** that score is stale until explicitly regenerated under the current relative-duration and timer-policy identity
- **AND** editing the clock policy does not automatically launch a full catalog recalculation or present stale values as current rankings

### Requirement: Duration basis selection

Damage Per Second (DPS) and Field Time Distribution SHALL each provide an upper-right Relative / Absolute button for one shared run selection, defaulting to Relative. Both buttons SHALL select native duration, DPS, retained/granted EPS, HPS, SHP, applicable histograms, actor/source/target contributions and field time together. Sim Duration (Dur) SHALL have no selector. The selection SHALL persist across navigation and incremental results without captions or tooltips.

#### Scenario: Inspect a run with pauses
- **GIVEN** completed seeds each last 120 relative seconds but have different absolute durations
- **WHEN** Results first displays their duration card
- **THEN** both buttons show Relative and every duration statistic reflects the 120-second relative distribution
- **AND** selecting Absolute updates every duration statistic to the delivered absolute distribution and all basis-dependent summaries and contributions to their absolute values

#### Scenario: Switch without changing the run
- **WHEN** the user changes the basis from either card
- **THEN** both buttons show the new basis and summary statistics, applicable histograms, DPS contribution charts and Field Time Distribution use that basis
- **AND** no simulation, replay or sample regeneration starts
- **AND** both duration distributions remain available through subsequent selection changes
- **AND** the absolute damage/cumulative timeline, Replay playback geometry, raw totals, source identity and completion status retain their meanings
- **AND** Team list rankings, exact sample DPS and comparison eligibility retain their canonical relative basis

#### Scenario: Accessible selection and report image
- **WHEN** either button is used by keyboard or viewed at a 390-pixel viewport or in a report image export
- **THEN** each button's current basis is identifiable without clipping and the exported image reflects the current selection
- **AND** embedded report data retains both native duration distributions and both sets of summary values, including field time
- **AND** each button retains a card-specific accessible name without visible explanatory text or a tooltip

#### Scenario: One selection across report views
- **GIVEN** Absolute is selected for a displayed run
- **WHEN** another completed chunk arrives or the user visits Replay and returns to Results
- **THEN** both buttons and every affected summary and chart retain Absolute
- **AND** a newly started or imported run defaults to Relative

### Requirement: Absolute playback with dual clock readouts

Replay SHALL use absolute elapsed time for its axis, seek cursor, event stepping and speed. It SHALL show separately labeled relative and absolute elapsed times and their run endpoints, and visually identify native timer-pause spans. Distinct absolute events SHALL remain individually inspectable within a relative-time plateau.

#### Scenario: Attacks during stopped time
- **GIVEN** a recorded timer pause covers absolute seconds 35 through 45 with attacks at 38 and 41
- **WHEN** Replay plays or seeks through the interval
- **THEN** the attacks occupy distinct absolute positions and can be inspected separately
- **AND** the relative readout stays at 35 seconds while the absolute readout advances
- **AND** the pause span is visibly identified without inventing enemy movement or geometry

#### Scenario: Forward and reverse stepping within a pause
- **WHEN** the user steps between events in either direction inside a timer pause
- **THEN** playback uses each event's original absolute timestamp and causal prefix to restore the native state
- **AND** sharing a relative timestamp cannot skip or merge distinct absolute events

#### Scenario: Ordinary Ultimate pause presentation
- **WHEN** Replay plays an Ultimate cinematic for a supported character other than Hotori
- **THEN** the relative readout pauses and the native interval is shaded using the same presentation as other timer pauses
- **AND** the absolute playhead continues and resumes relative progression at that Ultimate's actual cinematic release

#### Scenario: Partial sample and regenerated seed
- **WHEN** a failed sample is inspected or another completed seed is loaded
- **THEN** readouts and pause shading use that sample's own native durations and clipped intervals
- **AND** a regenerated completed sample is verified against its delivered seed summary before display

#### Scenario: Inspect different timer domains inside a pause
- **GIVEN** a sample includes a paused ordinary buff/cooldown and a deployed field whose lifetime progresses during Hotori active Time Stop
- **WHEN** the absolute cursor advances or seeks inside that interval
- **THEN** the inspector retains the ordinary timer remainders while the field can lose remaining lifetime and expire according to native observations
- **AND** presentation does not decrement all timers by the absolute cursor delta or infer exemptions from actor names

### Requirement: Explicit report time bases

Reports and exports SHALL retain the authored relative limit, both actual durations and both native summary bases, including field time. Whole-run DPS, EPS, HPS, SHP, duration and field time SHALL follow the shared selection without extra visible explanations. The absolute timeline title and Replay dual readouts SHALL identify their time axes. Raw totals SHALL retain their definitions. Canonical exact DPS and comparison eligibility SHALL remain relative.

#### Scenario: Restore exported clock data
- **WHEN** a current-format report with timer pauses is exported and imported without running a simulation
- **THEN** both duration distributions, both summary bases including field time, absolute timeline extent and detailed sample pause spans are restored from recorded data
- **AND** unsupported old contracts, missing field-time bases or inconsistent elapsed totals produce a readable import error without replacing existing results
- **AND** the imported run initially selects Relative and can switch to Absolute without simulation

#### Scenario: Zero relative duration
- **WHEN** a completed combat has zero relative duration and therefore unavailable relative time-normalized metrics
- **THEN** Results and Replay retain the damage and both durations, and show relative DPS, EPS, HPS and SHP as unavailable rather than zero or infinity
- **AND** unavailable relative DPS does not become a successful comparison through an import, filter or time-basis selection
- **AND** positive absolute duration permits otherwise supported absolute summary values without changing canonical relative eligibility

#### Scenario: Mixed seed availability
- **GIVEN** one completed seed has zero relative duration and another has positive relative duration
- **WHEN** their report statistics and histograms are inspected
- **THEN** each relative metric requiring the missing denominator is unavailable for the full seed set, without averaging only the defined subset
- **AND** absolute statistics use all eligible completed seeds with positive absolute duration

## ADDED Requirements

### Requirement: Recoverable scripts

Studio SHALL autosave local scripts by name and support opening, renaming and duplicating them. Team selection, imports and saving shared scripts SHALL preserve earlier local work.

#### Scenario: Experiment with a different build
- **GIVEN** a modified local draft
- **WHEN** the user loads a team, imports a script or report, saves a shared script or edits a duplicate
- **THEN** the previous source remains available from My scripts after reload when storage succeeds
- **AND** storage failure remains visible without blocking editing or execution

### Requirement: Interactive builds and diagnostic context

Simulator SHALL allow level, awakening nodes, purchased skills, QTE, weapon, refinement and cartridge edits from cards, expose portrait details and link contextual help to the bundled reference.

#### Scenario: Review and change a build
- **WHEN** the user applies a valid build change
- **THEN** the editor and card reflect the same source while executed results retain their original identity

#### Scenario: Fix an invalid script
- **WHEN** a source diagnostic blocks Run
- **THEN** Studio marks the source location, provides nearby feedback and navigation from the run controls, and labels any retained last valid cards as outdated and read-only

### Requirement: Compact Studio navigation

Studio SHALL avoid duplicate Simulator headings and give priority to working controls. New reports SHALL open at the top and Studio SHALL distinguish a changed draft from an existing execution.

#### Scenario: Run after scrolling
- **WHEN** the user starts a run near the end of the editor
- **THEN** the first report opens at the top without scrolling again on later chunks

#### Scenario: Phone inspection
- **WHEN** Studio is viewed at 390 pixels wide
- **THEN** the user can see DPS on the first report screen, access compact character cards, collapse the script and use default line wrapping without changing desktop defaults

### Requirement: Focused Replay inspection

Replay SHALL support zoom, interval selection, action labels and filters including hiding normal attacks, and exact inspection of densely packed actions in bounded lanes.

#### Scenario: Debug a long rotation
- **WHEN** the user examines an interval, filters actions and selects an event
- **THEN** the playback state reflects that event and the original event sequence remains available for stepping

#### Scenario: Investigate an aggregate timeline bucket
- **WHEN** the user activates a damage timeline location
- **THEN** Replay opens at the corresponding absolute time within a delivered trial, showing seed and event context and respecting the trial endpoint
