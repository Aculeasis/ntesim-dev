# Historical team selection experiments

These observations explain earlier preset choices. Engine and source revisions have changed. Use the [current profile](../../presets/studio/teams.md) for new comparisons. The original receipts were local.

## Pilot comparisons

Pilot comparisons used the same first 25 seeds, builds and target. Support-refresh
intervals (12/15 versus 20 seconds, or 16 versus 20 for the mandatory Blossom
team), measured after the support pass, screen longer personal-damage windows
against more frequent buff setup. For Blackbird, interval/finisher-threshold
changes produced identical outcomes in the pilot; the useful alternative was
an ordinary Skill before the first handoff and before transformation. That
enabled earlier reaction spending and was retained in all three rosters. These
screens are not proof of a global optimum or statistical significance.
Additional retained comparisons cover the mandatory Daffodill BI versus direct
build, Hotori's paid recording window, Nanally's Underboss held attack and
reaction-routing order. The final 1,000-seed runs used the selected sources on the engine at the time. Diagnostic samples confirmed the reactions.

Exe's paired 25-seed pilot varied when Blackbird finished her form and who
received Exe's full Cycle. The highest comparable mean came from
handing Cycle to Sakiri and moving Blackbird's finisher after Exe's field window.

For Shinku's non-limited support team, single-seed screens varied the Remora
and Blossom owners, the fourth slot, reaction order, support and Burst timing,
and gear. The selected rotation and gear led the 25-seed and 128-seed reruns.
A separate one-node screen and 42-seed rerun selected node `[2]` for both Hathor
and Jiuyuan. Hathor's modeled 12-second Remora and Jiuyuan's Buds keep Charge
active during Shinku's field time.

## Historical Zankou Insight measurements

The earlier owner audit found a missing ordinary Sakiri Burst carrier: it grants
30% of her source base ATK to other living teammates for twenty seconds. A4
adds a separate 30% carrier. The preset keeps one selected node, replacing
`[6]` with `[4]`; Daffodill stays exactly `[3,4,5]`.

These receipts predate `relative-combat-v1` / `paused-world-v1`. Their DPS and
absolute packet times are historical, not current rankings.

Matched native trials over seeds 42–49 on that engine gave 18496.03 mean
DPS for the new rotation versus 15546.86 for the old rotation. On the new
rotation, Sakiri `[]` and `[6]` each gave 18191.29; `[4]` added 304.74 DPS
(1.68%). This tap-Skill rotation does not invoke A6's multi-target Eating Mode;
the six-node resonance bonus is separate from selecting node6 alone. These are
an eight-seed comparison, not a required uplift or an optimum.
At seed 42, source base ATK 1094 grants 328.2 ATK per carrier to Zankou, Iroi and
Daffodill, excluding Sakiri. Two twenty-second windows cover 40 of 120 seconds;
direct and ATK-scaled periodic damage change, while Break damage is unchanged.
The first ten-stack Vile Ash tick lands at 45.463464s. Two paid Phantom Step
returns and one unsealed Black Tome activation execute without a parry success.
Exact sources, engine identities, complete paired receipts and damage-channel
calculations were retained in `cache/complete-zankou/`. That historical source
completed 1,000 trials at 120 absolute seconds with 18,722.78 mean DPS.
