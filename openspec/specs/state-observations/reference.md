# Causal state observations

Use [observations](spec.md) to inspect a synthetic rotation at a specific point in causal order.

Synthetic `observe_state` effects with an explicit `label` capture current
state at their effect execution. Labels must be nonblank and at most 128 UTF-8
bytes; repeated labels are allowed for cycle boundaries. Selected observations
are validated before simulation, including actor leaf effects. The observation
version is `synthetic-state-observation-v1`.

The effect creates no hit, resource transition, action admission, RNG draw or
clock-rate change. It is an ordinary scheduled command/effect (or actor leaf),
with stable event/cause IDs, source command/iteration mapping and optional actor
origin. Inserting observations changes trace IDs and pending counts; it preserves
the relative ordering of existing combat transitions. No implicit action wait,
flush, queue priority or boundary synchronization is added.

## Snapshot contents and timing

`changes.observation` contains label/version, real time, every clock's integer
local time, fractional phase and rate, current pending-event count, target HP/
capacity/shields/order, pool values/capacities and actor gates/actions/readiness.
Configured streams add the current RNG audit state; with no streams `rng` is
omitted. All maps serialize in deterministic sorted order. Snapshots contain
only current state, never future rolls or simulated lookahead.

`clock_readings()` exposes the scheduler's retained fraction as
`phase_millionths`, with denominator 1,000,000 and range 0..999,999. Together
with `local_time_us`, this preserves its exact fixed-point phase. `rate_ppm`
is the current declared rate; zero identifies a paused clock. Overflow of the
integer reading fails without truncation or mutation. No FPS or game animation
binding is inferred.

Pending count is taken after the observation event was popped, and includes
all remaining commands/effects/hits, including future cycle commands. There
is no promise that earlier same-timestamp commands have completed all causal
children: global event IDs still govern ties. An actor leaf observation after
a random damage leaf can see the spent cost/consumed roll before its delayed
hit lands. Wait explicitly to observe a desired settled boundary.

Snapshots are audit records, not a complete scheduler checkpoint or restoration
interface: pending task contents and delivered/canceled ID sets are not embedded.
They do not alone certify periodic execution or infinite sustainability. The
engine also does not reset HP, resources, cooldowns or RNG at observations.

## Continuous-cycle example

The [fixture](../../../examples/synthetic-cycles.json) and [rotation](../../../examples/synthetic-cycles.nte) observe local times 0, 10, 20 and 30 µs. Actions at 1, 11 and 21 µs schedule hits two local microseconds later.

| Local time (µs) | Target HP | Energy | RNG draws | Skill ready (µs) |
| ---: | ---: | ---: | ---: | ---: |
| 0 | 200 | 3 | 0 | — |
| 10 | 175 | 2 | 1 | 11 |
| 20 | 150 | 1 | 2 | 21 |
| 30 | 140 | 0 | 3 | 31 |

A fourth invocation fails for lack of energy. The [cycle checker](../cycle-evaluation/reference.md) evaluates resource floors, relations, intervals and counts at these boundaries.
