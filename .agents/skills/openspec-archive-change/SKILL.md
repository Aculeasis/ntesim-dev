---
name: openspec-archive-change
description: Finalize a completed ntesim OpenSpec change and synchronize its deltas. Use for openspec archive or opsx archive.
license: MIT
---

# Archive a change

Follow the [OpenSpec workflow](../../../docs/DEVELOPMENT.md#openspec-workflow). Confirm the selected active change with `python tools/openspec.py view`. Ask only if selection is ambiguous. Substitute its name for `CHANGE`.

```sh
python tools/openspec.py status --change CHANGE --json
python tools/openspec.py instructions apply --change CHANGE --json
python tools/openspec.py instructions archive --change CHANGE --json
```

1. Confirm the local change path and review archive guidance. Require every artifact to be `done` or explicitly `skipped`, apply `state == "all_done"` and `progress.remaining == 0`. Verify focused checks and strict validation passed on the current edits. Reuse valid results.
2. Compare each delta in `artifactPaths.specs.existingOutputPaths` with the corresponding `openspec/specs/<capability-path>/spec.md`. Preserve the full relative path. Check for conflicts with intervening edits, including scenarios that a replacement would drop. Account for new capabilities and explicitly declared retirements.
3. Run the workflow’s CLI archive command even if some or all deltas already match. Let the CLI synchronize outstanding changes. Never move files manually, overwrite an archive or bypass checks. On failure, inspect what changed, fix recoverable issues within scope and recheck before retrying.
4. Verify the archive path, completed `tasks.md` and every affected requirement and scenario, including removals and renames. Review the final diff and run the workflow’s checkpoint. Report the archive path, spec changes, checks and any unresolved issues.
