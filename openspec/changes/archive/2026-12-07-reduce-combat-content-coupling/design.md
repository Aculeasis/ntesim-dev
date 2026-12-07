# Design

## Context

The Cargo dependency direction already isolates the core. The boundaries under review are inside `ntesim-content`, where a kit can be reached through `CharacterKit`, a shared match on owner ID, a shared match on `RuntimeState`, or a call from another kit. The proposal describes the maintenance cost. Native direct requests, live source execution and source replay enter through different paths and must agree wherever they evaluate the same input.

## Goals / Non-Goals

The design keeps mechanics and their state transitions with the owner, while shared execution controls causal order, command shape, clocks, and receipts. Studio's Worker runners share the conversion from engine outputs to the existing trial result shape. Current timing, public formats, modeling assumptions and diagnostics for supported or unsupported inputs provide the behavioral baseline.

## Decisions

### Held-input ownership

Trace the input from `simulation/validation.rs` through `registry::validate_action_inputs` to the prepared command. The Baicang and Blackbird validators both walk every hold and exclude other characters. Both lists gained Exe after `ed79141`. Baicang's validator also checks Hotori's canonical held attack itself. Retaining those lists would require unrelated changes for every new hold owner.

Use one shared traversal to validate command references, locate the owner, and pass the already resolved packet metadata, timestamp and typed hold to that kit. For `InvokeAbility` the owner is the actor. For a `SwitchActor` carrying a hold the candidate owner is the incoming actor, and that kit decides whether the command qualifies. Hathor's entry requires the authored Branch declaration and assumptions, with its strict duration and landing checks. Preserve the stock-selection hook and its rejection of unsupported reservations.

Keep canonical ability/packet restrictions, thresholds, movement, assumptions and checked deadlines in owner code. Keep Blackbird's ban on direct authored branch packets in its packet validation so it also catches a forged request without a hold. Account for all owners currently exempted by the lists before removing the lists, including paths whose checks are presently in another owner module. Preserve live state checks at actual admission, and reuse the per-input static checks where the live source path creates commands incrementally.

### Field entry and exit

`registry::on_field_exit` currently calls `characters::on_field_exit` before the kit hook. Start with Mint and Elyms, which have behavior on both paths. Put their local exit operations in order behind the existing kit hook, and move additional local field transitions in the same pattern. Keep shared aiming and normal-chain resets at the common boundary. On entry, distinguish the incoming owner's transition from party-wide observers. Preserve Adler's shield transfer and existing ordering relative to party observers, equipment switch effects, earned entry actions and reaction-qualified Support. This uses the current registry lifecycle and leaves switch admission and ordered settlement in `simulation/runtime/execution.rs`.

### DoT counts and donors

`attached_dot_stacks` feeds hit calculation and has stack semantics. Sakiri needs a separate live effect count. Preserve the current count of one active Scorch carrier, one qualifying attached effect per current Adler or Lacrimosa owner, and one per separate live Zankou train. Each owner supplies its count and Sakiri retains the four-effect cap. The stack API retains its existing consumers and meaning.

For spread, expose only currently eligible donors through typed, narrowly scoped owner operations. Snapshot the donor data before applying the first copy. Zankou chooses the present category order (Vile Ash, Lacrimosa, Scorch, Adler), breaks ties in the existing order within categories, and applies the four-carrier budget. Each donor owner controls its native copy or refresh, including remaining tick phase, lifetime, recipients, provenance and recursion guards. Keep Scorch under reaction ownership. Broadening `attached_dot_stacks` into a generic copied-status model would conflate these rules and would lose the distinction between stacks, live effects and copy eligibility.

### Follow-up timing

Extract a read-only gate decision keyed by the outgoing action, resolved next input and current owner state. Use the same owner decision in the DSL's window preview and in admission, while leaving commits, resource checks and diagnostics at the existing admission point. Start with Daffodil's directional dash and Zankou's held Normal opener, which currently require special branches in `simulation/runtime/source/windows.rs`. Reuse the registry's source-command and recovery hooks. Where build projection supplies static command metadata, route any touched owner choice through the same owner boundary and keep the live gate dependent on live state.

The interpreter keeps ownership of control flow. The source executor re-evaluates guarded inputs with settled state at an event or gate, retains the selected input's gate and full-recovery fallback, and respects cinematic release, explicit windows and input delay. Previewing a possible path consumes zero RNG and produces zero commands or receipts. Replacing preview with speculative admission would run mutable logic at the wrong causal point.

### Player input support and committed transitions

`characters/player_inputs.rs` supplies availability to the build's public action projection and simulation admission. It also clears the riposte state of multiple kits, changes chain and aim state, and reads Lacrimosa's form to select a packet. Move static support and aim packet binding behind owner queries that work without live state. Have admission and `build/public_actions.rs` use the same answer so Studio's advertised actions agree with the engine. Supply the applicable mode or replacement packet through the owner when it depends on live state.

Move kit-specific committed transitions into the existing registry input hooks, preserving their order relative to shared aim updates and existing committed-input hooks. Use Lacrimosa's form-dependent special input and Baicang's dash transition as the first cases. Shared code retains input shape, common recovery and stamina checks, Arc dispatch through equipped weapons, and receipts. A rejected input preserves the preceding owner's mode and scheduled packets.

### Callback scheduling

Start with the Elyms Remora callback that directly increments the sequence and constructs a `ScheduledGameEvent`. Give the existing context a typed scheduling operation with an explicit deadline and causal priority. Migrate touched producers that perform the same operation. The context owns sequence allocation and hands the event to the existing queue insertion path, which already handles replay remapping and immediate callbacks. Existing packet scheduling and receipt helpers remain the entry points for their operations. Add narrower reads and mutations where these changes expose a concrete need.

### Owner timers and callback clocks

Move owner-specific deadline projection and action-pause handling out of the state matches in `simulation/timer_state.rs` and the owner-specific branches in `simulation/runtime/time.rs`. Migrate Akane's modes and Jiuyuan's pact phases first. Owners declare or project their own world, action and object times using the same checked offset operations. Retain the distinct cutoff rules for active deadlines and already-recorded anchors. Keep shared pause intervals, overlap accounting and the real combat-time axis in the executor.

For queued work, follow the existing Exe event-domain method and give typed owner events their clock policy near their definitions. Put Hotori's mode identity extraction behind the owning event and let the queue bind the typed owner and generation to the current mode context, including pending events that are rebound. Preserve immediate same-timestamp dispatch, detached domains, cinematic and replay action domains, ordinary-world pauses, and object-specific progression. The current queue owns their precedence and event ordering. A wholesale timer representation change would increase the behavioral surface of this move.

### Shield-break overflow effects

`simulation/incoming.rs` identifies broken Adler A4 shields, resolves each shield owner, records the model assumption and looks up Adler's live DEF cap. Keep detection and ordering of broken shields in shared settlement. Ask the owner boundary for the applicable overflow policy and let Adler own shield identification, its model, eligibility, and the cap. A narrow shield-break query is sufficient for the existing behavior. Keep the shared residual and receipts in settlement. Preserve one application per eligible owner in original break order, the current assumption-recording boundary, and overflow absorption after shields and before HP loss.

### Equipment effects after healing

Edgar, Fadia, and Iroi call `weapons::wrong_gate::on_healing` directly from four healing paths. Route those existing notifications through the gear callback boundary using source, recipient, and rounded gross heal before the HP cap. Invoke that boundary at each current settlement point so the healing receipt, proc, and later events keep their order. The Wrong Gate owns equipped-wearer eligibility, living recipients, zero-heal filtering, refresh and expiry. Gross healing can trigger the proc when applied healing is zero. The first cut covers current notification sites and their established reachability.

### Static HP contributions in build and Studio

Both build paths already use `weapon_projection::compile_static_hp_weapon` for some weapons, yet call Edgar's A5 projection directly and carry exceptions for Eternal Waltz. The full build compiler also computes Koinobori's team-dependent contribution. Extend the existing character and weapon projection boundaries to supply typed base-HP contributions plus evidence. Move Eternal Waltz and Edgar first because their contributions meet at the same rounding boundary. Route Koinobori through its existing adapter with the authored team qualification used by the full build path. Preserve the Studio request's current information and results for that team-dependent effect.

Let the build layer combine exact contributions in the base-HP percentage domain and settle once. Retain the current full-versus-explicit-damaged HP rule, assumption IDs, evidence, and exported field shapes in both entry points. Reuse the current stat projection and serialization paths so the owner code supplies the adjustment and its provenance without settling a second copy of the build.

### Trial-result assembly in Studio Workers

`web/src/infrastructure/worker/runner.ts` assembles a streaming `TrialResult`, while `parallel.ts` assembles both partial and final results independently. Share a small typed projection at this Worker boundary for the first execution, party and compiled source, supplied samples, requested trial count, and Rust-supplied aggregate. Use it at the three existing publication paths.

Each runner keeps its snapshot and sample ownership, partial and final publication decisions, cancellation, resume, and failure handling. Keep sequential delta handling and parallel prefix snapshots and ordering in their current paths. Studio receives the same result and the engine remains the source of aggregate values. Check full Worker streaming, replay and aggregation because this work changes the web integration path.

## Risks / Trade-offs

- Multiple invalid fields can compete for the first diagnostic. Keep command-shape and canonical-packet checks in their existing relative order where observable, and cover representative malformed requests at both direct and live entry points.
- Counting stacks as effects or applying copies before taking the donor snapshot changes damage and resource settlement. Compare the independent-carrier cap, exact Sakiri bonus, tick phase, original owner and recursion outcomes with the existing mechanics cases.
- A wrong clock domain or sequence changes same-timestamp order and later RNG or resource state. Compare full deterministic reports and replay with fixed inputs and seeds, and exercise an overlapping pause and a Hotori generation change.
- Shield and healing callbacks expose precise ordering boundaries. Compare the ordinary shield, overflow, and HP-loss receipts, and exercise gross healing at full HP and a rejected heal in the existing cases.
- Static HP contributions can round twice or apply a team condition without team data. Compare exact projection receipts and full-versus-damaged initial HP through Studio and native builds.
- Sharing `TrialResult` assembly can accidentally share mutable sample storage. Keep each runner's snapshot ownership and check published prefixes through cancellation, resume, and completion with different Worker counts.

## Migration Plan

Make the hold and lifecycle changes first, then the DoT and input changes. Migrate callback enqueueing before moving event clock policy. Take the shield and healing dispatches, static HP projection and Worker result assembly in separate steps with their focused checks. Update the architecture documentation and its boundary checks where ownership moves. Finish with the existing checkpoint, including the full Worker and native/WASM parity checks selected for web changes.
