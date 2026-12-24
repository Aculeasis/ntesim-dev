# WebAssembly parity and client contract

[Requirements](spec.md) · [Build and parity checks](../../../docs/RUNBOOK.md#browser-and-wasm) · [Inspection and compilation](../script-inspection/reference.md)

## 1. Engine and client

[ntesim-wasm](../../../crates/wasm/Cargo.toml) builds as `cdylib` and `rlib` over the same Rust engine as the CLI. Typed content is embedded at compile time. Use the processed WASM and version-matched glue in `target/wasm-bindgen/`. Studio calls `compile_source` for live programs. `inspect_script` returns a party and diagnostics without execution.

## 2. Typed bindings and binary transport

The [wasm-bindgen entry points](../../../crates/wasm/src/transport.rs) return JavaScript-owned `Uint8Array` buffers. `transport(action, input, json)` accepts text from `stringifyWasmInput`. `transport_bytes` accepts bytes, including parallel chunk frames. The generated glue copies the result once and frees Rust storage. Each engine instance owns its imports, memory and prepared cache.

Production uses `json=false` for binary transport. `json=true` selects lossless JSON for diagnostic comparisons and exports. Both preserve native fields, partial failures and provenance. Workers use structured clone and transfer observation buffers.

### 2.1 NTE wire v1

Every frame starts with bytes `4e 54 45 01` (`NTE`, version 1). Multi-byte words are little-endian. Containers terminate with tag 8. The string dictionary is scoped to one frame and assigns indices in definition order.

| Tag | Payload | Decoded representation |
| --- | --- | --- |
| 0 / 1 / 2 | none | null / false / true |
| 3 | IEEE f64, 8 bytes | number; safe integers are exact |
| 4 | u32 byte length, UTF-8 | string, appended to dictionary |
| 5 | u32 dictionary index | previously defined string |
| 6 / 7 | array items / alternating string keys and values, then tag 8 | array / object |
| 9 | a tag 4 or 5 numeric string | exact integer decimal string above JS safe range; otherwise number |
| 10 | a tag 4 or 5 JSON string | existing borrowed raw provenance decoded with the lossless JSON parser |

Serde serializers see the same human-readable representation as JSON. Typed i128/u128 and `serde_json` arbitrary-precision numbers retain exact spelling. Nonfinite floats follow JSON's null policy. String pooling compresses repeated field names, identifiers and raw static provenance across a batch without deduplicating mutable decoded report objects. Timeline events and trial observations are binary records; pre-existing `RawValue` metadata remains JSON inside the pooled frame. Decoders reject truncated frames, unknown versions/tags, invalid references/UTF-8/numbers, trailing bytes and excessive nesting. `__proto__` is an ordinary own property, as in JSON.parse.

### 2.2 Actions and clients

Hits retain their original command for source navigation. Replay compares the
optional `cast_instance` within a command, actor and ability to distinguish
Hotori's playback and separate Nova generations. This number is opaque.
Delayed hits keep the instance of the cast that created their effect.

Standalone player input admissions carry `data.command_index` in the trace.
Replay uses the matching player input receipt for action markers and source
navigation. An input that invokes an ability uses the cast admission once.

Admitted Arc player-input receipts include an optional resolved `ability_id`.
Delayed weapon hits can use this actual input parent alongside the ordinary
ability ledger. Clients check command, owner, ability and nonfuture admission
before aggregation/replay; they do not reconstruct Arc eligibility or damage.
Non-Arc receipts omit this field. See
[ADR-0012](../../../docs/decisions/0012-admitted-arc-input-identity.md).

Reaction ownership replacement preserves the originating switch separately from its new damage owner. The `esper_cycle_replacement` report origin also references the exact earlier hit in the same receipt vector; clients validate the earlier hit index and time before constructing replay events. A spread hit can have a different recipient from the trigger. See [ADR 0016](../../../docs/decisions/0016-spread-replacement-causality.md).

An implicit owner change emits a separate switch command before the requested action. Support belongs to the switch. Recovery can reject the next command while preserving the admitted Support and settled hits. The rejected command has no admission receipt and the partial run cannot enter successful statistics.

The [router](../../../crates/wasm/src/transport.rs) handles version/build metadata, structured game/program execution, prepared seed chunks and `invoke` for authored-source operations. Seed chunks reject ranges that overflow u64. Preparation can reuse immutable metadata. Each execution starts with fresh state, queue and RNG. Retired `simulate_rotation`, `run_batch`, `verify_tabular` and `enumerate_compositions` actions reject at both direct and invoke boundaries; their JavaScript convenience methods and Worker commands are unavailable.

## 3. Live source trial sessions

`invoke("start_source_trials", compiledSourceProgram)` validates the current
`compile_source` artifact and replaces the instance's prepared trial session.
Failed initialization clears the previous session. Trial counts and the complete
seed interval must be JavaScript safe integers; there is no application trial
cap. `step_source_trials` accepts `{offset,count}` with a contiguous
completed offset and a transport chunk of 1..25 trials. Each seed executes the
authored live program in fresh combat state; chunking never precompiles branches.

The response contains the first complete source execution when first delivered,
the new sample delta and an optional failed source execution.
Failure seals the session and never enters statistics. The completed prefix
remains observable. Worker cancellation destroys the instance; the session is
not a serialized combat checkpoint. `aggregate_trials` exposes the same Rust
collector for structured reports with a declared request/count and elapsed time.
The collector checks each detailed report's `combat_setup_sha256` against the
declared initial party, targets, active slot, stamina profile, critical-roll
policy and incoming damage. Structured replays with stochastic source damage
carry the authored policy digest bound to the seed and sampled events. The
collector accepts different samples of the same policy. Editing the sampled
incoming events or replaying them under a different seed uses the explicit
schedule for identity.
`run_source_sample` accepts `{compiled,seed}` and returns the complete live source
execution with its own actual request/occurrences. It does not modify the active
trial session or reuse the first seed's generated commands.

`inspect_source_damage` accepts the same input and reruns the requested seed
without changing the trial session. Its separate response identifies the seed,
engine and combat setup, both elapsed times and exact damage total. Each entry
in `hits` matches a settled receipt by position and carries its identity and
result. A null `calculation` means the hit bypassed the direct evaluator.
Direct factors use exact fractions. A null bonus, defense or resistance factor
marks a bypassed zone. Bonus contributions supplement the receipt's static
general, elemental and mental components. A replacement base uses ratio one.

`snapshot_source_trials(elapsed_ms)` reads the admitted prefix without running
another seed. The Worker requests a snapshot when publishing results and supplies
the measured wall time after the last included chunk. Rust computes the summary.

`resume_source_trials` accepts `{compiled,samples}` for a nonempty,
incomplete delivered prefix. It clears any previous session, validates the
compiled identity, reruns the retained seeds, compares every sample field—including
paired relative and absolute rates and shield capacity—and rebuilds the collector
from native reports. The update returns the first execution with an empty sample
delta because the caller already has the verified samples. Invalid samples leave no active session. Resume reconstructs statistics from executed inputs and accepts no caller-authored aggregate. See the [Worker lifecycle](../../../docs/WEB_ARCHITECTURE.md#run-and-resume).

### Parallel chunk frames

[Parallel trials](../../../crates/wasm/src/source_trials.rs) return one sample per completed seed. `run_source_chunk_bin` prefixes the metadata envelope with byte 1 and its little-endian u32 byte length. The envelope contains the optional first execution and failure. The following [observation buffer](../../../crates/wasm/src/obs_bin.rs) contains the eight-byte `NTEOBS7\0` signature, little-endian u32 completed count, ordered samples, interned strings and aggregate inputs. Before rotation warnings, each observation carries a u32 slot count (zero outside relaxed random mode). Each slot carries the actor’s u128 total rounded damage followed by u64 eligible and over-cap hit counts. A positive over-cap count adds u128 rounded over-cap damage and three u128 numerator/denominator pairs for minimum, maximum and total excess as ratios.

The coordinator reads samples from the same buffer it forwards to `add_source_observations_bin`, prefixed by little-endian f64 elapsed milliseconds and one snapshot flag byte. The JSON chunk response carries samples in its observation rows. Each compact `crit_overcap` entry includes `actor_damage` for all hits by that actor, even when `over_hits` is zero. Both transports preserve this integer and `over_damage` exactly. Collection checks actor totals against the damage bins and requires equal totals for an actor whose every hit was over cap.

Each binary time-basis pair uses bit 0 for the relative value and bit 1 for
the absolute value. Both readers reject any set reserved bit in the sample
table. Rust applies the same check to field times before committing the chunk.
A parallel request admits 1..50 trials. The raw client returns
`{first_execution, failure, observations_bin}` with nullable executions.
`addSourceObservationsBin` returns the aggregate when a snapshot is requested
and `null` otherwise. Only the generic `invoke` client method keeps the action
envelope. Studio exposes ordered sample prefixes to the UI while Workers send
deltas. The collector keeps absolute bucket widths in integer microseconds
until snapshotting `bucket_seconds` and timeline seconds. A trial supplies
`floor(absolute_elapsed_us / bucket_us) + 1` damage slots. A hit on a boundary
starts a new slot even if the trial ends there. Only the final interval of
the [shared timeline](../studio-application/spec.md#requirement-absolute-damage-timeline)
includes its right endpoint.

### Source search, export and comparison

`search_source_reports` accepts `{request,checkpoint_json?,max_new_trials}` and
uses the same bounded authored source search as the CLI. It returns `search`,
exact `report_json` and exact `checkpoint_json`. Pass checkpoint text unchanged
to a new Worker; decoded wide integer observations must not be reserialized as
checkpoint inputs. Rust retains source/engine identity, receipt verification,
event/byte budgets and complete eligible candidate rankings. Seeds must be safe
JavaScript integers; native search retains its 1..64000 new-trial boundary, and
report/checkpoint text has a 64 MiB browser transport limit. The existing `INVOKE`
Worker command transports this action without a second search implementation.

`export_source_report` accepts `{compiled,seed}`, checks the current source
artifact and reruns the selected seed through source and native replay. It
returns the native `SourceReportExport` as `report`, exact Rust-authored JSON as
`report_json`, and the CLI's named `csv_tables`. JSON text preserves integer
tokens beyond JavaScript's safe range. Decoded presentation receipts are never
re-serialized as native inputs: dynamic JSON observations can contain unsafe
integers represented as strings. The UI verifies the returned execution against
the selected sample. `replay_source_report({report_json})`
verifies a portable export (up to 64 MiB), retaining failed/incomplete status.
Its shared Rust verification response is identical to native `replay-script`,
including source/input/request identities, success/completion, quality and
exact damage analysis.

Detailed hit receipts refer to their canonical ability and effect identifiers by
`metadata_id`. The final timeline boundary references the report's final actor,
target and buff summaries and retains its own timer, stamina and receipt-prefix
observations. CSV exports resolve human-readable packet identifiers from the
catalog.

`studio_comparison_context(compiled)` verifies the compiled program and returns a SHA-256 identity over the native comparison conditions and engine. Studio matches the complete seed range separately. This operation does not execute trials.

`compare_source_reports({baseline,candidate,request})` uses the native bounded
source comparison and returns `comparison` plus exact `report_json`. Shared
seeds, matching context and combined budgets are required. Failed runs cannot yield a successful comparison. These operations leave the active trial session intact.

### Native summaries

`research::trials::studio` validates native state/damage/energy receipts before
committing an observation. It owns actor/source/target/action/field-time and
timeline aggregation, population deviation and interpolated empirical quantiles.
Compact trial observations carry rounded damage totals by actor and action category.
Actor fields `mental_damage` and `mental_dps` measure the Mental share of `damage` and `dps`, including Nova.
The actor aggregate exposes `action_damage` as a category-to-mean-damage map across
completed seeds. Categories use the delivered hit metadata before public source merging.
[Native summaries](../combat-execution/reference.md#reports-failures-and-horizon) use `TimeBasisPair<T>` fields `{ relative, absolute }` for DPS, retained and granted EPS, HPS, SHP, field time and contribution rates. Zero relative duration makes relative rates and SHP null. Canonical comparisons and Team list rankings use relative DPS.

The absolute timeline covers the longest completed trial in at most 240 positive-width bins. Charts use floating-point summaries. Detailed reports retain exact fractions. Seed variation describes the declared model only.

### Environment metadata

Direct calls return the decoded report. [Successful invocations](../../../crates/wasm/src/model.rs) return `{status, action, environment, data}` with adapter, target architecture, runtime model and `content_cutoff`. The latter is a fixed adapter metadata field, independent of the [rolling roster](../product-scope/reference.md#rolling-data-policy). `parity_verified` stays false because external checks compare the built artifacts.

### Energy attribution

Detailed and compact grants must agree by recipient, source and event kind for gross, retained and overflow amounts. Preserve assigned [source tags](../../../crates/wasm/src/obs_bin.rs) and leave byte 1 unused.

## 4. Zero-epsilon parity verification

Detailed reports encode the checked sum of rounded damage as `N/1`. Compact binary bins carry u128 integers. Convert totals once for statistics and keep DPS fractional. Reject quality disagreement with the first trial and exclude failed or incomplete observations.

[Trial selection](../../../crates/research/src/trials/studio/observe.rs) produces a detailed first sample at global offset zero, compact observations at later offsets and detailed failures. Commit in seed order through the first failing seed, with at most twice the Worker count in outstanding chunks. Stop releases pending requests. See [parity checks](../../../docs/RUNBOOK.md#browser-and-wasm).

## 5. Universal TypeScript/JavaScript client

The public `crates/wasm/js/ntesim.d.ts` describes the shared runtime used by
`ntesim.js` and Studio. `NtesimVersionInfo` includes the source digest and
build start time. Generic calls accept `bigint` seeds and return
`WireInteger` seed values. Studio specializes the payloads in
`web/src/infrastructure/wasm/client.ts` and keeps numeric seeds for validated
source trial intervals.

[runtime.js](../../../crates/wasm/js/runtime.js) serves browser, Worker and Node callers. `ntesim.js` is the CommonJS entry. Generated glue owns memory.

## 6. Preserved quality boundaries

The shared `actor_projection` service returns action descriptors, equipment handlers or an unsupported diagnostic, and per-slot critical-roll configuration. Standalone queries default to slot zero and retain available static stats. [Script compilation](../../../crates/content/src/dsl/actor.rs) projects each actual slot and rejects unsupported equipment. Rust owns packet selection, costs, timing, eligibility and energy capacity checks.

The `version` response identifies `ntesim-current` and reports `status=INCOMPLETE` and `game_dps_computed=false`. Each execution retains its own Rust quality and DPS assessment. Transport parity cannot upgrade that assessment.

### JSON integer preservation

The [lossless parser](../../../crates/wasm/js/lossless-json.js) preserves unsafe integer tokens as decimal strings and safe integers as numbers. Classic scripts load generated `bindings.js`, the parser and `wire.js` before `runtime.js`. Studio bundles the parser. Reject unsupported input quantities before rounding.

Rust uses arbitrary-precision serde JSON. `Ratio` (u64), `ExactFraction` (u128) and `WideFraction` (big integers) use unsigned decimal `numerator/denominator` strings with positive denominators and no leading zeros. [Ratio](../../../crates/core/src/kernel/formula/mod.rs) preserves the supplied pair, including unreduced values. NTE wire v1 interns them via tags 4 and 5. Raw `Scalar` and comparison `SignedFraction` retain objects with decimal-string numerator and denominator fields. Reconcile exact fractions with `BigInt` before chart conversion.
### Relative combat clock observations

Current requests and source artifacts require `clock_contract=relative-combat-v1`, `timer_policy=paused-world-v1`, `relative_duration_us` and independent `absolute_limit_us`. Reports carry actual `relative_elapsed_us` and `absolute_elapsed_us`; compact trial rows retain those scalars and nullable relative DPS. Both duration distributions come from native aggregation. A missing or obsolete clock identity requires regeneration and cannot be repaired by importing old elapsed fields.

Detailed samples retain clipped, generation-owned `timer_pauses` and interned `timer_catalog` definitions. Existing state frames carry changed timer-reference snapshots, whose deadlines use the cataloged world/object coordinate. Compact execution omits interval/catalog detail. Report import validates interval ownership/union, elapsed bounds, timer references and the first sample against the native report before replacing UI state. Selected-seed regeneration and resume bind both clocks and the policy pair to the executed source/artifact; they cannot silently mix a current sample with stale scalar observations.
