# Bounded synthetic search

`search-rotation-synthetic FIXTURE.json SEARCH.json` ranks a finite list against one synthetic fixture and [seed list](../synthetic-batches/reference.md).

## Request and bounds

Schema 1 accepts `seeds`, `objective` and `candidates` in at most 1 MiB. Reject unknown fields. Each of 1–64 candidates needs a unique nonblank `id` up to 128 UTF-8 bytes and inline [`source`](../synthetic-rotations/reference.md). Specify a declared target, [target metric](../synthetic-batches/reference.md#metrics-and-uncertainty) and `minimize` or `maximize`. Preflight every candidate against a combined 1,000,000-event budget. Invalid requests exit 1.

## Ranking and incompleteness

Each candidate retains its source hash and batch. Count `eligible_candidates` with all seeds successful and no pending events. Any incomplete candidate makes `ranking` and `best_candidate_ids` null and returns exit 2. Otherwise exit 0.

Compare exact u128 sums over the common denominator. Report each empirical mean as a decimal numerator and integer denominator. Preserve request order for ties and return all tied best IDs. Use [paired comparisons](../synthetic-comparison/reference.md) to examine uncertainty in differences.

## Input identity

SHA-256 covers ASCII `synthetic-candidate-search-v1` followed by fixture and original request bytes, each prefixed by its big-endian u64 length. Candidate source hashes use decoded UTF-8. Nested batches use compact serde JSON containing `schema_version: 1` and `seeds`. Save the exact decoded source for [individual seed replay](../synthetic-batches/reference.md#hashes-and-replay).

See the [example request](../../../examples/synthetic-search.json) and [ranking tests](../../../crates/research/src/search/rotation/tests.rs).
