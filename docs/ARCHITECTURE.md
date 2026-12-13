# Architecture

The [decision records](decisions/README.md) explain the trade-offs behind these boundaries. Follow the [DPS relevance policy](../openspec/specs/product-scope/reference.md#dps-relevance-and-modeling-boundary) when choosing what to model.

## One engine

| Rust entry point | Responsibility |
| --- | --- |
| [Contracts](../crates/contracts/src/lib.rs) | Shared types and wire identities |
| [Core](../crates/core/src/lib.rs) | Clock, event queue, actor, modifier, target and combat services independent of content |
| [Data](../crates/data/src/lib.rs) | Immutable typed tables, console legality and stat projection |
| [Content](../crates/content/src/lib.rs) | [Build compilation](../crates/content/src/build/compiler.rs), script execution and owner mechanics over core services |
| [Research](../crates/research/src/lib.rs) | Trials, comparisons, search, verification and profiling |
| [CLI](../crates/cli/src/main.rs) and [WASM](../crates/wasm/src/lib.rs) | Native and browser adapters over the same engine |

Python tools prepare inputs and supply independent audits. Keep source URLs in evidence and domain names in runtime interfaces. Character `preview.rs` files retain historical manual inputs. Use the executable roster to determine support.

## Content ownership

Implemented character transitions live under `content/src/characters/<character>/`; equipment transitions belong to their named modules under `content/src/weapons/` and `content/src/sets/`. A small equipment owner may be one `<owner>.rs` file. Promote it to `<owner>/mod.rs` with focused state, trigger, callback and projection modules when those responsibilities need independent changes; do not create empty folders or one-function files merely for symmetry. Native scalar tables and legality stay in data. Do not add empty executable adapters for catalog-only items: absence remains explicit.

The content registry dispatches by stable native IDs. Typed character and equipment state belongs to its adapter. Owners enqueue typed `ContentEvent` callbacks through the runtime context, which assigns the sequence and preserves queue insertion policy. Scenario execution owns admission and hit settlement separately and retains exact packet receipts and quality boundaries.

The [executable roster](../crates/content/src/characters/state.rs) binds a native ID, runtime variant, state storage and kit module in one entry. Lookup and state construction use the same entry. An unknown ID has no kit and starts in generic state. Historical descriptors have a different population.

For an ordinary kit, follow [Exe](../crates/content/src/characters/exe/kit.rs). Implement the [kit policies](../crates/content/src/registry/traits.rs) beside its mechanics. Bind shared inputs through `ActionPolicy::inputs`, select actions without mutating state and apply accepted changes in `committed_input`. Keep packet and public timing choices there. `EnergyPolicy` binds hit grants and recipient exceptions. `FieldPolicy` handles transitions. Implement `OwnerState` beside the state for chain resets, clocks and summaries that need no access to the party. Register the module and roster entry. Add explicit validation or event registration only for new ordered work. Exercise the ordinary path with `python tools/cargo.py test -p ntesim-content --locked --offline -- source_normal`.

Declare ordinary and critical dodge requirements in `InputBindings::stamina`. [Daffodil](../crates/content/src/characters/daffodil/kit.rs) requires the profile for Dash, while [Haniel](../crates/content/src/characters/haniel/kit.rs) also requires it for Jump. This checks profile presence. The runtime owns payment. Keep additional input restrictions with their owner and exercise them in [dash_direction](../crates/content/src/simulation/tests/dash_direction.rs).

For a follow-up gate, trace the outgoing action, next input and owner state through `ActionPolicy::recovery_lock_override`. [Exe's timing](../crates/content/src/characters/exe/timing.rs) supplies the ordinary opening. A dedicated `redirect_deadline` can bind a different opening or explicitly forbid one. [Switch recovery](../crates/content/src/characters/redirect_swap.rs) coordinates this with existing gates. Use the `redirect_swap_source` test filter for input admission. The separate `exe_redirect_cooldown` test checks the event that starts the ability cooldown.

For [interruption](mechanics/shared/action-timing.md#boundary-conditions-and-interruptions), register `FieldPolicy::interrupt_handler` once as in [Baicang](../crates/content/src/characters/baicang/kit.rs). [Validation and delivery](../crates/content/src/simulation/interrupt.rs) use the same registration to find the [owner handler](../crates/content/src/characters/baicang/interrupt.rs). An absent handler leaves interruption unsupported. Check cancellation before and after emission and rejected owners in [the interruption tests](../crates/content/src/simulation/tests/baicang_actions/phase2/interrupt.rs) with `python tools/cargo.py test -p ntesim-content --locked --offline -- phase2::interrupt`. [Chiz](../crates/content/src/characters/chiz/kit.rs) shows the separate combat transition and pre-hit registrations.

Field transitions reset shared input state once. Use `leave_actor` when only the exiting actor and scheduled events change. Party-wide shield transfers run before the incoming owner's entry hook. Party entry observers, equipment switch effects and automatic entry actions retain their causal order. [Iroi](../crates/content/src/characters/iroi/switch.rs) selects ordinary entry, restoration, substitution or rejection. The runtime keeps provisional entry state and queue changes private until admission succeeds. A substitute leaves field control in place.

Equipment owners keep runtime hooks, configuration/deadline validation and native projection together. [Gear validation](../crates/content/src/gear/validation.rs) routes typed proc variants and checks shared uniqueness. [Deadline validation](../crates/content/src/gear/validation/deadlines.rs) checks cast and delivery bounds. Owner-specific legality stays in the owner. [Build routing](../crates/content/src/build/gear.rs) registers native weapon projectors once for both build compilation and Studio catalog generation. Studio obtains character primary packets through the content registry. Keep the explicit causal order of equipment hooks.

Native and Studio build projection consume typed static HP contributions from the character and weapon adapters. The build layer combines exact contributions against native base HP and rounds the completed value once. A team-dependent projection uses the authored party when the build request supplies it.

`simulation/hit/` separates delivery eligibility, speculative statuses, exact calculation, RNG and committed effects. Character-specific target restrictions dispatch through registry hooks. Metadata separates public types, native resolution, owner binding and research declarations; request, energy and report models have separate modules. A pre-hit status contributes speculatively and commits only when damage connects; target defeat and resource callbacks retain their delivery order.

Split shared services by responsibility, with adjacent tests and narrow facade exports. File size alone is not a reason to invent a new abstraction. New content must have an obvious owner without adding character-specific branches to core. `tests/test_architecture.py` protects Cargo dependency direction, portable core capabilities and source-neutral identifiers. Behavior-preserving migrations must verify full deterministic reports, event order, resource conservation and RNG, plus native/WASM parity when the browser artifact is rebuilt.

Keep ability provenance, packet legality and gear effects in their content owners. Shared hit settlement calls the gear interface even when a single item currently handles an event.

## Determinism and time

Integer simulation time, stable event ordering and explicit clock domains. Asset coordinates are a distinct unit and cannot enter runtime schedules without a binding. Event priorities express tested settlement policies, not guessed game defaults. Use a pinned portable seeded RNG; each iteration has its own seed/state, and aggregation is ordered by iteration. Native and WASM must share gameplay code.

Execution is event-driven: advance directly to the next queued event, readiness/transition deadline, wait endpoint or horizon. Timestamp precision does not imply per-frame/per-microsecond iteration, and authored resource/state waits must not introduce fixed-rate polling. Preserve real periodic mechanics as events; [the execution contract](../openspec/specs/script-execution/reference.md#event-driven-time-advancement) owns the detailed wake-up and sparse-gap checks.

The live source integration exposes one real elapsed combat-time axis for DSL waits/horizons, scenario timestamps, reports and DPS, distinct from host execution time. Content owns Hotori Time Stop and other mode-specific process progress/pause policies, remaining lifetimes and resource/combo transitions. Core's independently tested local-clock services remain internal tools, not additional public clocks.

The executor determines which clocks paused. Each kit projects its cached timer deadlines and phase anchors, and typed callbacks supply their own domain and mode-generation identity. The queue retains causal priority, pause overlap, replay remapping and generation binding.

### Changing a scheduled action

Start in [PreparedExecution](../crates/content/src/simulation/runtime/execution.rs) for clock advancement and causal order. Follow [admission](../crates/content/src/simulation/runtime/execution/admission.rs) for rejected input and provisional switches, [delivery](../crates/content/src/simulation/runtime/execution/delivery.rs) for queued effects and [observation](../crates/content/src/simulation/runtime/execution/observation.rs) for the corresponding detailed and batch receipts.

For example, to change when a queued energy wait wakes, follow `queue_energy_resume` in [gates.rs](../crates/content/src/simulation/runtime/execution/gates.rs). [Initial queue construction](../crates/content/src/simulation/queue.rs) parks later actions. [Program validation and branch shifting](../crates/content/src/simulation/runtime/program.rs) establish their order. In `gates.rs`, `begin_live_energy_wait` appends the wait receipt and `complete_live_energy_wait` records the resume time and energy. The next instruction can be in the queue or active. Later gates and parked events contribute to deferred work in both cases. Count the active wait itself at finalization. A branch shifts the parked suffix once. Check equal-time grants, sparse gaps and a second blocked gate with `python tools/cargo.py test -p ntesim-content --locked --offline -- live_program`.

For live source input, start in [actions.rs](../crates/content/src/simulation/runtime/source/actions.rs). The interpreter tracks the continuation. [Action resolution](../crates/content/src/simulation/runtime/source/resolution.rs) normalizes commands and constructs one key for both eager preparation and live lookup. When adding a parameter that changes a prepared action, include it in that key and exercise a non-default invocation after a default one.

## Interfaces

Versioned JSON requests/configuration/results. Stable native IDs plus display aliases; never use localized names as primary keys. Runtime loading receives bytes in memory. The filesystem and network belong to tools/adapters. Dependency diagnostics identify the mechanic and evidence gap, including non-numeric policies.

[Script inspection](../openspec/specs/script-inspection/reference.md) returns canonical IDs, exact static party stats and initial resources from configuration compilation without executing the rotation. Rust source diagnostics retain typed codes and editor-compatible ranges. CLI and the thin WASM adapter serialize the same typed results; presentation must not rebuild stats or validate combat rules.

Rust content owns cast continuation, cancellation, refunds and automatic Support Skills. The live interpreter submits authored inputs through shared admission. Each character supplies its switch, resource and timing gates. See the [combat lifecycle contract](mechanics/shared/actor-lifecycle.md#combat-switching-mechanics).

The [language reference](NTE_DSL.md) describes authored inputs. The [execution contract](../openspec/specs/script-execution/reference.md) defines live queries, waits, budgets and admission failures. To investigate a stall, compare [idle and block receipts](../openspec/specs/combat-execution/reference.md#waiting-and-idle-diagnostics) with the actual input sequence.

## Research and migration

Research binds a compiled build and its original inputs in `trials::game_batch::run_built`. The CLI reads and writes the artifacts. For prepared Studio runs, [execute_trials](../crates/research/src/trials/studio/observe.rs) selects the detailed sample at offset zero, compact observations at later offsets and detailed reports on failure. WASM manages prepared sessions and chunk transport. A Worker can start at a nonzero offset, so its first local trial need not be the sample.

[Compact groups](../crates/content/src/simulation/runtime/batch/group.rs) evaluate adjacent trials together while the live interpreter, event order and non-damage state agree. Each seed has fresh RNG streams and its own checked damage ledger. Hits draw in causal order, including Scorch, Hexed from the rounded parent, and Blackbird's pending Nova value. No timeline or prior seed result is replayed. A group never outlives its chunk.

When adding an owner, gear proc, hit type or damage consumer, audit its random inputs and reads of crit, applied loss and target HP. The [actor](../crates/content/src/characters/state.rs) and [gear](../crates/content/src/gear/config.rs) checks are exhaustive. Keep independent execution for unproven cases. A shared event must preserve exact contact and positive HP loss. Every target must stay above half HP for every seed, which excludes defeat, clipping and all admitted low-HP conditions. A live read of target HP, an incompatible roll or a failed check discards speculative rows. The caller continues in seed order with ordinary trials.

Keep source bytes immutable. Bundle the required evidence for portable audits; do not ship client binaries, whole archives, recordings or arbitrary external scripts in the runtime package. Preserve source attribution and upstream license metadata separately from original product code.

Research follows the [rolling data policy](../openspec/specs/product-scope/reference.md#rolling-data-policy); source hashes, frozen packages and exact patch certification are not research gates. Current native/WASM adapters consume typed content and maintained CSV presets directly; historical raw-package inspection/import commands are retired. Actual release availability is separate from datamined presence. Catalog presence never authorizes execution.

For a new Studio statistic, follow the observation into [Collector](../crates/research/src/trials/studio/mod.rs). Validate the whole seed sequence and its rows before `commit_chunk` changes the time bins or accumulated totals. [Snapshot projections](../crates/research/src/trials/studio/snapshot.rs) read those totals. Exercise invalid rows after a valid prefix and reconcile both time bases with `python tools/cargo.py test -p ntesim-research --locked --offline -- trials::studio`. For ranked experiments, the [acceptance pipeline](../crates/research/src/acceptance/runner/pipeline.rs) restores a verified prefix, screens pending candidates and then evaluates finalists.

## Browser boundary

[Studio](WEB_ARCHITECTURE.md) invokes the Rust source frontend for compilation, diagnostics and source-preserving option edits. Follow a returned report through [Worker transport and replay](WEB_ARCHITECTURE.md#trace-a-report).

When adding a grant source to `GameEnergySource`, update the binary tags in [obs_bin.rs](../crates/wasm/src/obs_bin.rs) as well as the Studio labels. For the compact collector, Worker transfer and focused tests, see [extending energy attribution](../openspec/specs/wasm-transport/reference.md#extending-energy-attribution).
