# Design

## Context

The live source runner asks for the next input's recovery deadline in `simulation/runtime/source/windows.rs`. Native switch admission asks the same registry in `simulation/runtime/execution.rs`, checks independent switch locks, and then runs owner field-exit and incoming entry hooks. The owner hooks can retire the active action and remove future events. For example, Mint's `clock::stop` removes action-owned events and can apply a short cancel cooldown. Shortening a deadline alone would leave that cleanup in place. Lacrimosa's Devilish Gift already has distinct switch and completion deadlines and keeps its delayed effects after the switch.

## Goals / Non-Goals

### Goals

- Share a single Rust decision for source lookahead, actual switch admission and replay. Keep release of field control distinct from completion of the outgoing cast.
- Tie each provisional deadline to the reached owner variant and allow its timing source to be replaced independently. Retain the engine's exact clock and event-order rules.

### Non-Goals

- Measuring new native frames, adding native input routes, or visualizing two character animations in Studio.
- Expanding the change to Normal attacks, Bursts, QTEs, generic jump and dodge behavior, or explicitly timestamped research schedules outside the owner source-timing model.

## Decisions

1. **Resolve the outgoing Redirect variant at cast admission.** Content declares the exact eligible variant and its switch policy. Normal and held Redirect sections, forms, and recasts can have different policies on the same public button or native ability ID. Reuse an existing resolved direct switch window where it applies. For other eligible casts, store an independent provisional swap coordinate in the reached owner profile, initialized to the exact Jump opening. Project that coordinate on the existing action clock. Future evidence can change a swap coordinate without changing the Jump input gate. Use the existing switch policy if the Jump source is absent or its projected opening does not improve the otherwise legal recovery boundary. Zero's armed variant uses 500,000 µs after commitment. Keep owner switch locks, finite cinematic release, and ordinary switch admission independent of this decision. The earlier guard is never a successful substitute for a later lock. Retain exact microseconds internally.

2. **Use the identified E section and its marker.** Reuse each owner's clock projection and the reached variant selector where a dedicated Jump gate already exists. The swap query selects its own profile coordinate. The following raw `BreakSkill_Jump` coordinates from the saved PC_140 bundle are starting inputs for otherwise unbound swap-only projections. These values describe montage progress before hitstop. Document the clock, conditions and effective deadline in the owning mechanics card. A proven asset-to-variant binding is required even if that character has no public Jump input.

   | Owner or variant | Montage | Jump marker, µs | Application |
   | --- | --- | ---: | --- |
   | Adler | `Adler_Skill` | 108,602 | Use the identified Skill section. |
   | Aurelia | `Mitsuki_Skill_001` | 1,108,281 | Project with the existing Cadenza hitstop estimate. It is effectively the current completion boundary. |
   | Jiuyuan | `Kuhara_Skill` | 1,466,143 | The marker is after the ordinary 1,449,923 µs gate on the same montage clock. Preserve the completion fallback. |
   | Lacrimosa, Morning Tomato | `Lacrimosa_Skill_001` | 548,533 | Use for both stances and earned Morning Tomato with the same bound section. |
   | Sakiri, grounded | `Sagiri_Skill_001` | 1,320,486 | Use the identified grounded section. |
   | Sakiri, Hold / Air | `Sagiri_Skill_002` | 2,082,660 | Apply to a reached, already supported owner variant. The marker alone adds no authored hold admission. |
   | Shinku | `Shinku_Skill` / `Shinku_Skill_Rage` | 849,972 / 816,811 | Bind the two matched sections and record their Jump-derived provenance. |
   | Skia, standing | `Skia_Skill_001` | 938,082 | Apply only to the standing variant. |

   A Jump rejection at completion or a broad recovery marker is insufficient to identify an E Jump opening. Keep Chaos's existing fallback wherever the reached Doubtmark asset supplies no earlier eligible Jump opening. Keep Chiz's held and held-to-buffered-Full variants, Iroi's held Transform, Linko's variants, and Skia's under-roof E on their current paths. Devilish Gift retains `gift.rs`'s 250,000 µs extracted transformation coordinate and current continuation. The existing choice to use that client coordinate for switch admission remains documented alongside the absence of a playback measurement.

3. **Carry the cast and its pending producers through field exit.** Reuse the selected switch decision at commitment to preserve the admitted Skill by original owner, command and generation. Release the outgoing field control for the switch and continue the cast on its existing clock. Keep owner field-exit transitions for Normal state, Aim, gear, and other unrelated field-only effects. Distinguish montage work still waiting to issue from already spawned projectiles, fields and autonomous follow-ups. Preserve both at their existing deadlines with their original targeting and attribution. An owner action context that is replaced on re-entry needs its remaining work tracked independently of the new input. Keep the existing pause, interruption, defeat and teardown rules and let owner predicates evaluate at their original causal boundaries. Retaining the cast itself preserves the separate pause and cleanup policies for its requests and the deliveries they produce.

4. **Use existing receipts and provenance.** Normal source timing uses the shared admission decision for explicit and implicit switches, with `rotation_timing=full_recovery`, `delay()`, ordinary stop policies and rejections retaining their semantics. Explicitly timestamped research schedules retain their caller-defined timing. Record a reached provisional switch through the existing canonical recovery hypothesis path where `switch_actor` records the selected timing model. Document each owner's measured or inferred coordinate separately from its projected deadline. Replay reconstructs the same decision from admitted inputs and owner state. Existing Worker transport and Studio reports carry the resulting hit attribution, field time and rates without a separate UI rule.

## Risks / Trade-offs

- **An early switch appears correct while it drops later events.** Verify the first and fourth Zero hits, then Daffodil's unissued Skill contacts after the Jump-derived opening. Check deadlines, exact packet counts, ownership and the ordinary cooldown once.
- **A continuing generation interferes with a later owner input.** Exercise a re-entry while work remains and an actual interruption or defeat. Assert that an obsolete cleanup leaves later generations and unrelated independent actors alone.
- **Earlier rotations interact with cooldowns, reaction qualification and runtime horizons.** Keep diagnostics at the attempted input and use an authored tail in continuation checks. A stop at an earlier endpoint leaves later effects pending on the ordinary clock. Keep comparison and report math on actual elapsed combat time.
- **A raw Jump marker can precede a later switch lock or follow ordinary recovery.** Compare against the current clocks using exact time and keep the existing lock checks. Use Akane's enhanced sections and Elyms's cinematic follow-ups as boundary cases.

## Migration Plan

Implement the shared admission and continuation first with Zero and a clock-driven owner. Extend the owner bindings, apply the stated exceptions, and reconcile the mechanics cards, DSL reference and existing assertions. Run maintained source rotations and the prescribed native and WASM smoke scope before checkpoint. The documents identify each provisional binding so a later measured window can replace it locally.
