## Context

The direct workflow currently describes local corrections. A repository audit can reveal many unrelated edits across components. The project already distinguishes an intended contract in accepted specs from a specific implementation in an active change.

## Decisions

- Classify the work by its effect on the product. Scope breadth and duration alone do not require a tracked change.
- Apply the direct workflow to review and verified maintenance. Use a scoped change for each coherent material product or tooling change that the review surfaces and the user wants implemented.
- Keep the existing accepted specs, focused checks and checkpoint as the sources of requirements and verification. Temporary review inputs and findings can live under `cache/`.

## Risks / Trade-offs

A refactor can accidentally change semantics. Review the affected callers and run the existing checks. If an intentional material change is needed, track it on its own scope.
