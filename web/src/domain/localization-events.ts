import { locale, tr } from './locale';
import type { ExactFraction } from './contracts/ratio';
import type { ActorState, HitReceipt, TraceEvent, TraceEventPayload } from './contracts/report';
import { energySourceDetails } from './reports/energy-sources';
import { resourceLabel } from './reports/resource-label';
import { resolveOwnerSlot } from './reports/event-owner';
import { fraction, RATIONAL_PATTERN } from './reports/statistics';

export interface EventLocalizationContext {
  hasMessage(key: string): boolean;
  text(key: string, values?: Record<string, string | number>): string;
  character(id: unknown): string;
  skill(id: string): string;
  actor(slot: string | number, states?: Pick<ActorState, 'slot' | 'character_id'>[]): string;
}

type ActorStates = Pick<ActorState, 'slot' | 'character_id'>[];

function formatScalar(value: ExactFraction | undefined) {
  if (!value) return '0';
  const slash = value.indexOf('/');
  if (slash > 0 && value.slice(slash + 1) === '1') return value.slice(0, slash);
  return formatNumber(fraction(value));
}

function formatNumber(value: number, maxDecimals = 3) {
  if (!Number.isFinite(value)) return String(value);
  return value.toLocaleString(locale, { useGrouping: false, maximumFractionDigits: maxDecimals });
}

function formatPercent(value: ExactFraction | undefined) {
  if (!value) return '0';
  return formatNumber(fraction(value) * 100, 3);
}

function formatSeconds(us: number) {
  return formatNumber(us / 1e6, 3);
}

function humanizeKind(kind: string) {
  if (!kind) return tr('Action');
  const spaced = kind.replaceAll('_', ' ');
  return tr(spaced[0].toUpperCase() + spaced.slice(1));
}

function resolveActorLabel(
  ctx: EventLocalizationContext,
  ev: TraceEvent,
  states: ActorStates,
  hit?: HitReceipt,
) {
  const owner = resolveOwnerSlot(ev, hit);
  if (owner !== undefined) return ctx.actor(owner, states);
  if (ev.event_kind === 'sakiri_atk_buff') return ctx.character('sakiri');
  if (
    ev.event_kind === 'iroi_skill_buff' ||
    ev.event_kind === 'iroi_a5_atk_buff' ||
    ev.event_kind === 'iroi_skill_heal' ||
    ev.event_kind === 'iroi_burst_heal'
  )
    return ctx.character('iroi');
  return ctx.text('global');
}

function resolveActionLabel(ctx: EventLocalizationContext, ev: TraceEvent) {
  if (ev.event_kind && ctx.hasMessage(ev.event_kind)) return ctx.text(ev.event_kind);
  if (ev.energy_fanout) {
    return tr(energySourceDetails(ev.energy_fanout.source, ev.event_kind).label);
  }
  if (ev.energy_change && ev.energy_change.source !== 'ability_cost') {
    return tr(energySourceDetails(ev.energy_change.source, ev.event_kind).label);
  }
  return humanizeKind(ev.event_kind);
}

function grainSummary(kind: string, data: TraceEventPayload, parts: string[]) {
  // The press captures a return. A later market quote can differ by settlement.
  if (data.price_index !== undefined) parts.push(tr('Price {0}', data.price_index + 1));
  if (data.price_pct !== undefined) {
    const price = (data.price_pct > 0 ? '+' : '') + formatNumber(data.price_pct);
    parts.push(
      kind === 'chiz_market_settlement'
        ? tr('Captured return {0}%', price)
        : tr('Return {0}%', price),
    );
  }
  if (kind === 'chiz_market_settlement') {
    if (data.exact_amount) parts.push(tr('Coin1 base {0}', formatScalar(data.exact_amount)));
    if (data.first_crit) parts.push(tr('Guaranteed CRIT on hit'));
  } else if (kind === 'chiz_press_settlement' && data.exact_raw) {
    parts.push(tr('Coin1 base {0}', formatScalar(data.exact_raw)));
  } else if (kind === 'chiz_surplus_interest') {
    if (data.wide_basis) parts.push(tr('Balance {0} Grain', formatScalar(data.wide_basis)));
    if (data.wide_amount) parts.push(tr('Gross interest {0}', formatScalar(data.wide_amount)));
    if (data.wide_overflow) parts.push(tr('Overflow {0}', formatScalar(data.wide_overflow)));
  } else if (kind === 'chiz_held_loop_spend' || kind === 'chiz_held_terminal_spend') {
    if (data.wide_amount) parts.push(tr('Spent {0} Grain', formatScalar(data.wide_amount)));
    if (data.exact_raw) parts.push(tr('Coin2 base {0}', formatScalar(data.exact_raw)));
  }
}

function pushPayloadSummary(
  ctx: EventLocalizationContext,
  kind: string,
  data: TraceEventPayload,
  states: ActorStates,
  parts: string[],
) {
  if (data.ability_id) parts.push(ctx.skill(data.ability_id));
  if (data.damage_effect_id) parts.push(data.damage_effect_id);
  if (data.utility_id) parts.push(data.utility_id);
  if (data.buff_id) parts.push(data.buff_id);
  if (data.shield_id) parts.push(data.shield_id);
  if (data.reaction) parts.push(humanizeKind(data.reaction));
  if (data.element) parts.push(data.element);
  if (data.input) parts.push(data.input);
  if (data.reason) {
    const grant = kind === 'shinku_fading_reason_grant' && RATIONAL_PATTERN.test(data.reason);
    parts.push(grant ? tr('Fading Reason +') + formatScalar(data.reason) : data.reason);
  }
  if (data.cause) parts.push(data.cause);
  if (data.condition) parts.push(`${data.condition}${data.outcome ? `=${data.outcome}` : ''}`);
  else if (data.outcome) parts.push(data.outcome);
  if (data.mark) parts.push(tr('mark {0}', data.mark));
  if (data.action) parts.push(data.action);
  if (data.dummy_event) {
    parts.push(tr('{0} on target {1}', data.dummy_event.kind, data.dummy_event.target_index + 1));
  } else if (data.target_index !== undefined) {
    parts.push(tr('target {0}', data.target_index + 1));
  }
  if (data.to_target_index !== undefined) parts.push(tr('to target {0}', data.to_target_index + 1));
  if (data.next_target_index !== undefined)
    parts.push(tr('next target {0}', data.next_target_index + 1));
  if (data.stacks !== undefined) {
    parts.push(
      data.max_stacks !== undefined
        ? tr('stacks {0} of {1}', data.stacks, data.max_stacks)
        : tr('stacks {0}', data.stacks),
    );
  }
  if (data.level !== undefined) parts.push(tr('level {0}', data.level));
  if (data.count !== undefined) {
    parts.push(
      kind === 'chiz_market_entry'
        ? tr('{0} random draws', data.count)
        : tr('count {0}', data.count),
    );
  }
  if (data.consumed !== undefined) parts.push(tr('consumed {0}', data.consumed));
  if (data.remaining !== undefined) parts.push(tr('remaining {0}', data.remaining));
  if (data.duration_us !== undefined)
    parts.push(tr('duration {0}s', formatSeconds(data.duration_us)));
  if (data.delay_us !== undefined) parts.push(tr('delay {0}s', formatSeconds(data.delay_us)));
  if (data.gross !== undefined) parts.push(tr('gross {0}', data.gross));
  if (data.applied !== undefined) parts.push(tr('applied {0}', data.applied));
  if (data.overflow !== undefined) parts.push(tr('overflow {0}', data.overflow));
  if (data.amount !== undefined) parts.push(tr('amount {0}', data.amount));
  if (data.delivered_damage !== undefined) parts.push(tr('damage {0}', data.delivered_damage));
  if (data.absorbed_by_shields !== undefined && Number(data.absorbed_by_shields) > 0) {
    parts.push(tr('shield absorbed {0}', data.absorbed_by_shields));
  }
  if (data.hp_before !== undefined && data.hp_after !== undefined) {
    parts.push(tr('HP {0}->{1}', data.hp_before, data.hp_after));
  }
  if (data.atk_add) parts.push(tr('ATK +{0}', formatScalar(data.atk_add)));
  if (data.atk_percent) parts.push(tr('ATK +{0}%', formatPercent(data.atk_percent)));
  if (data.def_percent) parts.push(tr('DEF {0}%', formatPercent(data.def_percent)));
  if (data.def_ignore) parts.push(tr('DEF ignore +{0}%', formatPercent(data.def_ignore)));
  if (data.crit_rate_bonus) parts.push(tr('CRIT +{0}%', formatPercent(data.crit_rate_bonus)));
  if (data.crit_damage_bonus)
    parts.push(tr('CRIT DMG +{0}%', formatPercent(data.crit_damage_bonus)));
  if (data.damage_bonus) parts.push(tr('DMG +{0}%', formatPercent(data.damage_bonus)));
  if (data.mental_damage_bonus)
    parts.push(tr('Mental DMG +{0}%', formatPercent(data.mental_damage_bonus)));
  if (kind.startsWith('chiz_')) grainSummary(kind, data, parts);
  if (data.exact_amount && kind !== 'chiz_market_settlement')
    parts.push(tr('amount {0}', formatScalar(data.exact_amount)));
  if (data.exact_delta) parts.push(tr('delta {0}', formatScalar(data.exact_delta)));
  if (data.recipients?.length) {
    parts.push(tr('to {0}', data.recipients.map((slot) => ctx.actor(slot, states)).join(', ')));
  }
  if (data.resource_deposits) {
    for (const [key, deposit] of Object.entries(data.resource_deposits)) {
      parts.push(`${resourceLabel(key) ?? key} +${formatScalar(deposit.credited)}`);
    }
  }
}

function formatFallbackDetail(
  ctx: EventLocalizationContext,
  ev: TraceEvent,
  states: ActorStates,
  hit?: HitReceipt,
  hitAbilityId?: string,
  actionLabel?: string,
) {
  const parts: string[] = [];
  if (ev.from_actor !== undefined && ev.to_actor !== undefined && ev.from_actor !== ev.to_actor) {
    parts.push(`${ctx.actor(ev.from_actor, states)} → ${ctx.actor(ev.to_actor, states)}`);
  } else if (ev.to_actor !== undefined) {
    parts.push(ctx.actor(ev.to_actor, states));
  }
  if (hit) {
    parts.push(
      tr(
        '{0} on target {1} ({2})',
        ctx.skill(hitAbilityId ?? ''),
        hit.target_index + 1,
        hit.rounded_damage,
      ),
    );
  }
  if (ev.data) pushPayloadSummary(ctx, ev.event_kind, ev.data, states, parts);
  if (parts.length > 0) return parts.join(' · ');
  return actionLabel || humanizeKind(ev.event_kind);
}

export function formatTraceEvent(
  ctx: EventLocalizationContext,
  ev: TraceEvent,
  states: ActorStates = [],
  hit?: HitReceipt,
  hitAbilityId?: string,
) {
  const actor = resolveActorLabel(ctx, ev, states, hit);
  const action = resolveActionLabel(ctx, ev);
  const data = ev.data;
  const energy = ev.energy_change;
  const cast = energy?.source === 'ability_cost' ? energy : undefined;
  let detail: string;

  if (hit?.break_contribution) {
    detail = ctx.text('breakContributionDetail', { target: hit.target_index + 1 });
  } else if (cast) {
    detail = ctx.text('castDetail', {
      skill: ctx.skill(cast.ability_id),
      actor: ctx.actor(cast.recipient_actor_index, states),
      energy: cast.spent,
    });
  } else if (ev.event_kind === 'hit_damage' && hit) {
    detail = ctx.text('hitDetail', {
      skill: ctx.skill(hitAbilityId ?? ''),
      target: hit.target_index + 1,
      nonCrit: formatScalar(hit.non_crit_damage),
      crit: formatScalar(hit.crit_damage),
      stacks: data?.stacks ?? 0,
    });
  } else if (ev.event_kind === 'switch_actor') {
    detail = ctx.text('switchDetail', {
      from: ev.from_actor !== undefined ? ctx.actor(ev.from_actor, states) : ctx.text('global'),
      to: ctx.actor(ev.to_actor ?? ev.active_actor, states),
    });
  } else if (ev.event_kind === 'switch_actor_noop') {
    detail = ctx.text('switchNoopDetail', {
      actor: ctx.actor(ev.from_actor ?? ev.active_actor, states),
      reason: data?.reason ?? 'already_active',
    });
  } else if (ev.event_kind === 'blackbird_form_pause' && data?.duration_us !== undefined) {
    detail = tr(
      "{0}'s form timer pauses while off field. Remaining form time: {1}s.",
      actor,
      formatSeconds(data.duration_us),
    );
  } else if (
    ev.event_kind === 'sakiri_atk_buff' &&
    data?.atk_add &&
    data.duration_us !== undefined
  ) {
    detail = ctx.text('sakiriBuffDetail', {
      actor:
        ev.from_actor !== undefined ? ctx.actor(ev.from_actor, states) : ctx.character('sakiri'),
      atk: formatScalar(data.atk_add),
      duration: formatSeconds(data.duration_us),
    });
  } else if (
    ev.event_kind === 'iroi_skill_buff' &&
    data?.atk_add &&
    data.def_ignore &&
    data.duration_us !== undefined
  ) {
    detail = ctx.text('iroiBuffDetail', {
      actor: ev.from_actor !== undefined ? ctx.actor(ev.from_actor, states) : ctx.character('iroi'),
      atk: formatScalar(data.atk_add),
      ignore: formatPercent(data.def_ignore),
      duration: formatSeconds(data.duration_us),
    });
  } else if (
    ev.event_kind === 'iroi_a5_atk_buff' &&
    data?.atk_add &&
    data.duration_us !== undefined
  ) {
    detail = ctx.text('iroiA5BuffDetail', {
      actor: ev.from_actor !== undefined ? ctx.actor(ev.from_actor, states) : ctx.character('iroi'),
      atk: formatScalar(data.atk_add),
      duration: formatSeconds(data.duration_us),
    });
  } else if ((ev.event_kind === 'iroi_skill_heal' || ev.event_kind === 'iroi_burst_heal') && data) {
    const recipientSlot = ev.to_actor ?? ev.active_actor;
    const mode =
      data.input === 'burst' || ev.event_kind === 'iroi_burst_heal' ? tr('Burst') : tr('Skill');
    detail = ctx.text('iroiHealDetail', {
      actor: ev.from_actor !== undefined ? ctx.actor(ev.from_actor, states) : ctx.character('iroi'),
      action: mode,
      recipient: ctx.actor(recipientSlot, states),
      atk: formatScalar(data.exact_raw),
      ratio: formatScalar(data.atk_ratio),
      gross: data.gross ?? 0,
      applied: data.applied ?? 0,
      overflow: data.overflow ?? 0,
      before: data.hp_before ?? 0,
      after: data.hp_after ?? 0,
    });
  } else if (
    (ev.event_kind === 'fireflies_crit_stack' || ev.event_kind === 'fireflies_stack_refreshed') &&
    data
  ) {
    detail = ctx.text('firefliesDetail', {
      actor: ev.to_actor !== undefined ? ctx.actor(ev.to_actor, states) : actor,
      stacks: data.stacks ?? 0,
    });
  } else if (ev.event_kind === 'fireflies_stack_expired' && data?.stacks !== undefined) {
    detail = ctx.text('firefliesExpiredDetail', { stacks: data.stacks });
  } else if (ev.event_kind === 'actor_shield_expired' && data?.count !== undefined) {
    detail = ctx.text('shieldExpiredDetail', { count: data.count });
  } else if (
    ev.event_kind === 'max_hp_stack_expired' &&
    data?.hp_max_before !== undefined &&
    data.hp_max !== undefined
  ) {
    detail = ctx.text('maxHpExpiredDetail', {
      actor: ev.to_actor !== undefined ? ctx.actor(ev.to_actor, states) : actor,
      before: data.hp_max_before,
      after: data.hp_max,
    });
  } else if (ev.energy_fanout) {
    const fanout = ev.energy_fanout;
    const recipients = fanout.recipients
      .map((r) =>
        ctx.text('energyFanoutRecipient', {
          actor: ctx.actor(r.recipient_actor_index, states),
          amount: r.gross,
          distribution: r.distribution ? formatScalar(r.distribution) : '1',
          energy: r.energy_after,
          overflow: r.overflow,
          carryBefore: formatScalar(r.charge_remainder_before),
          carryAfter: formatScalar(r.charge_remainder_after),
        }),
      )
      .join('; ');
    detail = ctx.text('energyFanoutDetail', {
      source: tr(energySourceDetails(fanout.source, ev.event_kind).label),
      base: fanout.base ? formatScalar(fanout.base) : 'flat',
      actor: ctx.actor(fanout.source_actor_index, states),
      recipients,
    });
  } else if (
    energy?.source === 'reaction_charge' &&
    data?.exact_before &&
    data.exact_after &&
    data.exact_delta &&
    data.exact_overflow
  ) {
    const amount = (value: ExactFraction) => formatNumber(fraction(value), 6);
    detail = [
      ctx.actor(energy.source_actor_index, states) + ' → ' + actor,
      tr('gross {0}', energy.gross),
      amount(data.exact_before) +
        ' → ' +
        amount(data.exact_after) +
        ' (+' +
        amount(data.exact_delta) +
        ')',
      amount(data.exact_overflow) + ' ' + tr('overflow'),
    ].join(' · ');
  } else if (energy && energy.source !== 'ability_cost') {
    detail = ctx.text('energyDetail', {
      source: tr(energySourceDetails(energy.source, ev.event_kind).label),
      amount: energy.gross,
      actor: ctx.actor(energy.recipient_actor_index, states),
      energy: energy.energy_after,
      overflow: energy.overflow,
      basis:
        energy.charge_basis || energy.hit_basis
          ? formatScalar(energy.charge_basis ?? energy.hit_basis?.base)
          : 'flat',
      carryBefore: formatScalar(energy.charge_remainder_before),
      carryAfter: formatScalar(energy.charge_remainder_after),
    });
  } else if (energy?.source === 'ability_cost') {
    detail = ctx.text('energySpendDetail', {
      ability: ctx.skill(energy.ability_id),
      spent: energy.spent,
      energy: energy.energy_after,
      carry: formatScalar(energy.charge_remainder_after),
    });
  } else {
    detail = formatFallbackDetail(ctx, ev, states, hit, hitAbilityId, action);
  }

  return { actor, detail, action };
}
