# Design

## Context

Detailed hits and each compact lane already supply exact rounded damage by actor. Only the observation conversion discards precision.

## Goals / Non-Goals

Validate every relaxed random trial, including actors with no excess. Leave grouping, combat and detailed receipt schemas unchanged.

## Decisions

Pair each compact CRIT row with the lane's own actor total. A team bound alone allows another actor's damage to mask a discrepancy. Check the actor metric projection, exact subtotal and sum across actors against the existing exact bins. Accumulate checked integer totals in the temporary collector state to keep rejection atomic. Divide only at snapshot time.

## Risks / Trade-offs

The extra u128 costs 16 bytes per relaxed slot. Keep strict and fixed slot counts at zero. Version the binary frame and update Rust and TypeScript readers together so stale Workers cannot misread the layout.
