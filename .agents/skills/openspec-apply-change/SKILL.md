---
name: openspec-apply-change
description: Start or resume implementation of a selected ntesim OpenSpec change. Use for openspec apply, opsx apply or openspec implement.
license: MIT
---

# Implement a change

Follow the [OpenSpec workflow](../../../docs/DEVELOPMENT.md#openspec-workflow). Use `python tools/openspec.py view` to resume the named or clearly selected change. Ask only if the choice is ambiguous. Substitute its name for `CHANGE`.

```sh
python tools/openspec.py status --change CHANGE --json
python tools/openspec.py instructions apply --change CHANGE --json
```

Confirm the local change path and read the files in `contextFiles`. Apply project context and relevant guidance. If `blocked`, use the CLI instructions to repair missing prerequisites within scope, then refresh apply instructions before implementing.

Work through pending tasks in dependency order. Update affected consumers and tests together. Verify each task against its stated outcome before checking it off in `tasks.md`, the only checklist. Match the task text at the returned `sourcePath` and `line`. Refresh apply instructions if the location changed and after each checkbox edit to confirm progress.

Fix recoverable failures and continue independent work. Leave partial tasks open. Ask before changing agreed scope or resolving a material ambiguity.

Confirm completion in fresh apply JSON. Run the workflow’s focused checks and strict validation. When the request includes delivery, continue with [archive](../openspec-archive-change/SKILL.md) and the final checkpoint. Report progress, checks and any remaining blockers.
