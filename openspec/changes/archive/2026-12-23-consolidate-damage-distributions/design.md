# Design

## Context

`DamagePanels` renders independent character and element pies. Native actor aggregates already contain mean total damage and field times in seconds for both bases. See `proposal.md` for motivation.

## Goals / Non-Goals

Keep the change in React presentation and existing UI tests. Do not add a native rate metric, compute a mean of per-trial ratios, change binary/report formats, or refresh translations.

## Decisions

- Keep the distribution mode as local React state in `DamagePanels`, defaulting to characters. Use the fixed heading DPS Distribution and an accessibly named Character / Element selector without repeating its choice in the heading. Reuse the pie, retaining character-slot and element colors. Unlike separate cards, this uses one location and preserves the choice across basis changes and streaming updates.
- Replace the element card with a pie titled DPS by Field Time, matching the requested chart style. Divide native damage means by native field-time means directly; both aggregates cover the same seeds, so this is also summed damage divided by summed field time. Pie shares normalize these actor-specific rates by their sum, not by team DPS.
- Include all attributed damage, including off-field effects. Explain the formula in the chart container's tooltip rather than adding a visible paragraph. Do not derive min/max/std from unrelated marginal statistics.
- Exclude zero-time actors from the pie and explicitly name them as unavailable in the card. Preserve the enclosing rate-availability gate and shared time-basis prop.
- Keep Rust, native, WASM, Worker, persistent settings and exported report contracts unchanged. Existing report-image capture includes the rendered cards.

## Risks / Trade-offs

- The ratio can favor off-field damage dealers → label the denominator and explicitly disclose off-field damage.
- Mean damage / mean time differs from the mean of per-seed ratios → state the formula and omit fabricated uncertainty.
- Zero field time produces undefined division → identify unavailable actors instead of assigning zero.
