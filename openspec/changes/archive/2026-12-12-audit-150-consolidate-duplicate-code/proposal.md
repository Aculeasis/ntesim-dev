# Proposal

## Why

Maintainers can implement the same rule in several kits, projections, tools or test helpers without finding the first implementation. A local repair leaves the same maintenance cost everywhere else.

## What Changes

- Give each equivalent operation a single maintained implementation across the repository. Find copies during implementation using both structural comparisons and caller analysis.
- Migrate every equivalent consumer, remove superseded paths and make deliberate differences visible. Include production, tests, author-operated tools and cross-directory copies.
- Put real reuse examples next to the services future contributors will use. Repeat the search on the finished tree and account for retained similarities.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

None. This refactor preserves the accepted requirements.

## Impact

All maintained code, from Rust engine and research to Studio and repository tooling. Preserve contracts, independent oracles and performance-sensitive behavior. No prerequisite.
