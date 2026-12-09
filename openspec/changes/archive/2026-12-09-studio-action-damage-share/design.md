# Design

## Context

Detailed runs retain admitted action and hit metadata. Compact trial observations retain counts by primary slot and damage by public source ID. A public source ID can combine distinct metadata, and the displayed sample can omit sources that settled in other seeds.

## Goals

- Count admitted QTEs, including support skills dispatched by a switch.
- Reuse settled damage and native metadata for the action category totals across all completed seeds.

## Decisions

- Classify admitted invocations by QTE input role and then by primary slot. Count Arc, Special (G), Dash and Jump from the existing player input receipts.
- Classify damage by the delivered packet's Arc chain classification, QTE input role and primary slot, in that order. Use Other for sources without these markers, including standalone procs, reactions and break damage. This describes the source of delivered damage. An input may appear in Counts without supplying a named damage category.
- Reduce rounded observation damage by actor and action category before merging sources in the compact path. Use the same classifier for detailed receipts. Transport the per-actor totals in the compact WASM observation and expose per-category mean damage in the actor aggregate and portable report.
- Require the breakdown on portable import. Regenerate reports produced before the breakdown was recorded.
- Normalize each character's mean category damage to that character's total mean damage. Display mean damage as the secondary value so the view is independent of the selected DPS clock basis.

## Verification

Compare detailed and compact observations, exercise the WASM observation codec, and check the report selector, normalized chart and portable result import.
