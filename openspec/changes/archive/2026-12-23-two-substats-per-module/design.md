# Design

## Context

The native console planner supplies explicit additions to Studio scripts. The WASM simulator consumes these scripts unchanged.

## Goals / Non-Goals

Preserve layouts, mains, specialization and rotations. Inventory search and changes to the Worker or UI are out of scope.

## Decisions

Scale both module rolls by occupied cells in Rust. This preserves the smaller values on Type II pieces without alternating stats. Count useful lines separately by piece count. Keep the three cartridge rolls independent because intensity recipes use different secondary stats there.

## Risks / Trade-offs

A complete build can exceed 100% static critical rate. Validate with the equipped Arc and document any substitutions on individual modules. Keep two distinct substats on each piece.

## Migration Plan

Refresh only selectable scripts and regenerate their saved results together. A rollback must restore both with the corresponding planner.
