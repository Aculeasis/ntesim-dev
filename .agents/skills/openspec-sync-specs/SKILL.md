---
name: openspec-sync-specs
description: Merge selected OpenSpec deltas into current ntesim specs only on an explicit standalone sync request, including "openspec sync" or "opsx sync". Leave the change active.
license: MIT
---

[Normal archive](../../../docs/DEVELOPMENT.md#openspec-workflow) already synchronizes deltas. Skip this skill when archiving.

## Select the deltas

Use the selected active change. If unclear, run `python tools/openspec.py view` and resolve any ambiguity before writing.

1. Run `python tools/openspec.py status --change CHANGE --json`. Verify the local project and change roots. Use only `artifactPaths.specs.existingOutputPaths`. Honor any requested subset exactly. Stop on unknown paths or an empty selection.
2. Run `python tools/openspec.py instructions specs --change CHANGE --json` once. Stop on command errors or invalid JSON. Apply returned rules to spec content only.
3. Map each delta under `openspec/changes/CHANGE/specs/` to the same relative path under `openspec/specs/`. Check that each path resolves inside its own root. Compare the delta with the affected requirement blocks and all their scenarios before editing.

## Merge into current specs

Preserve existing Purpose, order, unrelated text and local edits. Match headings exactly. Skip already applied operations. Stop on conflicts or ambiguous matches. Keep delta section headings out of current specs.

- **RENAMED** changes the FROM heading to TO in place. Apply any subsequent modification under the new name.
- **REMOVED** deletes only the named requirement and its scenarios.
- **MODIFIED** requires an existing requirement and the full replacement block. If any existing scenario is missing, report the stale delta and leave the requirement intact.
- **ADDED** appends a new requirement. A matching name with different content is a conflict. Create a missing spec only from additions, with a title, `## Purpose` and `## Requirements`. Copy the delta’s Purpose if present. Otherwise use a brief TBD and report it.

If the merge would leave no requirements, delete `spec.md` only when this sync removes the last requirement, the change’s `.openspec.yaml` declares `retire_capabilities: true`, and the file contains only a title, Purpose and well-formed Requirements. Otherwise leave it intact and report the blocker. Preserve sibling files.

Review the diff and run `python tools/openspec.py validate --specs --strict --no-interactive --concurrency 4`. Report merged or blocked changes, any retirement including its deleted Purpose, and validation failures. Leave the change and checklist untouched.
