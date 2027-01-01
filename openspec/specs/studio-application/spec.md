# Studio application

## Purpose

Edit [scripts](../../../docs/NTE_DSL.md), run trials through the [Worker](../wasm-transport/spec.md) and inspect native results. See [file and link formats](reference.md) for portable encodings.

## Requirements

### Requirement: Executed source identity

Results, Replay and exports SHALL stay bound to the executed source, request and delivered observations.

#### Scenario: Edit after execution
- **WHEN** the draft changes
- **THEN** existing results retain their original source and request

### Requirement: Trial publication

Studio SHALL default to 1,000 trials and accept contiguous seed ranges with safe integer counts and endpoints without a separate application cap or default timeout. Publish the first completed prefix, intermediate updates adapted to publishing cost and the final outcome. Only success completes a task.

#### Scenario: Growing report
- **WHEN** more trials arrive after the initial report opens at the top
- **THEN** update the existing report without resetting scroll, filters or display choices

### Requirement: Stop and verified resume

Stop SHALL retain only the contiguous delivered prefix. Resume SHALL verify it in a fresh Worker before continuing. Samples and aggregates SHALL cover identical seeds.

#### Scenario: Edited draft
- **WHEN** the user resumes after editing
- **THEN** Rust verifies the prefix against the executed source and continues its remaining seeds

#### Scenario: Delayed chunk
- **WHEN** Stop follows publication of seed 42 while seed 45 has finished ahead of 43
- **THEN** retain only seed 42 and resume at 43, matching uninterrupted samples and statistics apart from wall time

#### Scenario: Reordered failures
- **WHEN** a later failure arrives first
- **THEN** report the earliest failing seed in request order, count only preceding successes and disable resume

### Requirement: Native observation rendering

Studio SHALL use native receipts for damage, resources, playback and exact exports. All views SHALL preserve model quality, completion and failure status.

#### Scenario: First seed fails
- **WHEN** a user inspects or exports the failure
- **THEN** retain the actual request, diagnostic, state and report without success statistics

### Requirement: Accessible results

Results SHALL show completed/requested iterations, duration, target count, sample event count and delivered statistics with units. Keep Save report available from Results. Charts SHALL support pointer and keyboard inspection. Keep summaries, timeline, distributions and actor breakdowns readable across screen sizes.

#### Scenario: Narrow screen
- **WHEN** the viewport is 390 px wide
- **THEN** stack charts without overflow, keep DPS visible on the first report screen and allow a collapsed script and wrapped editor lines

### Requirement: Time bases and support summaries

Results and exports SHALL use the [native per-trial summaries](../combat-execution/reference.md#reports-failures-and-horizon) for cards, distributions and contributions. DPS and Field Time Distribution control one shared basis, initially Relative for new or imported runs. Keep the requested limit, both actual durations, both sets of summaries and sample pauses.

#### Scenario: Change basis
- **WHEN** the user selects Absolute
- **THEN** switch duration, DPS, retained or granted EPS, gross HPS including overheal, available shield HP and field time together
- **AND** keep absorbed shield damage, raw totals, Replay, timeline, relative ranking and comparison eligibility unchanged without rerunning

#### Scenario: Fully paused seed
- **WHEN** any completed seed has zero relative duration
- **THEN** mark relative rates and SHP unavailable for the whole set while preserving defined absolute statistics
- **AND** include zero relative field time for that seed in each actor's mean and compute shares from the sum of means, showing an empty chart if the sum is zero

#### Scenario: Energy accounting
- **WHEN** multiple events from one source have the same displayed action label
- **THEN** combine their mean grants into one row stacked by recipient without combining uncertainty bounds
- **AND** distinguish retained, gross and overflow amounts, exclude initial energy from grants and preserve final ledgers across filtering

### Requirement: Target and contribution identity

Studio SHALL show target level, HP, DEF and resistances for all six elements and Mental. Missing overrides use the base resistance. Keep owner colors and legends consistent with selected characters and distinguish their elements from individual hit elements.

#### Scenario: Element overrides
- **WHEN** a dummy has base resistance 20% and Anima resistance 30%
- **THEN** show Anima at 30% and the other five elements and Mental at 20%

#### Scenario: Detailed source view
- **WHEN** a run starts or is imported
- **THEN** offer Detailed and By ability together and default Source DPS and Source Damage Instances to Detailed, distinguishing effects, combos, stances, weapon procs, summon owners and periodic sources
- **AND** name reactions separately and humanize unknown identifiers without duplicate bare ability titles

#### Scenario: Compact view
- **WHEN** the user selects By ability by keyboard or pointer
- **THEN** sum delivered means by owner and ability, label shared reaction rows Reactions and rank filtered rows by descending mean without effect intervals
- **AND** retain the mode across filters, basis changes and chunks, keeping Damage Instances available independently of DPS
- **AND** fold 20 or more displayed rows to the leading 15 with a reversible expansion control

### Requirement: Character actions and Esper Cycles

Actions SHALL default to mean admitted counts by owner and category. Damage share SHALL divide each category's mean rounded damage including overkill by the owner's total mean damage. A character without damage has an empty bar.

#### Scenario: Cancelled contacts
- **WHEN** an input admits a QTE and another ability before cancellation
- **THEN** count both once in their own categories, preserve their playback identity and exclude undelivered hits from damage share

#### Scenario: Available reactions
- **WHEN** a team can trigger reactions
- **THEN** show descending mean counts with name tie breaks, extrema and standard deviation, including available but untriggered reactions at zero
- **AND** include passive refreshes and reapplications and count each Charge or Discord occurrence once

### Requirement: Absolute damage timeline

Both timeline modes SHALL use absolute seconds through the longest completed trial, including victory. Use shared one-second bins doubled as necessary to stay within 240 bins. Merge on the coarsest delivered grid.

#### Scenario: Unequal durations
- **WHEN** one seed deals damage at absolute second 135 in a 120-relative-second run after another seed ended
- **THEN** show that hit at its absolute position and retain the shorter seed's cumulative total without later damage
- **AND** distinguish damage per second with extrema and clipped mean ± standard deviation from cumulative extrema and quartiles

### Requirement: Studio tools and script import

Menu SHALL open a nonmodal dropdown with a direction indicator. Load script SHALL accept text or JSON with source up to 50,000,000 bytes. Team cards and presets SHALL omit redundant line pointers and initial resource panels.

#### Scenario: Placement
- **WHEN** the user opens Menu
- **THEN** fit it above or below the button and dismiss it on action or outside click

#### Scenario: Import invalid source
- **WHEN** a script has syntax or semantic errors
- **THEN** save an editable Simulator draft with diagnostics, preserve it across reload and disable Run until valid

#### Scenario: Separate imports
- **WHEN** a user chooses Load script or Load report
- **THEN** script import preserves existing results while a valid report restores its source and results and opens Results

### Requirement: Catalog weapon artwork coverage

Studio SHALL map every [catalog weapon](../../../web/src/generated/catalog.json) to bundled WebP artwork.

#### Scenario: Equip a catalog weapon
- **WHEN** a party member equips any catalog Arc
- **THEN** the character card and weapon inspector show that Arc's artwork without a placeholder

### Requirement: Deduplicated trial report exports

Studio SHALL serialize the executed source, request, aggregate, samples and playback report once.

#### Scenario: Round trip
- **WHEN** a completed bundle is saved and loaded
- **THEN** restore playback and statistics without a second `selected_sample` payload

### Requirement: UI-owned event localization

Studio SHALL localize playback and search from structured receipts, trace fields and catalog templates.

#### Scenario: Display an event
- **WHEN** a hit, heal or grouped energy grant appears
- **THEN** resolve actors, actions and details without parsing trace prose

### Requirement: Normalized report and rational consumption

Studio SHALL validate normalized catalogs, delta frames, grouped energy grants and exact `numerator/denominator` strings.

#### Scenario: Scrub a compact report
- **WHEN** a live or imported report is inspected
- **THEN** reconstruct actor and buff snapshots, reconcile targets and energy and preserve wide fractions with `BigInt`

### Requirement: Accessible Team list

Team list SHALL open independently of the current tab. Provide keyboard access, constrained focus, scrollable rows, a reachable header and focus restoration. Show scenario, ordered slots, awakenings, inspectable equipment and saved DPS or its unavailable reason. Keep empty slots out of search.

#### Scenario: Inspect equipment near a list edge
- **WHEN** a player hovers or focuses equipment in Teams or Solo
- **THEN** show a single equipment tooltip inside the visible list area, including after scrolling

#### Scenario: Filter teams
- **WHEN** a user searches and toggles Include and Exclude portraits
- **THEN** match every whitespace-separated name term case-insensitively, require all inclusions and no exclusions, preserve order and show removable filters even with no matches
- **AND** clear each picker independently, dismiss the picker before the dialog and keep session filters

#### Scenario: Select a row
- **WHEN** a user opens a team
- **THEN** load the exact bundled script in Simulator without running it or replacing earlier results
- **AND** during execution allow inspection only and explain why loading is disabled

### Requirement: Curated continuing teams

Team list SHALL include each selectable [manifest](../../../presets/studio/index.json) entry once and preserve [required compositions](../../../web/tests/team_catalog.test.mjs). Each distinct team composition SHALL use a complete released party and a continuing rotation under the [comparison profile](../../../presets/studio/teams.md). Equipment and slot order alone do not define new compositions.

#### Scenario: Compare builds with Contemplative Cat
- **WHEN** a team or solo script equips `fork_mamen`
- **THEN** use T5 with `fons=1000000` and calculate the saved DPS with that refinement
- **AND** keep other S-rank Arcs at T1 and allow T1 or T5 for A-rank Arcs

#### Scenario: Validate a candidate
- **WHEN** checking a team for ranking
- **THEN** require every trial to reach the profile horizon without unsupported dependencies or admission failure
- **AND** continue normal support and carry decisions with earned resources and lawful handoffs until the endpoint, allowing a clipped final action

#### Scenario: Compare alternatives
- **WHEN** claiming an improvement
- **THEN** retain both sources, engine, common seeds, conditions and relevant buff or resource evidence, rerunning affected trials after any defect

### Requirement: Saved Team list results

Browsing SHALL use saved results without simulation. Rank by descending mean relative DPS with stable ties, including zero. Round for display and put unavailable entries last with reasons. Keep actual calculation identities.

#### Scenario: Changed source
- **WHEN** the current bundled script or engine differs from the saved calculation
- **THEN** allow the current script to load alongside the saved result and reject incompatible clock policies without recalculating

#### Scenario: Explicit refresh
- **WHEN** the [generator](../../../docs/DEVELOPMENT.md#studio-team-list-generation) refreshes results
- **THEN** reuse only matching script, engine, WASM and generator inputs, recompute all entries for release and replace failed scores with unavailable

### Requirement: Direct configuration export

Menu → Save script SHALL download the current script directly.

#### Scenario: Named party
- **WHEN** a configured draft is saved
- **THEN** the `.nte` filename includes `YYYY-MM-DD_HH-mm-ss` and human-readable character names

### Requirement: Modal dialog backdrop dismissal

Modal dialogs SHALL close via backdrop, Escape or Close.

#### Scenario: Outside click
- **WHEN** a click lands on the backdrop outside the dialog
- **THEN** run the normal dismissal handler

### Requirement: Portable reports

Save report SHALL offer JSON, compressed report and PNG with report in a keyboard-accessible menu. Follow the [container contract](reference.md#portable-report-container-v1) and limit file and decoded JSON independently to 100,000,000 bytes inclusive before reading, allocating or downloading.

#### Scenario: Active execution
- **WHEN** simulation or sample work continues
- **THEN** allow JSON and compressed snapshots only after delivery and explain why PNG is disabled

#### Scenario: Capture Results
- **WHEN** the user chooses PNG
- **THEN** include the current layout from team cards through final energy with artwork, filters and expanded content, excluding navigation, menus, comparison and run details
- **AND** embed the full report or show a preparation error without a partial download

#### Scenario: Restore any supported format
- **WHEN** a user imports a valid report
- **THEN** restore the original source, request, exact observations, aggregates and playback without simulation
- **AND** preserve failures and cancellations separately from successful prefixes without granting failed runs resume or comparison eligibility

#### Scenario: Invalid import
- **WHEN** the attachment, format, size, integrity, compilation, sample order, failure identity or clock data fails validation
- **THEN** give a specific readable error, preserve drafts and results, release resources and allow retry

### Requirement: Build identity and pickers

Studio SHALL provide separately named focusable links to the repository and [build source](../../../docs/BROWSER_DISTRIBUTION.md#studio-build-identity). Display the fixed build instant in viewer-local 24-hour time with semantic UTC. Keep dialogs named and operable without overflow.

#### Scenario: Character or equipment search
- **WHEN** the user filters a picker
- **THEN** retain alphabetical display-name order consistent with Team list filters and keyboard access to selection and dismissal

### Requirement: Share links

Studio SHALL support [team, Full and Short script links](reference.md#share-links) on the current deployment. Offer Full and Short beside Copy script link and explain what each preserves. Copying SHALL leave execution, draft, list and filters intact. Announce success accessibly, offer manual copying on clipboard failure and suggest Save script for oversized sources.

#### Scenario: Share a compact profile
- **WHEN** a user copies a Short link to an edited profile and opens it elsewhere
- **THEN** send the shortest supported binary encoding and identify it in the fragment prefix
- **AND** restore the same ordered tokens, including quoted text and exact numeric literals, with consistent spacing, line breaks and block indentation
- **AND** omit comments including the title and original layout, independently of any current preset

#### Scenario: Share an exact draft
- **WHEN** a user opens a Full link or an existing exact script link
- **THEN** restore the source unchanged, including comments, line endings and unfinished text

#### Scenario: Open a shared draft
- **WHEN** the user opens a valid fragment
- **THEN** handle only the latest navigation locally, preserve earlier work and show an editable temporary draft with ordinary diagnostics without running

#### Scenario: Rejected navigation
- **WHEN** a link is invalid, exceeds a decoding bound or arrives during execution
- **THEN** explain the cause, preserve current and saved drafts, execution and results and allow retry

### Requirement: Script settings

Settings SHALL edit [timing options](../../../docs/NTE_DSL.md#options) in source, preserving unrelated text and weapon-specific `fons`. Explain explicit and implicit switch delays, individual input hesitation and intentional waits.

#### Scenario: Limited dialog height
- **WHEN** the settings form exceeds the available dialog height
- **THEN** keep the apply action and options guide visible and allow the last field to scroll fully into view

#### Scenario: Edit timing
- **WHEN** a user applies input and swap delays
- **THEN** write positive delays in milliseconds at microsecond precision
- **AND** omit zero delays and reject invalid values without changing source

### Requirement: Studio language reference

Studio SHALL provide the complete bundled DSL reference offline, with section navigation, full-text search and copyable code. Help navigation SHALL preserve the current scenario URL and editor contents.

#### Scenario: Look up a field in a shared script
- **GIVEN** Studio is displaying a shared draft
- **WHEN** the reader searches for a field or follows a reference to another section
- **THEN** the relevant text is visible inside help and the shared draft and URL remain unchanged

#### Scenario: Copy a code sample
- **WHEN** the reader copies a code block
- **THEN** Studio copies the source without presentation markup or provides a manual copy fallback

#### Scenario: Open a team example
- **WHEN** the reader follows a team link in the reference
- **THEN** the matching Team list entry opens as a temporary draft in a separate Studio tab on the same deployment
- **AND** the original tab keeps its open reference and draft

### Requirement: Recoverable scripts

Studio SHALL autosave local scripts by name and support opening, renaming and duplicating them. Team selection, imports and saving shared scripts SHALL preserve earlier local work.

#### Scenario: Experiment with a different build
- **GIVEN** a modified local draft
- **WHEN** the user loads a team, imports a script or report, saves a shared script or edits a duplicate
- **THEN** the previous source remains available from My scripts after reload when storage succeeds
- **AND** storage failure remains visible without blocking editing or execution

#### Scenario: Browse many teams
- **WHEN** a player views or runs bundled teams without modifying them
- **THEN** My scripts does not accumulate a named entry per team
- **AND** editing or explicitly saving a preview creates a recoverable local script without replacing earlier work

#### Scenario: Manage scripts from navigation
- **WHEN** a player opens My scripts beside Team list
- **THEN** a compact list opens by the button, identifies the current saved script and opens a script in one selection
- **AND** each row offers rename and duplicate actions and eligible scripts allow confirmed deletion

#### Scenario: Clear local scripts
- **WHEN** the player requests Delete all
- **THEN** Studio SHALL ask for confirmation including the number of local scripts and leave them intact on cancellation
- **AND** confirmation clears all saved scripts including the active local script and keeps the library empty after a successful save and reload
- **AND** Studio preserves a team preview or temporary shared draft and otherwise opens a bundled team preview, keeping settings and results intact

### Requirement: Interactive builds and diagnostic context

Simulator SHALL allow level, awakening nodes, purchased skills, QTE, weapon, refinement, cartridge and additive stat edits from cards, expose portrait details and link contextual help to the bundled reference.

#### Scenario: Review and change a build
- **WHEN** the user applies a valid build change
- **THEN** the editor and card reflect the same source while executed results retain their original identity

#### Scenario: Fix an invalid script
- **WHEN** a source diagnostic blocks Run
- **THEN** Studio marks the source location, provides nearby feedback and navigation from the run controls, and labels any retained last valid cards as outdated and read-only

#### Scenario: Choose compatible equipment and investments
- **WHEN** a player opens the build editor
- **THEN** levels and caps stop at 80, level arrows move by ten, purchased abilities stop at 10 and refinement stops at 5
- **AND** set choices offer two or four pieces, both equipment menus show icons and only compatible weapons appear under their S, A or B ranks

#### Scenario: Apply a build before fixing the rotation
- **WHEN** a valid weapon change leaves an unsupported arc command in the script
- **THEN** Studio updates the editable cards and build declaration, preserves the authored rotation and reports the error
- **AND** Run stays disabled until the script is valid

#### Scenario: Edit levels within caps
- **WHEN** a player edits a character or weapon level or lowers its cap
- **THEN** the edited level cannot exceed that cap
- **AND** loading the build preserves the supplied values and raising a cap leaves the level unchanged

#### Scenario: Edit additions after the cartridge
- **WHEN** the player opens Edit build
- **THEN** fields after the cartridge show summed authored additions, retaining zero and leaving absent values blank
- **AND** clearing a field removes that key on Apply, consolidating remaining totals into one declaration and removing an empty declaration

#### Scenario: Compare a draft
- **WHEN** a player switches from Edit build to Stats
- **THEN** Studio inspects the draft without changing the source and compares it with the original build, marking increases in green and decreases in red with directional arrows
- **AND** signed relative changes in parentheses compare multipliers for bonuses, so 100% to 110% CRIT DMG shows +5%
- **AND** a gain from zero shows no relative percentage and a drop to zero remains visible
- **AND** an invalid draft shows an error and stays editable

### Requirement: Script names

Studio SHALL support inline names, optional [portable names](reference.md#script-names) and automatic party names. Disambiguate local collisions and keep shared drafts temporary until explicitly saved.

#### Scenario: Rename
- **WHEN** the user confirms a new name
- **THEN** update an existing tag or keep an untagged name local, preserving result freshness and the original executed source
- **AND** allow cancellation without changes

#### Scenario: Import, open a link or replace the entire editor
- **WHEN** the source lacks a valid name
- **THEN** use the inspected party in slot order or Untitled, keeping automatic titles responsive to party changes and manual names stable through ordinary edits

### Requirement: Verified Replay

Replay SHALL show both elapsed times and endpoints with an initially absolute axis. Playback and time seeking SHALL follow the selected clock. Changing the axis SHALL preserve absolute cursor, speed, causal prefixes and event stepping. Verify regenerated samples against their delivered summaries before display.

#### Scenario: Two events share a relative timestamp
- **WHEN** a native pause separates the events
- **THEN** shade the sample's actual pause on the absolute axis and keep each event independently selectable
- **AND** use recorded clock domains for timer remainders and committed state frames without exposing intermediate callbacks

#### Scenario: Timeline selection
- **WHEN** the user activates an aggregate timeline bucket
- **THEN** open Replay for the loaded seed at the largest rounded hit, taking the earliest tie. Include the left edge of each bucket and the right edge only at the final endpoint
- **AND** for an empty bucket explain the absence and seek to its start or the trial endpoint

#### Scenario: Relative playback reaches a pause
- **WHEN** playback or a time seek reaches a cinematic or active Time Stop in Relative
- **THEN** jump to the end of the combined pause, retain all recorded effects and apply any remaining playback time at the selected speed
- **AND** reach the final state if the pause spans the rest of the sample, even at zero relative duration

#### Scenario: Inspect a skipped hit
- **WHEN** a player steps to a hit inside a pause and switches to Absolute
- **THEN** keep that exact event selected and play the rest of the pause at the selected speed

### Requirement: Focused Replay inspection

Replay SHALL support zoom, interval selection, action labels and filters including hiding normal attacks, and exact inspection of densely packed actions.

#### Scenario: Debug a long rotation
- **WHEN** the user examines an interval, filters actions and selects an event
- **THEN** the playback state reflects that event and the original event sequence remains available for stepping

#### Scenario: Inspect crowded inputs
- **WHEN** a player opens a numbered marker
- **THEN** a nonmodal popover next to the marker identifies each action by its legend symbol and selects the exact event
- **AND** the player can disable grouping to show individual actions on additional rows

### Requirement: Compact run history

Compare SHALL offer two searchable selectors and retain eligible completed local runs with executed scripts, paired measurements and contribution summaries. Exclude temporary shared drafts and imported reports from automatic history. Selecting B manually or swapping sides SHALL suspend following the latest completed run.

#### Scenario: History reaches capacity
- **WHEN** another run would exceed 1,000 runs or 32 MiB of compressed payloads
- **THEN** evict the oldest unselected runs first

#### Scenario: Iterate on an existing baseline
- **WHEN** another complete run finishes after a baseline was pinned
- **THEN** A remains pinned and an automatically following B shows the new run
- **AND** selecting an older run or swapping sides leaves the editor and Replay unchanged

#### Scenario: Review earlier work
- **WHEN** Studio reloads with persistent storage available
- **THEN** the user can reopen saved comparisons, inspect executed script differences and remove stored history

#### Scenario: History cannot be saved
- **WHEN** browser storage is unavailable
- **THEN** Studio reports the limitation and allows comparison within the session

### Requirement: Paired Studio measurements

Studio SHALL compare only complete, modeled runs with defined relative DPS, matching engine and scenario context and identical seed sequences. It SHALL present B minus A with signed changes, per-seed distributions, ties, character metrics and filterable full and compact source rows without repeating simulation.

#### Scenario: Identify runs
- **WHEN** the history has only a baseline
- **THEN** prompt the player to run another simulation under matching conditions
- **WHEN** both runs share a name on a narrow screen
- **THEN** retain their run numbers beside their roles and distinguish automatic selection from manual selection

#### Scenario: Comparable runs
- **WHEN** A and B have identical conditions and seeds and different builds or rotations
- **THEN** the report shows both measurements, their difference, percentages where defined, and signed contributions by character and source
- **AND** show actual relative durations for victory, omit percentages for a zero baseline and align sources by slot and ability plus effect in Detailed mode
- **AND** show the DPS means and their difference to hundredths, label the distribution direction and pair counts, and default source grouping to By ability

#### Scenario: Invalid comparison
- **WHEN** either run is incomplete, unsupported, corrupt or incompatible
- **THEN** Studio does not report a successful comparison for the pair

### Requirement: Replay inspection and readable character stats

Studio SHALL keep Combat playback controls, rotation lanes and event stepping intact and provide readable state and event inspection below playback in the Studio theme. Studio SHALL omit technical sample preparation, CSV, raw state, build contribution and exact build panels from this workflow.

Combat state SHALL group repeated effects and follow the active character unless the user pins one character or target until released or replaced.

Target stats SHALL use the character-stat display.

#### Scenario: Pin and release a row
- **WHEN** the user activates a character or target row
- **THEN** a border identifies the pinned row and its details follow the current frame through character switches
- **AND** activating the same row removes the border and immediately resumes following the active character

#### Scenario: Inspect a combat frame
- **WHEN** the user inspects an event or seeks through combat
- **THEN** the party and targets show the corresponding recorded frame, including initial Cycle when its ledger is inactive, distinct personal resources and active shields alongside HP
- **AND** selecting a row reveals applicable stats, active effects and recorded timers without a nested state scrollbar or raw rational text
- **AND** unavailable observations do not imply zero balances or readiness
- **AND** Full DMG Bonus combines universal and own-element bonuses, separating packet-specific effects, penetration and DEF ignore

#### Scenario: Inspect repeated effects
- **WHEN** three or more independent instances of the same effect share a source, exact bonus and conditions, even with identical deadlines
- **THEN** a collapsed row shows the name, × count and earliest countdown prefixed with an asterisk
- **AND** each bonus shows the total before its breakdown (count × per-instance value), calculated before display rounding
- **AND** the row sorts by that countdown and a disclosure arrow distinguishes the group from a single stacked effect
- **AND** expanding the row hides the group count and asterisk, shows the earliest instance with its own bonus in the header and lists only the remaining instances below it in expiry order
- **AND** activating the header again restores the collapsed row
- **AND** one or two instances appear separately in the normal expiry order
- **AND** each group remembers its expansion through seeking, temporary disappearance and row changes until another seed loads

#### Scenario: Inspect a debuffed target
- **WHEN** the user pins a target with recorded DEF, ATK or resistance reductions
- **THEN** its stat rows show the initial values and red decreases, with the resulting values and individual terms in their tooltips
- **AND** resistance labels omit "base", element-key aliases are not counted twice, and attacker-specific penetration and DEF ignore stay outside the target stats
- **AND** DEF reductions use base DEF and cannot reduce DEF below zero, while resistance reductions may produce negative resistance
- **AND** effect expiry, stacks, target selection and rewinding follow the recorded frame without rerunning the simulation
- **AND** if the cursor crosses an effect expiry between recorded frames, the effect list expires independently and the stats identify their recorded time, as for character stats

#### Scenario: Inspect a log entry
- **WHEN** the user selects a log event
- **THEN** playback pauses at that entry, its readable details persist and can be copied
- **AND** a linked source location opens the original executed script, independent of draft edits
- **AND** search and actor and event filters remain available

#### Scenario: Inspect a build
- **WHEN** the user opens a character or edits a build in Simulator
- **THEN** formatted stats, changes and unmodeled warnings remain visible without contribution tables, raw exact tooltips or serialized initial state

### Requirement: Floating replay player

Studio SHALL present exactly one compact player fixed to a bottom corner of Replay. It SHALL start on the right by default and remember the chosen side when browser storage is available.

#### Scenario: Collapse the player
- **WHEN** the user collapses the player
- **THEN** keep play and pause, the selected clock and the expand control visible
- **AND** restore the full controls without interrupting playback or resetting the cursor, speed, clock or sample

#### Scenario: Move the player
- **WHEN** the user activates the side button immediately before Load
- **THEN** the player switches between the left and right edges without interrupting playback or changing the sample
- **AND** the button still works when storage is unavailable

#### Scenario: Inspect events while playing
- **WHEN** a user opens Replay and scrolls the event log
- **THEN** the controls remain within the viewport and the last event can scroll above them
- **AND** play, pause, restart, event stepping, seeking, speed, both clocks, time selection and sample loading remain available
- **AND** leaving Replay hides the player

#### Scenario: Return to Replay
- **WHEN** the user returns to Replay for the same run
- **THEN** the floating player retains the cursor, speed, time basis and sample

### Requirement: Independent Replay panel visibility

Studio SHALL provide separate upper-right collapse controls for the party and targets, Rotation, Combat state and Combat event log. Expanded panels SHALL retain their content layout. Studio SHALL remember each choice locally across runs and reloads when browser storage is available.

#### Scenario: Focus on one part of playback
- **WHEN** a user activates the minus on any expanded panel
- **THEN** only a narrow labeled strip with a plus remains for that panel and its contents stop rendering
- **AND** other panels and the floating player remain usable, even when every panel is collapsed

#### Scenario: Restore a panel
- **WHEN** a user activates the plus after moving the playback cursor
- **THEN** that panel opens at the current cursor without changing the sample or playback position

#### Scenario: Storage is unavailable
- **WHEN** Studio cannot access the saved choices
- **THEN** panels start expanded and their controls still work in the current view

### Requirement: Puka Boot Camp setting

Settings SHALL expose the optional `puka` level as Puka Boot Camp and preserve unrelated source when applying edits.

#### Scenario: Omission and zero
- **WHEN** a user opens Settings for a script without `puka`
- **THEN** the field is empty and applying unchanged settings leaves the option absent
- **WHEN** the user applies zero and reopens Settings
- **THEN** the script contains `puka=0` and the field displays zero
- **WHEN** the user clears the field and applies
- **THEN** the script omits the option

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

### Requirement: Inline Replay calculation

The Combat event log SHALL offer a collapsed Calculation control for a selected hit alongside source navigation and copying. The inline section SHALL show verified [damage factors](../combat-execution/spec.md#requirement-inspect-effective-hit-factors), expandable bonus contributions, the rounded result and the sum of rounded hits in the selected cast.

#### Scenario: Select another hit of a cast
- **WHEN** a player selects a hit in the strip, including one sharing its timestamp with another
- **THEN** pause on its exact log entry, retain the expanded calculation and show the corresponding target, script and damage
- **AND** keep navigation within the active log filters and distinguish repeated casts and unrelated sources

#### Scenario: Move away from a hit
- **WHEN** playback advances or a non-damage event is selected
- **THEN** keep ordinary event inspection available without opening a calculation or displaying stale factors

#### Scenario: Unavailable or stale evidence
- **WHEN** the current seed cannot be verified or the selected hit uses a different calculation
- **THEN** retain the recorded hit result and make unavailable detail explicit

### Requirement: Inline trial recovery

Studio SHALL show a failed trial's [native diagnostic](../combat-execution/reference.md#reports-failures-and-horizon) beside its source line when the draft matches the execution. Preserve access to the original failure report and distinguish a single-seed check from a batch run.

#### Scenario: Duplicate swap
- **WHEN** a trial rejects the second of two consecutive identical standalone swaps to the already active character
- **THEN** show the failing command, reason, time and excluded seed in the editor and offer to remove the duplicate and retry that seed
- **AND** apply the correction only on request, leaving other commands intact

#### Scenario: Retry a seed
- **WHEN** a player checks a corrected draft against the failed seed
- **THEN** show the outcome of that seed alone and leave the original batch statistics and report unchanged

#### Scenario: Changed or unlocated source
- **WHEN** the current draft differs from the failing source or the failure has no source location
- **THEN** keep the failure accessible without marking an unrelated line or applying an automatic repair

#### Scenario: Inspect a misspelled action
- **WHEN** a player opens a compile diagnostic for an action with two letters transposed
- **THEN** offer the corrected spelling if exactly one such change compiles, and keep Run disabled until the script compiles

#### Scenario: Worker interruption
- **WHEN** a Worker fails without returning a trial and the draft is unchanged
- **THEN** show the error with a retry action, omit progress and start a fresh run only on request

### Requirement: Zero gender control
The build dialog SHALL expose a labeled, keyboard-accessible Male or Female choice only for Zero and save it through [source editing](../script-inspection/spec.md).

#### Scenario: Choose and reopen
- **WHEN** a player opens Zero without an authored gender
- **THEN** the control shows Male
- **WHEN** the player selects Female, applies the change and reopens Zero
- **THEN** the control shows Female

### Requirement: Playable Team list rotations

Selectable Team list examples SHALL follow the [rotation guidelines](../../../presets/studio/teams.md#writing-team-list-rotations) while retaining the shared comparison profile. These authoring rules apply only to curated examples.

#### Scenario: Repeat a team sequence
- **WHEN** a player follows a curated rotation
- **THEN** the swap order and local decisions can be reproduced from practiced sequences and visible cues
- **AND** the rotation avoids simulation clock scheduling, hidden off-field cooldown or energy checks and repeated micro-waits for precise timing

#### Scenario: Wait for a visible cue
- **WHEN** an active character needs a visible cooldown or stack threshold
- **THEN** the rotation may wait for that cue, including when a Normal would interrupt buildup

### Requirement: Rotation warning strip

Studio SHALL expose strict admission in settings and show draft differences, rotation warnings and [CRIT information](../script-execution/spec.md#requirement-relaxed-critical-chance) in one strip below progress. Count categories, summarizing a lone category. Group rows by type and character. List warnings first with affected iterations, time lost, skipped actions and bounded line samples tied to the executed source. Use yellow for warnings and green for information.

#### Scenario: Excess CRIT Rate
- **WHEN** several characters exceed the cap
- **THEN** one green heading covers all of them, each with its own hit counts and share, damage share and minimum, mean and maximum excess

#### Scenario: Edit after a run with warnings
- **WHEN** a draft diverges from a completed run with rotation warnings
- **THEN** the previous iteration counts and timing remain visible across views as the last run without a filled progress bar
- **AND** expanding the strip shows the original run's warnings

#### Scenario: Clean run
- **WHEN** the current script completes without notifications
- **THEN** the strip is absent

#### Scenario: Mixed results
- **WHEN** one warning category and two characters above the cap occur together
- **THEN** one yellow disclosure shows two notifications

### Requirement: Character and weapon gallery filters

Studio SHALL offer Filters immediately before Close in the Characters and Weapons search dialogs. Both SHALL filter the [catalog](../../../web/src/generated/catalog.json) by grade and compatible Arc type with its icon. Characters SHALL also filter by element and primary role. Results SHALL match the query and at least one selected value in each active group. Studio SHALL gray out and disable incompatible choices using only the other filter groups, ignoring search text.

#### Scenario: Find a character
- **WHEN** a player selects A, Anima, Damage and Liquid
- **THEN** the gallery offers Mint and preserves her copyable character snippet

#### Scenario: Narrow weapon search
- **WHEN** a player selects S and A with Liquid in Weapons
- **THEN** only matching Liquid Arcs of either grade appear and character-only filters are absent
- **AND** clearing the filters preserves the search text and restores all its matches

#### Scenario: Copy equipment into an existing build
- **WHEN** a player selects an item in Weapons or Cartridges
- **THEN** Studio copies only the script ID shown on the card and leaves the draft unchanged
- **AND** if clipboard access fails, Studio offers the same ID for manual copying

#### Scenario: Check compatibility while searching
- **WHEN** a player selects A and Anima and searches for a missing name
- **THEN** Liquid and Damage remain selectable while Gas and Buff are gray and disabled
- **AND** clearing the query leaves availability unchanged

### Requirement: Studio site tools

Studio SHALL expose optional WebMCP tools to read the current draft, consult the [script reference](../../../docs/NTE_DSL.md), validate scripts, run trials, inspect the active result and open a validated variant as a separate local script. Tool discovery or registration failure SHALL leave normal Studio use available.

#### Scenario: Check an alternative
- **WHEN** an agent requests a reference section or validates a candidate with a syntax error
- **THEN** return the section or compiler diagnostics and preserve the draft and run

#### Scenario: Simulate a candidate
- **WHEN** an agent runs a valid candidate
- **THEN** use Studio's visible execution and Stop controls, keep the draft intact and identify the executed source when reading results
- **AND** return damage and both DPS time bases only for completed, comparison-eligible runs

#### Scenario: Protect work
- **WHEN** a request would interrupt a busy simulation or discard an edited temporary draft without consent
- **THEN** preserve that work
- **AND** opening an accepted candidate keeps existing local scripts available

#### Scenario: Browser without site tools
- **WHEN** the browser lacks WebMCP or refuses registration
- **THEN** the user can still edit and simulate normally

### Requirement: Agent script editing and comparison

Studio site tools SHALL support revision-checked replacement and targeted edits of the active draft, and compare multiple candidate scripts under the same conditions as Studio Compare.

#### Scenario: Apply a revision
- **WHEN** an agent submits a full script or unique, disjoint literal replacements against the revision returned with the current draft
- **THEN** compile the complete proposed source before applying it as one editor change, preserve untouched text and report the resulting revision
- **AND** keep existing results tied to the executed source

#### Scenario: Reject unsafe edits
- **WHEN** the revision has changed, any match is missing, ambiguous or overlapping, or the proposal fails validation
- **THEN** explain the failure and leave the entire draft unchanged

#### Scenario: Compare rotations
- **WHEN** the agent supplies one or more variants and a baseline or uses the current draft as baseline
- **THEN** run each on the baseline seed range and return ordered mean damage, relative DPS and candidate-minus-baseline DPS differences for eligible matches
- **AND** report incompatible, failed or incomplete candidates without scores and stop if the baseline fails
- **AND** allow cancellation and preserve the draft, current report and saved history

### Requirement: Selectable damage distributions

The DPS card SHALL default to Character and preserve owner colors. Element SHALL combine positive Mental DPS across owners and group remaining DPS by character element using [native summaries](../combat-execution/reference.md#reports-failures-and-horizon).

#### Scenario: Select character elements
- **WHEN** the user selects character elements by keyboard or pointer
- **THEN** the same card groups the remaining actor DPS by character element after allocating Mental DPS once
- **AND** the selection survives shared time-basis changes and delivered chunks without rerunning simulation

#### Scenario: Mixed damage
- **WHEN** a Psyche actor contributes 80 DPS including 30 Mental DPS and a Chaos actor contributes 20 DPS entirely from Nova
- **THEN** Element shows 50% Psyche and 50% Mental while Character retains 80% and 20%
- **AND** a run without Mental damage has no Mental slice

### Requirement: Character damage per field second

Results SHALL show a separate DPS by Field Time pie following the shared Relative / Absolute basis. Each actor's value SHALL divide mean total damage by mean field time in seconds, including off-field damage. Normalize shares by the sum of these rates, not team DPS, and do not imply per-trial rate uncertainty.

#### Scenario: Change field-time basis
- **GIVEN** an actor with mean damage 1,200, mean relative field time 3 seconds and mean absolute field time 4 seconds
- **WHEN** the user switches from Relative to Absolute
- **THEN** that actor's damage per field second changes from 400 to 300 without rerunning simulation or changing the distribution selection

#### Scenario: No field time
- **WHEN** an actor's mean field time is zero in the selected basis
- **THEN** show that actor's rate as unavailable without displaying infinity or a fabricated zero
- **AND** retain defined rates for other actors

#### Scenario: Paused relative run
- **WHEN** relative DPS is unavailable for the seed set
- **THEN** retain the existing unavailable-relative-rates behavior and allow defined Absolute results

### Requirement: Script formatting

Studio SHALL use the same layout for Short link restoration and on-demand editor formatting. Preserve token order and spelling. Repeating the operation SHALL leave the formatted script unchanged.

#### Scenario: Read a rotation
- **WHEN** a rotation contains a short readiness check inside a longer loop
- **THEN** keep the check and its action on one line and indent it inside the loop

#### Scenario: Format a draft
- **WHEN** a user formats a draft
- **THEN** preserve comments and the title, keep the draft editable and allow undo
- **AND** leave the source untouched if formatting cannot preserve its tokens

### Requirement: Separate authored modifier editor

Below equipment, a static Added heading SHALL precede stats and modifiers tabs, defaulting to stats. The modifiers tab SHALL label the divider Resistance penetration without adding height or persistent help text. Top-level Edit build and read-only Stats SHALL remain unchanged. Switching tabs SHALL preserve drafts. Apply SHALL update both groups with source-preserving edits. Cancel SHALL discard both drafts. Blank SHALL omit keys and zero SHALL retain them.

#### Scenario: Open and switch modifier editing
- **WHEN** a player opens a build for editing
- **THEN** the nested stats tab is selected beside the noninteractive Added heading and displays only ordinary stat inputs
- **AND** selecting its modifiers tab exposes Attack, Skill, Burst and Summon damage bonuses plus common, elemental and Mental penetration inputs
- **AND** the Resistance penetration divider introduces the All types field and individual overrides, with a tooltip explaining how they apply to the target's resistance
- **AND** equipment and investment controls remain visible above that section, with no top-level modifiers tab

#### Scenario: Switch addition panels without resizing
- **GIVEN** the editor is open at a desktop or narrow viewport size
- **WHEN** the player switches between stats and modifiers in either direction
- **THEN** the dialog dimensions and positions of its top tabs and submit controls remain unchanged
- **AND** inactive inputs stay outside the focus order without losing their draft values

#### Scenario: Apply edits from either view
- **GIVEN** a draft contains an HP addition and explicit zero Mental penetration
- **WHEN** the player switches views and applies
- **THEN** both edits appear in the script and unrelated comments, declarations and rotation remain intact
- **AND** reopening selects the nested stats tab and preserves the saved override

#### Scenario: Cancel a cross-view draft
- **WHEN** a player changes a modifier and a stat, switches views and cancels
- **THEN** neither change reaches the script

### Requirement: Solo DPS ranking

Team list SHALL offer one continuing single-actor script per playable character including supports and each Zero avatar, under the [comparison profile](../../../presets/studio/teams.md). Compare compatible Arcs including non-signatures, a single two- or four-piece set and individualized stats within the layout budget.

#### Scenario: Compare Zero avatars
- **WHEN** searching for Zero in Solo
- **THEN** show distinct male and female rows with independently calculated DPS, ranks and share links
- **AND** opening either row loads the matching avatar

#### Scenario: Browse solo builds
- **WHEN** switching to Solo before the search field
- **THEN** preserve dialog dimensions, disable and dim roster filters, and show compact ranked builds in two columns where space permits
- **AND** keep global solo ranks during name search, equipment inspection, script loading and sharing

#### Scenario: Resume teams
- **WHEN** returning to Teams
- **THEN** restore team search, roster selections and scroll position without applying solo search

### Requirement: Personal bonuses in Combat state

For a character with [personal target bonuses](../combat-execution/spec.md#requirement-personal-damage-bonuses-against-a-target), Studio SHALL display applicable bonuses in Active effects with their source, qualifying condition, damage channel and countdown when timed. With multiple living targets the user SHALL be able to change the comparison target independently of the pinned row. Full DMG Bonus and target stats SHALL retain their existing scope.

#### Scenario: Compare two targets
- **WHEN** Skia has two marked targets and her weapon grants extra Lakshana damage against only the first
- **THEN** switching the comparison to the second retains Skia A3 and removes only the conditional weapon line
- **AND** the base weapon benefit and its own timer remain visible once

#### Scenario: Lose a comparison target
- **WHEN** a target dies during playback
- **THEN** the picker lists living targets in green with their original numbers and retains the selected target if alive, otherwise using the first survivor
- **AND** with one survivor, show its bonuses without the picker or comparison label
- **AND** with no survivors, hide both controls and all personal target bonuses
- **AND** rewinding restores the user's selection when that target is alive again

#### Scenario: Follow playback
- **WHEN** the user pins another character, examines a target, steps through events or seeks backwards
- **THEN** the selected comparison target is retained within the sample, and only the inspected character's applicable bonuses appear
- **AND** each timed line disappears at its own deadline even between frames
- **AND** target rows retain their existing effects without listing personal attack bonuses
