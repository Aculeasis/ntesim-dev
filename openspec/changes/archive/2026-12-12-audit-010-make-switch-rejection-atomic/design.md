# Design

## Context

No prerequisite change. Evidence comes from `49f1a8b`.

In `crates/content/src/simulation/runtime/execution.rs`, `switch_actor` calls `revive_regression` before `parry_switch_admission`. The alternate `execute_sheep_support` return bypasses the parry guard. Save this under `cache/` and run `python tools/cargo.py run -p ntesim-cli --locked --offline -- run-script cache/revive.nte`.

```text
options duration=30 crit=fixed;
iroi char lvl=80/80 awakening=0 talent=8,8,8 qte=8 start_energy=100 start_moon=100;
daffodil char lvl=80/80 awakening=0 talent=8,8,8 qte=8 start_energy=0;
target hp=100000000 def=1080 resist%=0;
active iroi;
iroi skill[hold=0.4]; wait(1); iroi burst; wait(1); daffodil swap[parry=true];
```

The failed switch at 6,266,687 absolute µs leaves Daffodill at 1,618 HP. Replace the swap with `wait(0);` and set `duration=2.261940` for the same elapsed clocks and prior damage of 1,993 with 16,180 HP. For Sheep Support add `start_cycle=100` to Iroi and omit `iroi burst; wait(1);`. The current run spends 100 Cycle and records `actor_parry` without field entry.

## Goals / Non-Goals

Preserve diagnostic precedence, prior events, source locations and valid owner timing. Exclude general kit reorganization, revival formula changes and engine-wide rollback.

## Decisions

Distinguish ordinary switch, revival and support substitution before commitment. Keep existing cooldown and owner eligibility checks. Reject an entry-bound parry on a substitution before any spend or enqueue. Reuse the rejection representation from `runtime/parry.rs`.

For revival, prepare the affected actor and queue state privately on this rare branch. Evaluate reaction, incoming entry and parry against the prospective state. Publish once on success. A pre-revival parry check can see the wrong HP or availability. Restoring HP alone misses the once-per-dream flag, lamb timers, removed events and A6 grants. Keep the existing exit, entry, gear, owner entry and reaction order. Preserve the shared Rust path for detailed reports, compact failure reconstruction, CLI and WASM.

## Risks / Trade-offs

A rejected branch could leak queued work → compare the pre-admission actor state, regression maps, pending lamb identities, sequence and RNG in an owner test. Final failure cleanup can change queue length, so compare before cleanup. Valid switches must match prior traces exactly apart from build identifiers.

## Migration Plan

Land the focused change and its checks together. Revert that unit if the acceptance comparison fails. No data migration or compatibility path is required.

**Luna assignment** — Check available models and start the latest Luna with `fork_turns="none"` and `reasoning_effort="xhigh"`. Read AGENTS.md first. Trace every return between switch preparation and publication in runtime/execution.rs, runtime/parry.rs and characters/iroi/regression.rs. Which writes can survive rejection? Return paths, symbols, exceptions and one counterexample. Research only, with bounded tracked searches and no builds, edits or further delegation. The primary agent decides the design and runs all checks.

Use repository fixtures and the reproducible inputs described here. No game client access, gameplay sessions, video or manual calibration.
