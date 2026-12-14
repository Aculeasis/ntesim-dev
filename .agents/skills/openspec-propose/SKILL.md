---
name: openspec-propose
description: Plan a new ntesim OpenSpec change or finish an incomplete proposal. Use for openspec propose or opsx propose.
license: MIT
---

Follow the [OpenSpec workflow](../../../docs/DEVELOPMENT.md#openspec-workflow). Keep planning edits inside the selected change.

## Scope the change

Run `python tools/openspec.py list --json` to confirm the repository root and find active changes. Stop before writing if the root is missing or unexpected. Report the CLI diagnostic and avoid automatic initialization.

Read [project rules](../../../openspec/config.yaml), the relevant [requirement](../../../openspec/README.md), implementation and nearby tests. Identify the observable outcome and the smallest change that achieves it. Ask only if the target or a decision affecting scope or acceptance remains unclear.

Resume the selected change. For a new one, choose an unused kebab-case name and run `python tools/openspec.py new change CHANGE`. Use the configured schema.

## Complete the plan

1. Run `python tools/openspec.py status --change CHANGE --json`. Follow `requires` from `applyRequires` through all dependencies, including those of completed artifacts. Status checks file presence. Unless specs are skipped, check for a delta for each affected capability.
2. For each missing artifact or delta in dependency order, run `python tools/openspec.py instructions ARTIFACT --change CHANGE --json`. Read current dependencies from disk. Follow the template and instructions. Apply context and rules without copying them. Leave skipped artifacts alone.
3. Use `resolvedOutputPath`. For a glob, choose a matching file using the capability's full path. Verify the concrete path stays inside `changeRoot` after resolving symlinks. Preserve existing edits. Verify each file and refresh status after writing.

Keep design focused on decisions the implementer needs. Use `tasks.md` as the only checklist. Avoid speculative abstractions and extra planning documents.

For a planning-only request, run strict validation as described in the workflow, report the change path, readiness and gaps, and stop. If implementation is already authorized, continue with `$openspec-apply-change` once the plan is ready.
