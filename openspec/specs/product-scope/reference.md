# Product requirements

Compare team DPS under declared scenarios and explain the results. CLI and Studio use one Rust engine and [script frontend](../script-inspection/reference.md). Keep assumptions and uncertainty visible. See [requirements](spec.md).

## DPS relevance and modeling boundary

Model each direct and indirect cause of team damage. This includes packet amounts and counts, recipients, reactions, modifiers, resources, action availability, timing and the DPS denominator. For example, healing can enable a buff or change an HP-dependent coefficient. Shields and incoming damage can alter an equipped effect.

Record simplifications in the [owning mechanics card](../../../docs/mechanics/README.md). Explain the affected scenarios, why an omission cannot change their DPS and when a fuller model would be needed. Show applicable assumptions in reports and exports. A simplification that changes DPS needs independent numerical and causal checks. Unknown relevance remains unresolved. A reached unsupported damage dependency prevents a complete result.

Targets are [anonymous stationary dummies](../../../docs/mechanics/shared/dummy-targets.md) with declared combat stats. All eligible targets are in range. Uncapped area hits reach every eligible dummy. Apply owner-specific targeting, per-hit caps, damage distribution, target-count conditions and delivery timing. Keep unknown selection rules explicit.

Use scenario conditions for proximity, interruptions and incoming damage. Exclude spatial coordinates, radii, placement, movement simulation and enemy AI. Survival, visual and city systems are outside the required scope except for their DPS-relevant effects.

## Rolling data policy

Cite websites, videos and other external sources. For independent research, preserve the method, measurements, units and calculations. Include dates and versions when known. Missing metadata alone does not block research.

For data extracted directly from the client, omit citations and extraction history from documentation and code comments.

Use current evidence for released characters and equipment. Recency alone cannot resolve conflicting observations. Keep existing input identities and integrity checks for reproducibility. Research requires neither a frozen release date nor archived client packages, per-source hashes or historical replay.

Before implementing a new character, extract the character's data afresh from the current installed client containing the released kit. Older exports can contain prerelease values under the same character ID. Use them only for comparison. Guides and recordings can help interpret behavior but cannot replace the extraction.

When interpreting mechanics, prefer the original Chinese descriptions and tutorials for the same release. Use other languages to cross-check wording or when the Chinese text is unavailable. Translations can lose conditions, timing or distinctions between recipients.

## Scope and priority

- One shareable [script](../../../docs/NTE_DSL.md) defines builds, options, targets and sequential actions. Support exact expressions, live queries, conditions, loops and typed input flags. Exclude user functions, priority lists and game controls.
- [Builds](../runtime-content/spec.md) specify progression, purchased levels, awakening choices, weapon refinement, sets and starting resources. Author console stats via `add stats`. Only declared sets grant automatic set effects.
- [Combat](../combat-execution/spec.md) distinguishes field control, recovery and pending hits. Apply the owner's chain, hold, switch, cancel, refund, Support, counter, form and off-field rules. Track reactions, Break, resources and timed effects. Explicit Critical Dodge and parry assumptions preserve costs, timing, eligibility and provenance.
- [Execution](../script-execution/reference.md) uses absolute time for waits and events and relative time for the duration target and canonical DPS. Failed admission stops immediately. Report the source location, explicit waits and prolonged idle separately from action recovery.
- [Reports](../combat-execution/reference.md) retain engine, input and content identities, seeds, quality, limitations and failures. The static [Studio](../studio-application/spec.md) supports local persistence, file exchange and offline use through Workers and WASM. Simulation requires no account or server.
- Preserve deterministic seeds and continuing state in repeated rotations, bounded searches and comparisons.

## Validation and completion

Check legal configurations and rotations against independent arithmetic, combat logic and applicable community references. Verify CLI and browser parity and reproducible [distribution](../distribution/spec.md#release-criteria). Scope each conclusion to the branches exercised.

## First usable baseline

| Area | Minimum evidence |
| --- | --- |
| Characters | For each released character, a legal endgame A0 build with unlocked damage-relevant ordinary passives, full ordinary chain, Skill and Ultimate. Include resulting forms, recasts, delayed, periodic and off-field packets, summons, resources and team effects. |
| Equipment | A legal configuration for each released weapon and set. Verify static stats, conditional and unconditional effects, triggers and expiry. Check at least one refinement per weapon. Record progression, purchased and effective levels, awakening selections and refinement. |
| Continuing combat | Each character participates in a saved ordinary rotation covering attacks, Skill and Ultimate for at least two cycles without resetting clocks, resources, effects, cooldowns, targets or RNG. Exercise switching, off-field delivery, reactions, Break and recipient rules with single and multiple targets. No fixed duration or optimal team is required. |
| User workflow | Exercise input, execution, causal reports and comparison in the CLI and Studio. Check each owner independently in Rust. Verify native, WASM and Worker outputs and diagnostics at contract changes and integration milestones. Bind saved inputs to identities, assumptions and seeds. |

Every advertised selection must resolve its damage dependencies. A hold, counter, cancel, progression choice or other branch outside the baseline still needs support if requested or reached. Reject unsupported selections with a precise diagnostic. Exclude failed, truncated and unsupported runs from successful aggregates and rankings. Record coverage and limitations with the owning card and tests.
