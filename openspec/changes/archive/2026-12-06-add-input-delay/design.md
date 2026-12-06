# Design

## Context

`dsl/live.rs` and `dsl/live_followup.rs` identify the next authored input. `simulation/runtime/source/windows.rs` projects the corresponding owner gate and cinematic release, settling queued events as it goes. The interpreter then evaluates the selected path and `source/actions.rs` admits player commands, including the implicit switch for an off-field actor.

Studio opens Settings from the compiled draft. `SettingsDialog` uses the WASM option parser and `useConfig.changeOptions` applies the Rust source edit to the current draft. The editor source already drives runs, export and sharing.

## Goals / Non-Goals

Use the shared Rust scheduler for deterministic player input timing in native CLI, WASM and Worker runs. Scope the delay to authored player inputs and the switches they imply. The model uses a fixed duration and the existing owner-specific transition, pause and admission rules.

## Decisions

1. **Keep the intended follow-up visible.** Recognize `delay()` as a statement in binding, source inspection and live interpretation. Extend the straight-line and guarded follow-up scans to pass through delay calls on the selected path. Reuse the current gates and completion fallback. Keep preview read-only and bounded. It needs the successor and its timing parameters, while the actual interpreter evaluates each reached delay expression once in its lexical scope. Preserve the existing barriers at waits, observations and state mutations. Use the reached delay's range if normal execution hits a barrier or rotation end before a player input. Existing explicit action windows keep their declared yield behavior.
2. **Apply the time offset at the input boundary.** Let the live interpreter choose the branch and authored action at the normal yield point. Accumulate local delay values in exact microseconds. The first reached player press can take a local delay, and subsequent presses also add the scenario default. Apply the pending local amount to the next press only, including an implicit switch. Count the following ability independently for the scenario setting. The same admission path covers expanded counts, explicit swaps and ordinary abilities. Autonomous Support Skills, ticks and other scheduled effects keep their own clocks and sequencing.
3. **Advance once per selected press.** After selecting the next press and its timing boundary, advance through the combined delay via the existing event scheduler. Resolve the concrete command from settled owner state and use ordinary admission at the resulting timestamp. If a causal event during the interval introduces another finite cinematic, continue to respect the current cinematic release rule without restarting the authored delay. Preserve the resolved branch through that interval. Let the usual stop and safety policies end execution before a pending press where applicable. Keep actual timestamps, source occurrences and any reached interval available to replay and playback, including stops before admission. Timestamped native commands use the resolved times on replay so the offset is applied once.
4. **Edit the scenario through Settings.** Extend the compiled options consumed by Studio and the Rust option parsing and edit path. Convert the Settings decimal in milliseconds exactly and write a positive delay as an exact DSL duration. Use the option-removal path for zero, including an explicitly authored zero. The field reads the compiled source and preserves the exact value when editing or redisplaying it. Add concise help by the field and expand `LanguageReference` and `docs/NTE_DSL.md` to recommend `delay()` for a late press and `wait()` for intentional idle time. Update the shared action-timing reference to describe the zero-delay baseline and the configurable offset.

## Risks / Trade-offs

- An action can gain a late hit, lose its combo continuation or reach a different cooldown across the delay. Verify exact offsets in an unaffected chain and causal behavior in a case where an event settles between the gate and the press.
- Option edits touch a script shared by the editor, execution, export and sharing. Exercise absent zero, positive fractional milliseconds, removal and invalid input through the existing exact edit boundary and the Settings UI.
- The live source interpreter and the static rotation compiler serve different consumers. Keep DSL recognition and diagnostics consistent where applicable, and use the live source path for state-dependent delays so static timing projections cannot silently treat a delay as idle or drop it.
