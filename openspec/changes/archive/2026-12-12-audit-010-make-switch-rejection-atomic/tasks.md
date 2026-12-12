# Tasks

## 1. Revival admission

- [x] 1.1 Run the fresh Luna assignment in `design.md`. Verify its caller map and any conflicting case against the current tree before deciding the edit.
- [x] 1.2 Replay both versions of the revival script in `design.md`. Extend `simulation/tests/source_parry.rs` and the existing Iroi held-action controls to distinguish the late parry failure from an earlier cooldown failure. Confirm identical elapsed clocks and prior damage with 16,180 HP on rejection.
- [x] 1.3 Make revival provisional through the last admission check. In an owner-level check compare the regression and dream flags, pending lamb identities, grants, actor, RNG and queue sequence before cleanup. Verify successful revival still commits once.

## 2. Support substitution

- [x] 2.1 Reject the entry-bound parry before Sheep Support can spend or schedule. In `source_iroi.rs` compare the rejected script with the valid no-parry control, checking field actor, Cycle, first diagnostic and absence of a false parry receipt.
- [x] 2.2 Run `python tools/cargo.py test -p ntesim-content --locked --offline -- source_parry source_iroi iroi_clock` and compare retained failure replay with the detailed CLI output. Check that accepted ordinary parries and successful support timing are unchanged.

## 3. Integration

- [x] 3.1 Review the stable diff and run `python tools/openspec.py validate audit-010-make-switch-rejection-atomic --strict --no-interactive` and `python tools/checkpoint.py run` serially. Resolve failures and rerun affected checks before delivery.

## Workflow follow-up

- After implementation and checks pass, run `python tools/openspec.py archive audit-010-make-switch-rejection-atomic --yes` and check the synchronized requirements.
- Review the archived diff, run `python tools/openspec.py validate --archived --strict --no-interactive --concurrency 4` and repeat `python tools/checkpoint.py run` on the final tree.
