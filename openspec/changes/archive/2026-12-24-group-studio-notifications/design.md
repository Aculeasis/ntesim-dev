# Design

## Context

The aggregate already provides per-character statistics.

## Goals / Non-Goals

Group information without changing simulation or transport.

## Decisions

Build nonempty information groups in Studio. Use the same groups for the count, heading and rows. Reuse warning layout for aligned names and details.

## Risks / Trade-offs

Keep the character name in the collapsed title for a single affected character. Verify both single and mixed results.
