# Energy settlement and carry

[Packet and gauge rules](energy-and-gauges.md) determine eligibility and amounts. This page covers spending, recipient settlement and conservation.

## Costs and recipients

An admitted action pays its typed costs once, before its packets/callbacks. Cost failure is atomic and cannot create a grant, cooldown or compensating refund. Ordinary per-packet sources use the owner's declared recipient split and delivery-time eligibility; delayed/off-field source ownership is retained. Direct packet eligibility belongs to each character. For example, [Chaos](../characters/chaos/action-damage.md) receives Onslaught through a qualified Support switch. A direct packet energy grant does not authorize an explicit QTE input.

## Efficiency, carry and overflow

For sources using efficiency/carry, exact grant fractions are scaled by each recipient's own Charge Efficiency and accumulated with that recipient's fractional carry. Whole units settle to its capped pool; the remaining fraction remains carry. Flat restoration and explicit fills retain their owner's separate policy and must not acquire an efficiency multiplier by analogy. Overflow is recorded separately from retained energy; full pools do not invent additional capacity.

```text
headroom = capacity - current
retained = min(gross_whole_units, headroom)
overflow = gross_whole_units - retained
initial + gross_grants = current + total_spent + total_overflow
```

For each recipient, reconcile the whole grant and new carry against `charge_basis × efficiency + prior carry`. Ordinary and eligible direct hits retain `hit_basis` as the unscaled basis. Their event kinds can differ under the same owner source. See the [receipt fields](../../../openspec/specs/combat-execution/reference.md#execution-and-checked-arithmetic) for grant distribution and omitted values.

## Pauses and Time Stop

Passive energy, stamina and custom-resource recovery use paused world time. During active Hotori Time Stop, the [Charge reaction](cycles-and-break.md#remora-and-charge) grants no energy, creates no carry and starts no grant cooldown. Nothing accrues for release. Eligible ordinary hits and direct packets still distribute energy at delivery under their own recipient rules. These are explicit shared timer-policy assumptions; they do not establish native timer bodies. See [clock composition](clocks-and-action-timing.md).

The [historical packet review](../../../reviews/q10-energy-ledger/direct-packet-energy-owners.json) records the inputs checked at the time. A table scalar alone establishes neither dispatch nor recipient policy.
