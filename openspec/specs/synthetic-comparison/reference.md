# Paired synthetic comparison

`compare-rotation-synthetic BASE.json BASE.nte CANDIDATE.json CANDIDATE.nte SEEDS.json` retains both [batch reports](../synthetic-batches/reference.md) and adds signed per-seed deltas.

## Comparable context and preflight

Require equal duration, mode clock, clock ID/rate map, target IDs and initial/max HP, shield order and stream-name/sequence map. Actors, actions, resources and plans may differ. The common seeds override both fixture seeds. Preflight both sides against one combined 1,000,000-event budget before running either. Invalid context, seeds, compilation or work estimates exit 1.

## Pairing, completeness and direction

Pair in request order by exact seed. Each complete pair yields checked i128 **candidate minus baseline** deltas as decimal strings. Overflow rejects aggregation. A failed or pending side leaves null deltas and retains partial metrics, diagnostics and hashes. Count `eligible_pairs` but withhold `paired_statistics` unless every pair completes. Exit 2 for incomplete results, 0 otherwise.

Use [batch statistics](../synthetic-batches/reference.md#metrics-and-uncertainty) on per-seed differences. Standard error assumes independent pairs. Matching streams need not align draws after a changed call order. Positive deltas mean larger candidate values.

## Identity and example

SHA-256 covers ASCII `synthetic-paired-compare-v1` followed by baseline fixture and source, candidate fixture and source, then seed request. Prefix each input with its big-endian u64 byte length. Swapping sides changes identity and reverses deltas.

With [this fixture](../../../examples/synthetic-random.json), the [candidate](../../../examples/synthetic-candidate.nte) settles one fewer hit than the [baseline](../../../examples/synthetic-random.nte). Its offered damage delta is −10 or −25 health units.
