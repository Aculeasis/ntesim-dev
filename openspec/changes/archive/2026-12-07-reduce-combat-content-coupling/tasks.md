# Tasks

## 1. Held-input validation

- [x] 1.1 Route hold validation through one shared command-owner pass and per-kit checks. Migrate the current Baicang and Blackbird rules, Hotori's canonical held attack, stock selection, and the remaining hold owners before deleting the foreign-owner exclusion lists. Verify Baicang and Blackbird's existing valid and invalid hold cases and Exe's grounded hold and native replay.
- [x] 1.2 Dispatch switch-bound holds to the incoming owner. Preserve Hathor's authored entry conditions, malformed-hold diagnostics, live admission checks, and Blackbird's direct branch-packet rejection. Verify `hathor_branch`, `source_branch`, `blackbird_controls`, and `exe` in `ntesim-content`. Extend the existing checks if a mixed party or a live/direct mismatch is uncovered.

## 2. Field lifecycle

- [x] 2.1 Move Mint and Elyms's field-exit transitions to their existing kit hooks in execution order. Move the remaining specific field entry and exit operations to the owning kit or party observer, and keep common resets in the shared lifecycle. Verify Mint's field DEF lifecycle, Elyms's QTE switch timing, and initial field entry.
- [x] 2.2 Verify ordering through a qualified Support, an earned entry action, an equipment switch effect, and a same-actor switch using the existing lifecycle and replay cases. Update the lifecycle ownership description in `docs/ARCHITECTURE.md` and use the existing architecture checks to protect the resulting boundary.

## 3. DoT counts and spread

- [x] 3.1 Route the live effect count through the owner boundary, keep the stack query for its existing consumers, and remove Sakiri's direct Zankou dependency. Verify `sakiri_passive1_scorch_dot_bonus_requires_bt2_and_counts_dot_handles`, including the existing distinction between independent trains and stacks and the exact bonus cap.
- [x] 3.2 Route donor snapshots and copy/refresh through their owners. Remove the direct Lacrimosa and Adler calls from Zankou's spread and preserve its category order and four-carrier budget. Verify the existing `zankou_skill` and `zankou_actions` spread cases for ownership, multi-target caps, unchanged native phase, and non-recursion. Extend the existing coverage if mixed donor ordering at the cap is missing.

## 4. Follow-up timing and player inputs

- [x] 4.1 Route Daffodil's direction-sensitive gate and Zankou's held opener through a read-only owner decision shared by source preview and admission. Verify `source_daffodil_controls`, `source_windows`, and the existing direct owner admission cases at the exact gate and the adjacent instant.
- [x] 4.2 Reuse that decision for the affected ordinary, switch, and held preview paths. Verify automatic and full-recovery timing, live guarded inputs, explicit windows, cinematic release, and authored input delay with the existing source-window and scheduler checks. Confirm replay preserves command times and packet histories.
- [x] 4.3 Route static player input support and aim packets through the same owner query for public action projection and simulation. Migrate kit-specific committed state updates to the existing input hooks. Start with Lacrimosa's Special and Baicang's Dash, then remove the shared kit branches. Verify `player_inputs`, `dash_direction`, and the build's public action tests for accepted and rejected inputs, exact receipts, aim exit, and scheduled packet retention.

## 5. Callback scheduling

- [x] 5.1 Add an enqueue operation to the existing runtime context and migrate the Elyms Remora producer first. Migrate equivalent producers touched by the clock work, using the existing queue insertion rules. Verify callback ordering and Remora's recursion guard using the current Elyms and Remora tests.
- [x] 5.2 Narrow the affected owner access to sequence and queue internals once the callers use the operation. Document the boundary in `docs/ARCHITECTURE.md` and verify the queue tests for causal priority, same-time events, detached domains and replay.

## 6. Timer ownership

- [x] 6.1 Move owner deadline projection out of the shared state matches, starting with Akane's modes and Jiuyuan's pact phases. Preserve the active-deadline and anchor distinction. Verify Akane's exact Overtone boundary and Jiuyuan's pact lifetime and phase during a foreign pause, extending the owning test if that last boundary is untested.
- [x] 6.2 Move owner-event clock selection alongside the typed events and pass Hotori's mode identity to the queue using owner and generation. Move the remaining owner-specific pause branches in the affected clock path. Verify `source_clock`, `hotori_pause`, `source_hotori`, and queue replay/overlap cases for world, action, replay and deployed-object progression. Record the clock boundary in `docs/ARCHITECTURE.md` and update its existing architecture checks.

## 7. Damage and healing dispatch

- [x] 7.1 Route shield-break overflow eligibility, assumptions and cap through Adler's owner policy. Keep residual arithmetic and receipt ordering in shared settlement. Verify `adler_a4_overflow` for ordinary shield absorption, live DEF and source eligibility, per-source deduplication, and processing before HP loss.
- [x] 7.2 Route the four existing healing notifications through gear dispatch. Verify `wrong_gate` for positive gross healing at full HP, living-wearer scope, expiry, rejected input, and buff application before later damage. Use the existing architecture checks to protect the resulting character-to-equipment boundary.

## 8. Static HP projection

- [x] 8.1 Extend the existing character and weapon build projections with typed static HP contributions. Migrate Edgar A5 and Eternal Waltz together, then move Koinobori's current team-qualified adjustment behind its adapter. Verify the Edgar, Eternal Waltz and Koinobori build and Studio cases for one exact rounding step, full and damaged starting HP, current team eligibility and equivalent receipts. Update `docs/ARCHITECTURE.md` with the shared projection boundary.

## 9. Studio Worker trial results

- [x] 9.1 Share the typed `TrialResult` projection in both runners' publication paths. Run `node tools/web.mjs test tests/streaming_trials.test.mjs tests/configured_workers.test.mjs` and verify one and multiple Workers agree on the representative report, sample order and aggregate combat metrics, with independent partial prefixes and the existing stop, resume and failure behavior. Extend the existing comparison if it only covers samples across Worker counts.

## 10. Integrated verification

- [x] 10.1 Compare complete deterministic reports and native replay with the starting revision on existing fixed-seed cases covering holds, switches, DoT copying, shield overflow, equipment healing and paused timers. Check trace order, timing, resource totals and random outcomes. Keep comparison output in the ignored cache.
- [x] 10.2 Review the diff, run `python tools/openspec.py validate reduce-combat-content-coupling --strict`, then run `python tools/checkpoint.py run --wasm-smoke`. Confirm the checkpoint selects the full Worker and native/WASM parity checks for the web change. Leave the resulting changes uncommitted.
