---
name: openspec-explore
description: Explore a design, investigate a problem or clarify requirements before or during an ntesim change. Use for "openspec explore" or "opsx explore".
license: MIT
---

Investigate in read-only mode. Start with the observable outcome or a concrete failing case.

- Find the [owning capability](../../../openspec/README.md). Read the relevant requirement and its scenarios. For a selected change, compare the proposed delta and relevant decisions with the current contract. Use `python tools/openspec.py view` for progress.
- Check the evidence with targeted `git grep` searches and bounded excerpts. Trace the behavior through the owning code and existing tests. For mechanics, compare the card’s sources and assumptions with the Rust values and units.
- Separate verified facts, assumptions and open questions. Cite the evidence, explain tradeoffs and identify what would settle any uncertainty. Ask only when the answer materially changes the recommendation.

Use the [workflow guide](../../../docs/DEVELOPMENT.md#choosing-a-workflow) to distinguish a direct fix, a lightweight spec edit and a full tracked change. Keep findings in the conversation unless the user asks to record them. A design answer alone does not authorize edits.

If asked to record a plan, use `$openspec-propose` for a new change or `$openspec-update-change` for the selected change. Continue to implementation only when authorized.
