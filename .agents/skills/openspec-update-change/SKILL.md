---
name: openspec-update-change
description: Revise or reconcile an active ntesim change's planning artifacts. Use for openspec update change or opsx update. CLI skill regeneration is separate.
license: MIT
---

Follow the [OpenSpec workflow](../../../docs/DEVELOPMENT.md#openspec-workflow). Keep planning edits inside the selected change.

## Select the change

Run `python tools/openspec.py list --json`. Stop before writing if the repository root is missing or unexpected. Use the named or clearly selected change. Ask only if the target or intended outcome remains ambiguous. Keep unrelated work separate.

Run `python tools/openspec.py status --change CHANGE --json`. Read the current files in `artifactPaths.<id>.existingOutputPaths` and check the requested revision against the relevant [requirements](../../../openspec/README.md) and implementation.

## Reconcile the plan

- Trace the decision through scope, design, deltas and tasks in either direction. For a general review, look for contradictions, omissions and duplication. Edit only affected passages within the user's authorization. Leave a coherent plan alone.
- Preserve completed work in `tasks.md`, the only checklist. If an earlier result no longer satisfies the revised plan, make the remaining work explicit.
- For substantial revisions, run `python tools/openspec.py instructions ARTIFACT --change CHANGE --json`. Read the current dependencies and follow the template. Apply context and rules without copying them.
- Keep edits inside `changeRoot` after resolving symlinks. Leave skipped artifacts untouched. Use `$openspec-propose` for entirely missing artifacts when completing the plan is in scope.
- An existing delta can make a glob appear complete. Before adding a requested delta, refresh status and instructions, check dependencies and choose a matching concrete path. Preserve existing files.

Review the diff and refresh status. For a planning-only request, run strict validation as described in the workflow, report revisions, gaps and any effect on completed work, and stop. If implementation is already authorized, continue with `$openspec-apply-change` once the revised plan is ready.
