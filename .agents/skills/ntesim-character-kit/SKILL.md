---
name: ntesim-character-kit
description: Add or complete a playable character's full combat kit in ntesim. Use alongside OpenSpec for research, planning, implementation or review of a new or partially implemented kit. Skip isolated fixes, builds, rotations and equipment-only requests.
---

# Character combat kit

Use [full OpenSpec](../../../docs/DEVELOPMENT.md#openspec-workflow) for a new kit. Resume the selected change and keep `tasks.md` as the only checklist. Stay within the requested stage for exploration, planning or review.

## Establish release data

Before implementing a new character, extract fresh data from the current installed client. Make this a prerequisite in `tasks.md`. Follow the reader instructions in `.local/AGENTS.md` where available. Keep new exports separate in `cache/`. On resume, reuse only exports from this change if the client is unchanged. When in doubt, extract again.

Confirm the client contains the released kit. Check progression and trace playable abilities through the selected sections and triggers to the actual damage packets, effects and timing records.

If a format change breaks decoding or silently drops required fields, repair the reader and rerun extraction on the affected assets. Verify the new character's records even if a known sample passes. **If required release data cannot be extracted, stop the kit implementation.** Leave the task open and report what is missing, what you tried and what would unblock it. Never fill gaps from older dumps or guides.

## Find missing behavior

Sketch a legal endgame A0 opener and the next entry after teammates act. Which button changes meaning, what makes the next press possible, and which effects keep working off field?

Cross-check the rotation against the released kit in both directions. Look for an effect with no way to reach it, or a reachable variant without evidence. Consider the Normal chain and branches, Skill, Ultimate, Support entry, forms, counters, summons, traits, breakthrough passives, each awakening and count-based resonances. Include indirect [DPS effects](../../../openspec/specs/product-scope/reference.md#dps-relevance-and-modeling-boundary) such as healing that enables a buff.

Prefer [original Chinese descriptions and tutorials](../../../openspec/specs/product-scope/reference.md#rolling-data-policy) when available. Other languages can help resolve ambiguities. If translations disagree, check the disputed condition against the actual trigger, recipients and observed play. Distinguish observations, interpretations and what would disprove them in the [mechanics card](../../../docs/mechanics/README.md#responsibility-and-authority).

## Make a wrong implementation fail

A passing test may already assume the wrong rule. Predict the first observable difference between plausible implementations using evidence or independent arithmetic. Turn it into an OpenSpec scenario or Rust assertion. Pick the questions and [examples](references/probes.md) that fit the kit.

- **Which variant actually ran?** Give talents different levels. Change target count between selection and impact. Check whether a child hit inherits the original choice.
- **Which events qualify?** Trace a team passive back to each producer, including indirect routes. Then follow the new character's events into allied kits and equipment. Test a similar event that should give nothing.
- **What did the recipient gain?** Compare the same grant just below capacity and at capacity. Separate credited units, fractional carry and overflow. Which of them can trigger a passive?
- **What does “once” mean?** Follow the key used for a limit back to its writer. Can two summons share a recorded command? Can one survive a refresh? Vary an incidental input such as party order when it should leave the result unchanged.
- **What survives the next press?** For [follow-up inputs](../../../docs/mechanics/shared/action-timing.md#follow-up-inputs), check the outgoing action, next input and owner state. Distinguish cancellation, early switching and work already launched.

## Verify the playable build

Follow the [executable roster and kit policies](../../../docs/ARCHITECTURE.md#content-ownership) from build selection to delivery. Run a strict [continuing team script](../../../examples/exe-nova-continuing.nte) through the next entry. Compare readiness queries with actual admission. Inspect the hit timing, recipients and resource changes behind the DPS.

Check the same build and rotation in native execution and Studio, including affected catalog entries, labels and [replay attribution](../../../docs/WEB_ARCHITECTURE.md#trace-a-report). Parity checks integration because both hosts share the combat logic.

## Independent review

When a second perspective would help, delegate a bounded question. Luna suits row lookups and caller searches. Prefer a strong reasoning model such as Astra for disputed timing, interactions between kits or a fresh review before archive. Work solo when the answer is clear or delegation is unavailable.

Give a fresh reviewer the player request, relevant evidence and candidate changes without your conclusions. Ask for a reachable counterexample, expected event and basis. Keep edits and validation coordinated. Reproduce findings before changing code, cover confirmed misses and revisit affected tasks. Report what changed, what you verified and which assumptions still affect play.
