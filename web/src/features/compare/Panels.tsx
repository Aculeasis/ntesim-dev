import { msg, tr } from '../../domain/locale';
import { useState } from 'react';
import { format } from '../../components/ui/format';
import { display } from '../../domain/localization';
import {
  contributions,
  type Snapshot,
  type CharacterMetric,
  type Measurement,
} from '../../domain/reports/comparison';
import { sourceLabel, resolveAbilityTitle } from '../../domain/reports/source-label';
import { Segment, sourceModes } from '../../components/ui/Segment';
import { Avatar, Badge, Glyph, signed, percent, tone } from './parts';

type Pair = { a: Snapshot; b: Snapshot };
const metrics = {
  dps: [msg('Damage per second'), 'chart'],
  damage: [msg('Total damage'), 'target'],
  hits: [msg('Damage instances'), 'bolt'],
  duration: [msg('Time to victory'), 'clock'],
} as const;
export function Metrics({ a, b }: Pair) {
  const keys: Measurement[] = ['dps', 'damage', a.summary.victory ? 'duration' : 'hits'];
  return (
    <div className="grid three overview-stats">
      {keys.map((key) => {
        const av = a.means[key],
          bv = b.means[key],
          delta = bv - av;
        const [label, icon] = metrics[key];
        const unit = key === 'duration' ? 's' : '',
          digits = unit ? 3 : key === 'hits' ? 1 : key === 'dps' ? 2 : 0;
        return (
          <section className="panel" key={key}>
            <div className="between row">
              <h3>{tr(label)}</h3>
              <Glyph name={icon} size={18} />
            </div>
            <div className="main-value">
              {signed(delta, digits)}
              {unit} <span className={tone(unit ? -delta : delta)}>{percent(av, bv)}</span>
            </div>
            <div className="subtitle">
              <Badge side="A" />
              {format(av, digits)}
              {unit}
              <Glyph name="arrow" size={14} />
              <Badge side="B" />
              {format(bv, digits)}
              {unit}
            </div>
          </section>
        );
      })}
    </div>
  );
}
function Bar({ delta, scale }: { delta: number; scale: number }) {
  return (
    <span className={'impact ' + tone(delta)}>
      {!!delta && (
        <i
          style={{
            width: (50 * Math.abs(delta)) / scale + '%',
            left: delta > 0 ? '50%' : undefined,
            right: delta < 0 ? '50%' : undefined,
          }}
        />
      )}
    </span>
  );
}
const modes = { dps: 'DPS', hits: msg('Hits'), field: msg('Field time') };
export function Characters({ a, b }: Pair) {
  const [metric, set] = useState<CharacterMetric>('dps');
  const rows = a.actors
    .map((x) => ({ ...x, delta: b.actors[x.slot][metric] - x[metric] }))
    .sort((x, y) => Math.abs(y.delta) - Math.abs(x.delta));
  const scale = Math.max(...rows.map((x) => Math.abs(x.delta)));
  const unit = metric === 'field' ? 's' : '',
    digits = unit ? 2 : metric === 'hits' ? 1 : 0;
  const total =
    metric === 'field'
      ? rows.reduce((s, row) => s + row.delta, 0)
      : b.means[metric] - a.means[metric];
  return (
    <section className="panel">
      <div className="panel-top">
        <h2>
          {tr(modes[metric])}
          {' ' + tr('change by character')}
        </h2>
        <Segment<CharacterMetric>
          label={tr('Character metric')}
          options={modes}
          selected={metric}
          onChange={set}
        />
      </div>
      <div className="impact-list">
        {rows.map((x) => (
          <div
            className="impact-line"
            key={x.slot}
            title={tr(
              'A {0}{1} → B {2}{3}',
              format(x[metric], 3),
              unit,
              format(b.actors[x.slot][metric], 3),
              unit,
            )}
          >
            <Avatar id={x.character} />
            <b>{display.character(x.character)}</b>
            <Bar delta={x.delta} scale={scale} />
            <span className={tone(x.delta)}>
              {signed(x.delta, digits)}
              {unit}
            </span>
          </div>
        ))}
      </div>
      <div className="between row total">
        <b>
          {tr('Team') + ' '}
          {metric === 'dps' ? 'DPS' : tr(modes[metric]).toLowerCase()}
        </b>
        <span className={tone(total)}>
          {signed(total, metric === 'dps' ? 2 : digits)}
          {unit}
        </span>
      </div>
    </section>
  );
}
export function Sources({ a, b }: Pair) {
  const [mode, set] = useState<'full' | 'comp'>('comp');
  const [slot, filter] = useState('');
  const rows = contributions(a, b, mode === 'comp').filter((x) => !slot || String(x.slot) === slot);
  const scale = rows.length ? Math.abs(rows[0].b - rows[0].a) : 0;
  return (
    <section className="panel">
      <div className="panel-top">
        <h2>{tr('Damage sources')}</h2>
        <div className="row">
          <select
            className="btn ghost"
            aria-label={tr('Filter by character')}
            value={slot}
            onChange={(e) => filter(e.target.value)}
          >
            <option value="">{tr('All characters')}</option>
            {a.actors.map((x) => (
              <option key={x.slot} value={x.slot}>
                {display.character(x.character)}
              </option>
            ))}
          </select>
          <Segment<'full' | 'comp'>
            label={tr('Source damage view mode')}
            options={sourceModes}
            selected={mode}
            onChange={set}
          />
        </div>
      </div>
      {rows.length ? (
        <div className="table-wrap">
          <table className="grid-table">
            <thead>
              <tr>
                <th>{tr('Source')}</th>
                <th>
                  <Badge side="A" />
                  {' DPS'}
                </th>
                <th>
                  <Badge side="B" />
                  {' DPS'}
                </th>
                <th>{tr('Δ DPS')}</th>
                <th>Δ %</th>
                <th className="bar-th">{tr('Impact')}</th>
              </tr>
            </thead>
            <tbody>
              {rows.map((row) => {
                const id = a.summary.team[row.slot],
                  delta = row.b - row.a;
                return (
                  <tr key={row.key}>
                    <td>
                      <span className="label">
                        <Avatar id={id} />
                        <b>{display.character(id)}</b>
                        <span className="muted">
                          /{' '}
                          {mode === 'comp' ? resolveAbilityTitle(row.ability_id) : sourceLabel(row)}
                        </span>
                      </span>
                    </td>
                    <td>{format(row.a)}</td>
                    <td>{format(row.b)}</td>
                    <td className={tone(delta)}>{signed(delta)}</td>
                    <td className={tone(delta)}>{percent(row.a, row.b)}</td>
                    <td>
                      <Bar delta={delta} scale={scale} />
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>
      ) : (
        <p>{tr('No damage sources for this selection.')}</p>
      )}
    </section>
  );
}
