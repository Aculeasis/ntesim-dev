# Browser application contract

Detailed interface and model reference for this [capability](spec.md). Requirements and scenarios live in that spec; this reference retains formats, bounds and technical rationale.

[Web architecture](../../../docs/WEB_ARCHITECTURE.md) owns module/build boundaries; [NTE DSL](../../../docs/NTE_DSL.md) owns syntax. Studio runs the shared live Rust source executor in a Worker. Rust owns trial observations and quality; display catalogs and charts cannot upgrade the engine's evidence assessment.

Team cards and editor diagnostics consume the shared [Rust script API](../script-inspection/reference.md); localized display metadata is separate from canonical party/stat output. [Development](../../../docs/DEVELOPMENT.md#choosing-checks) defines the applicable browser checks.

## Inputs and views

- Configuration is the single source of truth. Settings edits effective source declarations, preserves unrelated text and verifies the resulting values. Syntax/compile errors carry line/column and block Run; no hidden actor fixture defaults.
- Simulator shows the draft; Results and Replay bind the executed source/request and delivered observations. Editing the draft never alters an executed result. Team cards and build previews show formatted totals and changes. Contribution tables, raw build snapshots and exact rational tooltips stay out of these views.
- Open a Simulator portrait for **Stats** or a build field to edit that character. Level controls step by ten up to 80 and accept exact input. Loading preserves the original levels. Character and weapon levels are limited by their respective caps when edited. Lowering a cap clamps the level and raising it leaves the level unchanged. Purchased skills and QTE stop at 10, refinement at 5. The card offers two or four set pieces. Both equipment menus show icons. Weapons appear by S, A and B rank, filtered by Rust for character compatibility. Apply accepts a valid build even if the rotation needs changes. You can still edit the cards and fix the script before running. Go to line selects the declaration. If the current team cannot be inspected, retained cards are read-only. The error control selects the diagnostic range.
- **Added stats** shows the sum of each authored [addition](../../../docs/NTE_DSL.md#additional-stats) after the cartridge. Enter percentages in percentage units (12.5 for 12.5%), flat values in points or either as an exact fraction. Blank fields omit the key. Zero is explicit. Changing these totals consolidates them into one declaration. Clearing every field removes the declaration.
- Switching from **Edit build** to **Stats** inspects the draft without changing the script. Green up arrows and red down arrows compare with the opening build. The signed percentage is the relative change in the stat or its multiplier. For additive bonuses compare one plus each bonus (100% to 110% CRIT DMG gives +5%). Compare CRIT Rate and full efficiency multipliers directly. Omit the percentage for an increase from zero and keep decreases to zero visible. These comparisons describe individual stats, independent of rotation damage.
- The compact header shows the current script name. On phones the build identity expands on demand, the script can collapse, wrapping defaults on independently and the report puts summary metrics first.
- Native elements, names and packet labels are presentation metadata. English fallback labels and readable event templates retain raw identifiers/receipts in exports. Unknown observations are unavailable, not zero.
- Keyboard/focus/hover card details, editor search, responsive layout and reduced-motion behavior remain usable across Simulator/Results/Replay/Compare.
- The **Language & supported mechanics** dialog bundles the [DSL reference](../../../docs/NTE_DSL.md) for offline use. Section links navigate within the dialog, preserving the current scenario URL. Search matches prose, table entries and code. Enter moves to the next match and Shift+Enter moves back. Team examples open selectable presets as shared drafts in new Studio tabs.

## Worker and trial lifecycle

Commands/responses use discriminated unions in web/src/infrastructure/worker/protocol.ts, with task IDs and sample offsets. Obsolete messages are ignored; invalid offsets and callback failures become visible failures.

Positive exact iteration counts have no application upper cap; default 1000. Initial/final seed arithmetic must remain a JavaScript safe integer. The default controller has no elapsed-time cutoff; explicit API timeouts are opt-in. Stop terminates the Worker and retains delivered work. Resume reconstructs and verifies that prefix through Rust in a fresh Worker before running the remaining seeds; it uses the executed source even when the editor draft has changed. Retry starts a new run. Only typed user cancellation is labelled Stopped; errors retain their actual cause. Messages and fatal errors from replaced Workers cannot affect the current task. See [browser lifecycle](../../../docs/BROWSER_LIFECYCLE.md).

Trial collection checks completion/invariants before aggregation. Seeds are contiguous; fixed mode is non-critical deterministic settlement. Random mode requires explicit research eligibility/roll/actor-stream hypotheses, including emitted child packets. More fixed seeds cannot manufacture variance.

Updates represent completed work, normally after the first sample, about 250ms of work and the final sample; only SUCCESS completes a task. Samples/observations stay in memory. No arbitrary-size or constant-memory guarantee is claimed.

## Observations and playback

Damage/accepted actions/field time and actor/source/target/time contributions derive from actual receipts. Damage belongs to the hit owner even off field. Empirical frequencies/mean/quantiles/box plots preserve discrete or constant outcomes; no fitted uncertainty distribution is fabricated.

Primary Damage and every damage contribution/bin sum each hit's already-rounded
damage with checked integer accumulation before conversion for statistics.
Damage includes overkill; HP loss remains separately capped by remaining target
HP. Both DPS bases divide this common total by actual elapsed seconds without
integer rounding of the rate. Exact sample diagnostics retain raw formula
fractions alongside the rounded hit and applied loss. Current exports and replay
use the same primary total, including amounts above JavaScript's safe integers.

Whole-run team, actor, source and target DPS use actual relative elapsed seconds by default, or actual absolute elapsed seconds when Absolute is selected. Native statistics summarize per-seed rates before aggregation; a seed with zero relative duration makes the full set's relative DPS unavailable, independently of raw combat completion. Damage and both duration distributions remain inspectable. The shared Relative / Absolute buttons in Damage Per Second (DPS) and Field Time Distribution select the summary basis for Dur, DPS, EPS, HPS, SHP, applicable histograms, actor/source/target DPS contributions and field time together. Selection is run-scoped, defaults to Relative on fresh/imported runs, persists across tab navigation and chunk delivery, and operates without engine requests or explanatory captions/tooltips. Canonical exact sample DPS, comparison eligibility and Team list rankings remain strictly relative.

Results show compact DPS, retained EPS, damage, gross HPS, effective shield HP (SHP) and duration summaries. Rust collects gross, applied and excess healing once from canonical healing receipts, including autonomous heals. Gross HPS divides gross healing (including overheal) by each trial's actual elapsed seconds in the selected basis (`relative_elapsed_us` or `absolute_elapsed_us / 1_000_000`) in HP/s. SHP averages remaining absorbable shield capacity on the active living actor over the completed trial, weighted by the selected clock's advancing time ($\int C(a)\,da$ vs $\int C(a)\,dR(a)$), in HP; distinct concurrent shields are additive following NTE settlement, replacement uses updated instance HP, switches restrict capacity to the currently active actor, defeated actors contribute zero, and idle intervals clip strictly at exact native expiry times. Shield absorption (`shield_absorbed`) is retained as a separate actual-damage total summing explicit shield absorption on incoming deliveries and redirected children, excluding immunity, other interception and unused shield capacity; it does not determine SHP. Zero activity with positive duration produces zero metrics; zero denominator leaves relative rates/SHP unavailable. HPS and SHP histograms and exports consume the same native per-trial values (`hps`, `shp`).

The timeline panel is titled `Damage Timeline (absolute time)` with options `Damage per second` and `Cumulative Damage`. Both span the report width on an explicitly absolute combat-seconds axis, using the largest completed native absolute endpoint for either stop policy, independently of the DPS-card basis selector. Damage at absolute 135 remains at 135 in a 120-relative-second run. Native aligned buckets start at one second and double width as needed to stay within 240 buckets; merging chunks promotes to the coarsest delivered dyadic grid without moving tail damage into the requested relative horizon. Shorter seeds contribute zero later bucket damage and retain their completed cumulative totals. Local bucket rates are damage per absolute second, separately labeled from whole-run DPS, with native statistics available on hover/focus. Damage shows mean/min/max and a mean ± standard-deviation band clipped to the observed range; cumulative damage shows min/max and p25/p50/p75 curves. Contribution pies precede ranked character/source bars, paired actions/field time and energy panels. Field Time Distribution displays each character's mean seconds as the active character across completed trials and their percentage share of the sum of those means on the selected basis, formatting native seconds and shares in inspection tooltips and legend rows and rendering an empty chart state when total field time on the selected basis is zero. Character colors follow actor slots and Source DPS shows a legend matching its owner filter. Native Scorch DoT, Blossom pistils, Nova and Hexed follow-ups have distinct source labels; summon damage retains its owner and effect identity. Character-element grouping describes character ownership rather than the element of every hit. The Source DPS and Source Damage Instances panel features a title-adjacent mode toggle between detailed (`full`, default) and compact (`comp`) views. In `comp`, rows group by owner slot and ability ID into effect-free ability totals (with shared reaction damage labeled `Reactions`), displaying only the mean for the selected metric and basis without interval bounds, error bars or effect suffixes. Source mode selection is run-scoped, defaults to `full` on new or imported runs, and is retained across Type, Character, DPS basis and result chunk updates. Folding applies based on the displayed row count (top 15 when 20 or more grouped or detailed rows). The NTE palette is Anima green, Psyche blue, Incantation red/pink, Chaos purple, Lakshana yellow and Cosmos pale white. Narrow screens stack chart panels. Run/Settings/Tools controls remain in document flow outside the editor.

Target cards show level, current/maximum HP, DEF and six named element-icon resistance entries. Explicit element resistance overrides replace the base value for that element; omitted elements use base resistance. Desktop overview panels fill the same row, with compact target contents and outcome histogram. Targets remain anonymous stationary dummies without position geometry.

Energy separates gross, retained and overflow, reconciling final ledgers. Initial energy is not generated energy; final energy is independent of the selected source view. Undeclared/zero intensity rows are omitted; declared display values cannot imply native intensity execution.

Energy-source rows group the same native source and event kind, with stacked mean grants by recipient. Gross/retained/overflow selections retain their units and reconcile to the displayed totals. Grouped means do not claim combined uncertainty bounds. Replay shows individual trial events for the loaded seed.

Replay keeps one floating player in a bottom corner while scrolling. It starts on the right. Use the arrow before **Load** to switch sides. Browser storage remembers the side across runs and reloads. Use the clock button beside **Load** or tap the time readout to switch between absolute and relative time. Playback drives Combat state and the event log. Combat state shows actors and targets above the log. Details follow the active character by default. Click a row to pin its details while the replay advances. A thin border marks the pin. Click the same row again to resume following the active character, or click another row to move the pin.

Initial Cycle fills in until its ledger starts. Personal balances use one entry per pool, preferring fractional balances and formatting them as decimals. Active shields appear alongside HP. The initial frame records per-slot `inspection` values for general stats and additional script counters. Later frames replace changed slots, including at the final boundary. Actor stats include general live buff modifiers. **Full DMG Bonus** combines universal bonuses with bonuses for the selected character’s own element at the recorded boundary. Combat stats show the build value followed by the signed change in combat. Hover over or focus a stat to see the individual recorded contributions and the total. The tooltip groups any remaining change into one term and also shows the universal and elemental subtotals for **Full DMG Bonus**. Penetration, DEF ignore and hit-specific bonuses are separate. Packet-specific outcomes belong to the hit inspector. Countdown labels use recorded clock domains. Selecting an event retains its exact playback step while the state panel shows the committed frame for that selection. Event details support copying and opening the associated executed source location. The Replay UI omits raw state dumps, native sample preparation, verification and CSV controls.

Each Replay panel has an upper-right minus button. Collapse Team and targets, Rotation, Combat state or Combat event log independently. Use the plus on the remaining strip to reopen it at the current cursor. Browser storage remembers the layout across runs and reloads. The floating player remains available when all panels are collapsed.

Playback validates `buff_catalog`, `buff_diff`, sparse `ActorStateDelta` folding, grouped `energy_fanout` grants, and final/idle-gap reconciliation via `validateStateTimeline` and `validateEnergy`, and applies recorded native state frames at microsecond timestamps and equal-time settlement boundaries, with exclusive hit/healing/trace prefixes and reversible event stepping (`StatePanel` resolves `ActiveBuffRef` entries against `buff_catalog` for inspection). Event titles, actors, and tooltips in `Localization.event` and `EventLog` are formatted purely from structured trace refs, payloads, and receipt catalogs without parsing trace prose. State is atomic within each recorded frame; individual trace rows do not establish intermediate callback state. Portrait cues illustrate events, not measured native animations/geometry. Missing observations require engine receipts before display. Recorded deadlines do not imply an inferred cooldown/readiness model. Applicable simplifications/omissions from the [DPS relevance policy](../product-scope/reference.md#dps-relevance-and-modeling-boundary) remain visible in reports and exports.

Playback reconciles target current and maximum HP using both hit receipts and
recorded structural HP changes. Damage totals come from hit receipts.

## Persistence, files and quality

Click the Simulator title or pencil to rename a script. Enter or the check mark saves and Escape or the cross cancels. Renaming a team preview saves a local script. Shared drafts stay temporary until explicitly saved. Local collisions get a numeric suffix.

To carry a name with the source, put `#@name="Akane Rin · Stain / Blackbird / Elyms / Linko"` on its own line before the first command. Studio reads the first valid nonempty JSON string in such a comment. Names are plain text limited to 120 Unicode code points. Studio replaces angle brackets and control or formatting characters with spaces and collapses whitespace. Renaming updates an existing tag with JSON escaping. Without a tag the rename stays local. Editing only the tag keeps results current and preserves the exact original run source.

Importing, opening a script link or pasting over the entire editor uses the tag or the current party in slot order, falling back to Untitled. Catalog previews keep their catalog title. Manual names survive ordinary edits. Automatic names follow the party.

My scripts autosaves the active source, named alternatives and editor preferences together in `ntesim_config_v3`. Duplicate before experimenting to keep a separate copy. Team list opens a replaceable preview. It survives reload without filling the named list. The first source change or Save current creates a named entry. Workspaces without a preview marker treat only exact default-named catalog sources as previews. Renames, explicit copies and modified sources remain available. Imports and explicitly saved links add scripts. An unreadable workspace, failed write or stale revision raises a warning. Export the current text before leaving when a write fails.

There is no historical key migration. Invalid drafts remain editable; storage failure does not prevent execution. Load script accepts text scripts and JSON containing source, up to 50,000,000 bytes. It loads the source as a local draft and surfaces syntax and semantic errors through editor diagnostics. Load report accepts JSON, `.nter` and PNG carrying a report, up to 100,000,000 bytes for the entire file and independently for decoded UTF-8 JSON. MB means 1,000,000 bytes; exactly each limit is allowed. Reports validate structure and source compilation before atomically replacing the draft and results, without starting a simulation. Exports preserve executed source/request, aggregate/samples, single raw report (`report`), and failure/cancellation context without duplicating a `selected_sample` copy.

**Compare** stores completed local simulations with modeled relative DPS. The first run becomes baseline A. Choose another baseline with the A picker or **Set B as baseline** in Compare. B follows the newest eligible run until manually selected. Swap exchanges the runs and suspends following. Search by script name, number or character. The matching filter checks engine identity, native comparison context and the exact seed range. Temporary shared drafts and imported reports stay out of automatic history.

Differences are B minus A using Studio's native per-seed observations. The histogram pairs equal seeds and separates ties. Percentages use A and are unavailable for a zero baseline. Victory shows mean actual relative time. Source rows align by actor slot and ability, plus effect in Full mode. View changes compares the two executed scripts. This does not edit the draft or replace Results or Replay.

IndexedDB retains a small index and separately compressed snapshots with script text, damage by seed, summary metrics and contributions. The snapshot stores actual relative elapsed microseconds once when shared or per seed when they vary. Studio reconstructs relative DPS from damage and elapsed time only when every result exactly matches the native value. Otherwise it stores the explicit DPS series. Retention stops at 1,000 runs or 32 MiB of compressed payloads. Oldest unselected runs expire first. Clear history removes saved comparisons. If storage is unavailable, changes remain in the session. For exact experiment receipts use the native comparison interface.

Save report opens an adaptive keyboard-operable menu: JSON, Compressed report and PNG with report. Selecting a format downloads a timestamped `YYYY-MM-DD_HH-mm-ss-report.json`, `.nter` or `.png`. JSON remains pretty printed; compressed forms encode the same bundle as compact UTF-8 JSON, preserving exact strings and wide integer digits through the lossless importer. Later draft edits do not change execution identity. PNG requires stable delivered results; active simulation/sample work explains its disabled entry. Preparation errors remain visible and do not download incomplete files.

The PNG captures the current Results region from team cards through **Character Energy at End of Simulation**, inclusive, at the displayed responsive width and one raster pixel per CSS pixel. It retains controls and expansion states and includes off-screen height. Compare has its own tab. Run details stay outside the capture. Capture waits for fonts, artwork and stable layout; dimensions must be positive safe integers, each edge at most 32,767 pixels, and area at most 32,000,000 pixels. A changed run or an unsupported/failed canvas aborts capture. The final image plus attachment must satisfy the file limit. Share the original PNG as a file: image editors and sharing services may strip its report metadata.

### Portable report container v1

All multi-byte container integers are unsigned little-endian. The standalone `.nter` and PNG attachment contain identical container bytes:

| Offset | Bytes | Meaning |
|---|---:|---|
| 0 | 8 | ASCII `NTESIMRP` |
| 8 | 1 | Version `1` |
| 9 | 1 | Codec `1`: Zstandard, encoded at level 9 |
| 10 | 2 | Reserved flags, zero |
| 12 | 4 | Decoded UTF-8 JSON byte length, nonzero and at most 100,000,000 |
| 16 | 32 | SHA-256 of decoded JSON bytes (integrity, not authenticity) |
| 48 | Remaining | Exactly one ordinary Zstandard frame |

The complete frame is preflighted before initializing the codec: known content size must equal the container length; content size and advertised window must each be at most 100,000,000 bytes. Wide fields are checked as `BigInt`. Dictionary encodings, reserved encodings, unknown sizes, skippable/concatenated frames, malformed blocks/checksum framing and trailing bytes are rejected. The pinned decoder allocates the checked content size and passes that fixed destination capacity to decompression; false small declarations fail within it. There is no unknown-size fallback or growth/retry loop. Actual decoded length, SHA-256, strict UTF-8 and the current report structure must then pass. A dedicated module Worker serializes codec operations, transfers buffers and terminates after completion, error or cancellation; simulation Workers are separate. These byte limits are not a total tab-memory guarantee.

PNG uses exactly one private ancillary, safe-to-copy **`ntEr`** chunk immediately before `IEND`. Its payload is the complete container, without Base64 or another compression layer. Standard PNG big-endian chunk lengths and CRC-32 over chunk type plus payload apply. Import scans all bounded chunk views and validates signature, structure, CRCs, one attachment and final `IEND` without trailing bytes. It never decodes image pixels or unrelated compressed metadata. Absent attachment, duplicate/corrupt/truncated chunks, unsupported container versions/codecs/flags, damaged frames/hash/UTF-8/JSON, missing report data and file/decoded limits have distinct readable failures. Failures preserve the current draft/results and allow retrying the same file.

Team list replaces the editor's Load configuration selector and opens from the
center of the navigation without changing the underlying view. Simulator,
Results, Replay and Compare remain separate view tabs grouped at the left. Each row
shows the scenario label, four ordered compact slots (including empty slots for
short rosters), awakening, Arc/refinement and cartridge/count icons, and native
mean scenario DPS. Keyboard-focusable equipment inspection exposes names and
equipment levels. Rows have no Details expander or calculation report. The
selectable collection follows the [Studio preset manifest](../../../presets/studio/index.json),
with Nanally Blossom as the default. S5 and the partial research presets are
historical fixtures outside Team list. The [curation reference](../../../presets/studio/teams.md) owns dated
sources, the shared 1,000-iteration/120-second profile, exact fifteen-line console
allocations, investments, rotations and model limits. Required rosters include Nanally/Hotori/Zero/Jiuyuan,
Zankou/Iroi/Sakiri/Daffodill with Daffodill nodes `[3,4,5]`, and Shinku/Akane Rin/Elyms/Iroi.
Failed or incomplete calculations show unavailable DPS with a
reason after the ranked numeric entries; valid zero stays numeric zero.

The centered search requires every case-insensitive name term to match an actual
team member. Include requires every selected character; Exclude rejects any
selected character. Both portrait pickers have independent counters, selection
toggles and Clear All. Search and filters combine and preserve DPS order; a
character selected in both sets produces an explicit no-results state. Query and
selections survive dialog reopening during the current app session. Outside
click dismisses a picker; Escape closes a picker first and the dialog on a later
press. The dialog keeps its header visible while rows scroll, adapts to 390-pixel
screens and restores focus to its opener when dismissed.

Selecting a row loads its complete bundled script into Simulator without
auto-running or replacing existing executed results. While a simulation or sample
execution is active, rows remain inspectable and loading is disabled. Catalog
opening, filtering and loading do not execute simulations. DPS is precomputed
with the shared Rust engine using each unchanged script's authored conditions;
build checks reject stale source, engine or generator identity. The
[generation workflow](../../../docs/DEVELOPMENT.md#studio-team-list-generation)
owns regeneration and local cache details.

### Share links

Studio builds links from the current origin and page path and handles the
fragment locally. `#t/<id>` loads the current selectable catalog entry for
the stable ID in `presets/studio/index.json`. `#s/<payload>` carries a snapshot
of the exact editor source. The unpadded Base64URL payload contains a one-byte
format version (`1`), the 32-byte SHA-256 digest of the decoded source, and one
ordinary Zstandard frame with a known decoded size. The digest checks content
integrity. Source uses UTF-8 and retains whitespace, line endings and any
leading BOM.

The full script URL is limited to 8,192 characters. Decoded source and the
Zstandard window are each bounded at 262,144 bytes, including checks before
codec allocation. Script sharing uses the codec Worker that handles compressed
reports. Scripts above the sharing limits can use `Save script`.

Either link opens the source as a temporary editor draft. `Save as local draft`
adds a local copy and clears the share fragment. Opening the Studio entry without a
share fragment restores the local draft. Running the loaded source requires a
separate `Run` action.

Incomplete/hypothetical status survives every chart/view/export. Native errors cannot become successful trials. Failed source trials retain their actual requests, diagnostics, state and exact report exports even when no seed completes. The failure report downloads directly. Native export APIs and shared-seed comparisons use the native CLI owners; actor/source/target DPS statistics use each seed's actual relative elapsed time. See [browser calibration](../../../docs/BROWSER_CALIBRATION.md) and [distribution](../../../docs/BROWSER_DISTRIBUTION.md) for their respective checks.

Production offline inventory includes app, Worker, CSS, WASM, artwork and runtime licenses. Activation touches only ntesim caches; reload after a new build activates. Development does not register a Service Worker. Existing parity, trial, lifecycle/replay and offline tests establish model/UI compatibility, not strict game correctness.

The Sim Duration (Dur) card has an accessible Relative / Absolute selector. Each new run defaults to Relative; selection remains local to that run across view navigation and switches mean, min, max, standard deviation and all three quartiles together without another engine request. Other metrics retain their native denominators. A seed set containing an unavailable relative rate displays unavailable whole-run DPS and contribution rates rather than selecting only the defined seeds.

The rotation window initially follows up to 30 seconds. Zoom around the cursor, move by an interval, choose exact endpoints or show the full rotation. Action filters only affect the lanes. With Group dense actions enabled, each actor uses at most two rows. Numbered markers open a nonmodal popover beside the marker with symbols, absolute timestamps and event numbers. Disable grouping for individual markers on extra rows. Full shows the entire rotation regardless of grouping. Selecting an action restores the exact event prefix, including ties.

Activating a Damage Timeline point opens Replay in absolute time for the loaded seed. It selects the largest rounded hit in the bucket, preferring the first tied event. Buckets include the left edge and exclude the right edge except at the final endpoint. Empty intervals seek to their start or the trial endpoint and explain the absence of a hit. The aggregate and trial remain separate.

Replay retains absolute geometry, speed, seek and event stepping, including distinct events during a relative plateau. It displays labeled current/final absolute and relative times, shades native pause intervals and indexes their union for arbitrary seeks. Buff definitions declare their native clock basis; inspection subtracts the corresponding clock coordinate from their semantic expiry. Damage Timeline uses native aggregate absolute extent for both stop policies and labels bucket rates per absolute second separately from relative whole-run DPS. Embedded report data retains both duration distributions regardless of the selected card display.
