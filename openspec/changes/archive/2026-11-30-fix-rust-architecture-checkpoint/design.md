# Design

## Context

The Python architecture suite checks compiled-source boundaries independently of Cargo. Checkpoint currently selects the suite for tooling and data edits. Sakiri's team-owned DoT modifier is evaluated from both generic packet damage and Scorch ticks.

## Goals / Non-Goals

Make the architecture guard follow its Rust inputs and keep Sakiri's modifier evaluation at the existing team effects boundary. Combat timing and arithmetic retain their existing behavior across native and WASM execution.

## Decisions

- Route both calls through `characters::team`. Ordinary hit calculation continues to check the packet's DoT semantic tag and applies the modifier at the same point after gear. A Scorch tick is already a DoT and uses the same bonus directly. Eligibility and handle counting stay in Sakiri's owner module.
- Select the existing `test_architecture.py` module through `tools/python_tests.py` for Rust-only changes. Keep the full Python suite when other changed inputs already select it. A successful full-suite receipt covers the focused check.

## Risks / Trade-offs

The focused check scans Rust module boundaries on each applicable checkpoint. This catches source-only regressions without assigning unrelated Python test modules to ordinary Rust edits.
