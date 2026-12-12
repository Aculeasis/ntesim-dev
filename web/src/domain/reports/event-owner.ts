import type { TraceEvent, HitReceipt } from '../contracts/report';

export function resolveOwnerSlot(ev: TraceEvent, hit?: HitReceipt): number | undefined {
  if (ev.event_kind === 'switch_actor') return ev.active_actor;
  return (
    ev.energy_change?.recipient_actor_index ??
    hit?.actor_index ??
    ev.from_actor ??
    ev.to_actor ??
    ev.energy_fanout?.source_actor_index
  );
}
