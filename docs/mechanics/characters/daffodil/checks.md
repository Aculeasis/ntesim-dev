# Daffodil — checks and continuing rotations

[Combat reference](action-damage.md)

## Zero-start continuing rotation

The 36-second scenario in [`daffodil-zero-start-continuation.json`](../../../../reviews/q10-energy-ledger/daffodil-zero-start-continuation.json) schedules 30 ordinary Normal inputs from 0.0 s through 23.2 s, Skill at 24 s, Burst at 26 s, and five more Normal inputs from 32.0 s through 35.2 s. With synthetic 1000 ATK, target DEF 1080/RES 0, fixed noncritical damage, and a 36-second denominator, it settles 155 hit receipts. The first 30 inputs are six level-eight five-input chains: `6 × 5463/2 = 16389`, using the [Normal-chain oracle](../../../../reviews/q10-game-action-binding/daffodil-normal-chain.json). Existing [Skill/Burst packet oracles](../../../../reviews/q10-game-action-binding/daffodil-skill-burst-packets.json) give `5145/2` and `15081/2`; Insight makes the continuing Normal chain `5463/2 × 11/10 = 60093/20`. Total damage is `590133/20` and exact horizon DPS is `196711/240`.

The scenario starts Daffodil, Mint, and Linko at zero energy with explicit 120-unit capacities. Its caller supplies a 120-energy Burst cost; this is a fixture input, not evidence that the native action admission cost or readiness timing is known. Under `daffodil.ordinary_hit_energy_v1`, at the 36-second horizon the source has 20 energy after the one 120-cost spend, with 5 overflow and 413/1000 carry. Each ally ends with 87 energy and 1239/5000 carry. Normal/Skill hit eligibility, the 3/5 CHAOS recipient relation, delivery timing, and chain continuity remain tested hypotheses; the sequence does not establish native animation, cancel, action-admission, or live-readiness behavior.

## Continuing kit checks

The selected owner models also bind held Mirror on Water, paid Displaced Edge with suspended Normal progress, authored plunge, one Critical-Dodge Riposte, qualified Support and charge-funded Phantom Step. An admitted Step captures its recipients, Normal talent and one finisher token; live parry or the A2 fallback can authorize that token once. Qualified QTE retains its Support talent and ordinary recovery until an eligible live parry spends one charge; its AppearSuccess child separately captures Normal talent and settles before an input at its exact extended recovery. At breakthrough 4, [Cicada Shell](evidence.md#cicada-shell-eligibility) adds 0.80 general damage to captured EntryAttack hits. Live Eyes adds 0.10 to both those hits and the finisher. A3 target Insight, A4/A5 own Break contributions, Broken-linked R6, and the separate two-stack Discord cap effect retain their source/target lifetimes. The Linko A2 permission cue cannot add a second token or bypass a charge/window; its redundant permission does not fabricate a new attack producer.

Shared Discord uses an explicit target fraction, fresh Scorch/Nova application pairs and original-capacity gauge loss; Scorch's ticker phase survives qualified refreshes. Failed overlap admission preserves Cycle, statuses, queued events and sequence.

Native source `swap[parry=true]` now binds that explicit success to an eligible
admitted entry. A live charge and a dispatchable Step/qualified Support are
required before switching; same-character, no-charge and unavailable entries
reject without spending or switching. The callback follows its actual canonical
command, before the next source input, rather than being prequeued at the same
timestamp ahead of admission. Source ranges and event indices retain that parent.
Two continuing 30 s periods preserve two 120-energy Bursts, four charged entries,
eight finisher packets on two dummies and a final empty charge pool. Qualified
Support consumes one charge and retains 1.667260 s real recovery, including when
only the aimed second dummy survives. Serialized native replay matches, with no
incoming-damage or Critical Dodge success inferred. Fixed scenario parries use
the typed `At` request variant; these are checked scenario assumptions, not game
observations of automatic counters.

### Native source combo and Displaced Edge windows

The [continuing input script](../../../../examples/daffodil-input-windows.nte)
executes two held-combo replacements, two paid suspended Normals and two
paid suspensions canceled by Jump. Ordinary source projection includes the
existing held/suspended model even when no held input appears. No new timing
constants or synthetic attacks enter the source compiler.

`window=hold` shares the native Normal Jump predicate; stage 2 yields at 1164546 µs
in the checked connected opening, and held replacement removes only its
unreached Melee2_1. Front Dodge at that same gate preserves the parent montage:
Melee2_1 arrives at 2363006 µs and Normal3 can begin at 2732900 µs. Jump 82544 µs
after the Dodge removes the pending parent packet and its remaining suspension;
the following Normal1 connects at 1432398 µs. The shared paid stamina account
persists across both periods. Explicit gaps beyond2 s use normal native chain
expiry rather than resetting resources, buffs or pending effects.

`simulation/tests/source_daffodil_controls.rs` checks those independent native
numbers, AoE packet counts/lineage, unchanged observation results, two
notify-started Skill cooldowns, saved source roundtrips and complete native
replay. A default `window=dash` is the Front gate; a following Back Dodge must
still satisfy its own later admission window.
