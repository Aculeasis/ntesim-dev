import { plural, fixed, tr } from '../../domain/locale';
import { useState, type CSSProperties, type ReactNode } from 'react';
import type { Playback } from './usePlayback';
import { ReplayPanel } from './ReplayPanel';
import { CombatStats, Stat } from './CombatStats';
import { Panel } from '../../components/ui/Panel';
import { Artwork, Icon } from '../../components/ui/Artwork';
import { format, palette } from '../../components/ui/format';
import { CATALOG } from '../../domain/catalog';
import { display } from '../../domain/localization';
import { resistanceChannels } from '../../domain/elements';
import { fraction } from '../../domain/reports/statistics';
import {
  activeTimers,
  byExpiry,
  shieldRemaining,
  countdownSeconds,
  effects,
  readable,
  resources,
  seconds,
  type Snapshot,
} from './inspection';

function Meter({ value, max, kind }: { value: number; max: number; kind: string }) {
  return (
    <span
      className={'state-meter ' + kind}
      title={format(value) + ' ' + tr('of') + ' ' + format(max)}
    >
      {format(value)}
      <span>
        <i style={{ width: (max ? Math.min(value / max, 1) * 100 : 0) + '%' }} />
      </span>
    </span>
  );
}

function Details({
  playback,
  state,
  selected,
}: {
  playback: Playback;
  state: Snapshot;
  selected: number;
}) {
  const { model } = playback;
  const n = state.native;
  const target = selected >= n.actors.length;
  const slot = target ? selected - n.actors.length : selected;
  const { active, expired, parts } = effects(model, state, slot, target);
  let title: string, stats: ReactNode;
  if (target) {
    const t = n.targets[slot],
      input = model.request.targets.find((t) => t.target_index === slot)!;
    title = tr('Target') + ' ' + (slot + 1);
    stats = (
      <>
        {input.level !== undefined && <Stat name={tr('Level')} value={input.level} />}
        <Stat name={tr('DEF')} value={t.defense} />
        {t.attack && <Stat name={tr('ATK')} value={fraction(t.attack)} />}
        {resistanceChannels.map(([id, label]) => (
          <Stat
            key={id}
            name={tr(label) + ' ' + tr('base RES')}
            value={fraction(input.elemental_resistances?.[id] ?? input.resistance)}
            rate
          />
        ))}
      </>
    );
  } else {
    const a = n.actors[slot];
    title = display.character(a.character_id);
    stats = (
      <CombatStats actor={model.request.actors[slot]} live={n.inspection[slot]} parts={parts} />
    );
    for (const shield of a.active_shields ?? []) {
      const left = shieldRemaining(shield, model, state);
      if (left > 0)
        active.push({
          id: -active.length - 1,
          label: readable(shield.id.replace(/:\d+$/, '')),
          bonuses:
            format(shield.remaining_hp) +
            ' ' +
            tr('of') +
            ' ' +
            format(shield.max_hp) +
            ' ' +
            tr('shield HP'),
          remainingUs: left,
        });
    }
  }
  const timers = target ? [] : activeTimers(model, state, slot);
  active.sort(byExpiry);
  return (
    <aside className="replay-inspector" aria-label={tr('State details')}>
      <h3>
        {title} · {target ? tr('Target stats') : tr('Combat stats')}
        {!target && expired && (
          <span className="chart-note">
            {' '}
            {tr('· Recorded at') + ' '}
            {fixed(playback.displayTime(n.time_us) / 1e6, 3)}
            {tr('s')}
          </span>
        )}
      </h3>
      <div className="state-stats">{stats}</div>
      <h3>{tr('Active effects')}</h3>
      {active.length ? (
        active.map((e) => (
          <div className="state-effect" key={e.id}>
            <span>
              {e.label}
              {e.bonuses && <small>{e.bonuses}</small>}
            </span>
            <time>{countdownSeconds(e.remainingUs)}</time>
          </div>
        ))
      ) : (
        <span className="chart-note">{tr('No active effects')}</span>
      )}
      {!!timers.length && (
        <>
          <h3>{tr('Cooldowns and timers')}</h3>
          {timers.map((t) => (
            <div className="state-effect" key={t.key}>
              <span>{readable(t.key)}</span>
              <time>{countdownSeconds(t.remainingUs)}</time>
            </div>
          ))}
        </>
      )}
    </aside>
  );
}

export function StatePanel({ playback: p }: { playback: Playback }) {
  const [choice, select] = useState<number | null>(null),
    [open, setOpen] = useState(true);
  return (
    <ReplayPanel id="state">
      <StateContents playback={p} choice={choice} open={open} select={select} setOpen={setOpen} />
    </ReplayPanel>
  );
}

function StateContents({
  playback: p,
  choice,
  open,
  select,
  setOpen,
}: {
  playback: Playback;
  choice: number | null;
  open: boolean;
  select: (slot: number | null) => void;
  setOpen: (open: boolean) => void;
}) {
  const { last } = p.state;
  const s = p.model.inspectedState(p.state.snapshot),
    n = s.native;
  const selected = choice ?? s.active;
  const recovery = activeTimers(p.model, s, null).find((timer) => timer.key === 'stamina_recovery');
  const rowProps = (slot: number) => ({
    'data-selected': open && selected === slot,
    'aria-pressed': choice === slot,
    title: choice === slot ? tr('Unpin and follow the active character') : tr('Pin details'),
    onClick: () => {
      select(choice === slot ? null : slot);
      setOpen(true);
    },
  });
  return (
    <Panel
      title={tr('Combat state')}
      className="combat-state"
      titleControl={
        <span className="chart-note">
          {p.timeLabel} {fixed(p.displayTime(s.time) / 1e6, 3)}
          {tr('s')}
          <span aria-live="polite">
            {last ? ` · ${last.actor} · ${last.action}` : ' ' + tr('· Initial state')}
          </span>
          {n.stamina && ' ' + tr('· Stamina') + ' ' + format(fraction(n.stamina.current), 2)}
          {recovery && ' ' + tr('· Recovery in') + ' ' + countdownSeconds(recovery.remainingUs)}
        </span>
      }
      controls={
        <button aria-expanded={open} onClick={() => setOpen(!open)}>
          {open ? tr('Hide') : tr('Show')}
          {' ' + tr('details')}
        </button>
      }
    >
      <div className={open ? 'inspection-grid' : ''}>
        <div role="group" aria-label={tr('Recorded actor states')}>
          <div className="state-row state-labels">
            <span>{tr('Character')}</span>
            <span>{tr('HP')}</span>
            <span>{tr('Energy')}</span>
            <span>{tr('Cycle')}</span>
            <span>{tr('Resources')}</span>
          </div>
          {n.actors.map((a) => {
            const cycle = s.actors[a.slot].cycle;
            const balances = resources(a, n.inspection[a.slot].counters);
            const character = CATALOG.characters.find((c) => c.id === a.character_id);
            return (
              <button
                key={a.slot}
                className="state-row"
                style={{ '--actor': palette[a.slot % 4] } as CSSProperties}
                {...rowProps(a.slot)}
              >
                <span className="state-who">
                  <Artwork category="characters" id={character?.slug} alt="" />
                  {display.character(a.character_id)}
                </span>
                <span>
                  <Meter value={a.hp} max={a.hp_max} kind="hp" />
                  {a.active_shields?.map(
                    (shield) =>
                      shieldRemaining(shield, p.model, s) > 0 && (
                        <span key={shield.id} className="state-shield">
                          <Icon name="def" />
                          {format(shield.remaining_hp)}
                        </span>
                      ),
                  )}
                </span>
                <Meter value={a.energy} max={a.energy_capacity} kind="energy" />
                {cycle ? (
                  <Meter value={cycle.current} max={cycle.capacity} kind="cycle" />
                ) : (
                  <span>—</span>
                )}
                <span className="state-resources" data-empty={!balances.length}>
                  {balances.length
                    ? balances.map(([label, value]) => (
                        <span key={label}>
                          {label} <b>{value}</b>
                        </span>
                      ))
                    : '—'}
                </span>
              </button>
            );
          })}
          {n.targets.map((t) => {
            const i = t.target_index,
              slot = i + n.actors.length,
              b = t.break_state;
            const broken = b?.broken_until_us
              ? p.model.clocks.projectedRemaining(
                  { kind: 'world' },
                  b.broken_until_us,
                  n.time_us,
                  s.time,
                )
              : 0;
            const statuses = effects(p.model, s, i, true).active;
            return (
              <button key={i} className="state-row state-target" {...rowProps(slot)}>
                <span className="state-who">
                  <Icon name="targets" />
                  {tr('Target') + ' '}
                  {i + 1}
                </span>
                <Meter value={t.hp_current} max={t.hp_max} kind="hp" />
                <span>
                  {b
                    ? broken > 0
                      ? tr('Broken ·') + ' ' + seconds(broken)
                      : tr('Break') +
                        ' ' +
                        format(fraction(b.gauge), 2) +
                        ' ' +
                        tr('of') +
                        ' ' +
                        format(fraction(b.capacity), 2)
                    : tr('DEF') + ' ' + format(t.defense)}
                </span>
                <span className="state-resources">
                  {statuses.length === 1
                    ? statuses[0].label + ' · ' + seconds(statuses[0].remainingUs)
                    : statuses.length
                      ? statuses.length + ' ' + plural(statuses.length, 'effect', 'effects')
                      : '—'}
                </span>
              </button>
            );
          })}
        </div>
        {open && <Details playback={p} state={s} selected={selected} />}
      </div>
    </Panel>
  );
}
