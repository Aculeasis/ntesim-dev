import { plural, msg, tr, locale } from '../../domain/locale';
import { useState } from 'react';
import { format } from '../../components/ui/format';
import type { Snapshot } from '../../domain/reports/comparison';
import { Segment } from '../../components/ui/Segment';
import { signed } from './parts';

type Metric = 'dps' | 'damage';
const labels = { dps: 'DPS', damage: msg('Damage') };

// Keep a bin boundary at zero so one bar never mixes opposite outcomes.
function binsFor(values: number[]) {
  let low = 0,
    high = 0,
    negative = 0,
    positive = 0;
  for (const n of values) {
    if (n < 0) negative++;
    if (n > 0) positive++;
    low = Math.min(low, n);
    high = Math.max(high, n);
  }
  const step = (high - low) / 30 || 1;
  const left = Math.max(2, Math.ceil(-low / step));
  const right = Math.max(2, Math.ceil(high / step));
  // Only reserve a neutral column when there are actual ties.
  const ties = values.length - positive - negative;
  const firstPositive = left + Number(ties > 0);
  const counts = Array<number>(firstPositive + right).fill(0);
  if (ties) counts[left] = ties;
  for (const n of values) {
    if (n < 0) counts[left - Math.ceil(-n / step)]++;
    if (n > 0) counts[firstPositive + Math.ceil(n / step) - 1]++;
  }
  return { left, firstPositive, step, counts, negative, positive, ties };
}

export function Distribution({ a, b }: { a: Snapshot; b: Snapshot }) {
  const tickFormat = new Intl.NumberFormat(locale, {
    notation: 'compact',
    maximumSignificantDigits: 3,
  });
  const [metric, select] = useState<Metric>('dps');
  const values = b.samples[metric].map((n, i) => n - a.samples[metric][i]);
  const { step, left, firstPositive, counts, negative, positive, ties } = binsFor(values);
  const mean = b.means[metric] - a.means[metric];
  const rows = Math.min(4, Math.max(...counts));
  const height = rows * Math.ceil(Math.max(...counts) / rows);
  const dx = 535 / counts.length;
  const zero = 39 + dx * ((left + firstPositive) / 2);
  const x = (n: number) => zero + (n / step + (ties ? Math.sign(n) * 0.5 : 0)) * dx;
  const y = (n: number) => 159 - (130 * n) / height;
  const center = x(mean);
  const ratio = (n: number) => format((100 * n) / values.length, 1) + '%';
  return (
    <section className="panel distribution">
      <div className="panel-top">
        <h2>
          {tr(labels[metric])}
          {' ' + tr('difference')} · B − A
        </h2>
        <Segment<Metric>
          label={tr('Distribution metric')}
          options={labels}
          selected={metric}
          onChange={select}
        />
      </div>
      <div className="pair-axis">{tr('Seed pairs')}</div>
      <svg
        className="plot hist"
        role="img"
        aria-label={tr(
          '{0} pairs higher in A, {1} higher in B, {2} tied',
          negative,
          positive,
          ties,
        )}
        viewBox="0 0 585 187"
      >
        {Array.from({ length: rows + 1 }, (_, i) => {
          const value = (i * height) / rows;
          return (
            <g key={i}>
              <line className="gridline" x1={39} x2={574} y1={y(value)} y2={y(value)} />
              <text x={32} y={y(value) + 4} textAnchor="end">
                {tickFormat.format(value)}
              </text>
            </g>
          );
        })}
        {counts.map((count, i) => {
          if (!count) return null;
          const n = i >= firstPositive ? i - firstPositive + 1 : i - left,
            edge = n * step,
            range = n
              ? tr('{0} to {1}', signed(edge - Math.sign(n) * step, 3), signed(edge, 3))
              : tr('Tied');
          return (
            <rect
              key={i}
              x={39 + dx * i + 1.4}
              y={y(count)}
              width={dx - 2.8}
              height={159 - y(count)}
              rx={1.6}
              opacity={0.88}
              fill={n < 0 ? 'var(--a)' : n > 0 ? 'var(--b)' : 'var(--muted)'}
            >
              <title>{`${range} · ${format(count)} ${plural(count, 'pair', 'pairs')}`}</title>
            </rect>
          );
        })}
        <line className="ref" x1={zero} x2={zero} y1={20} y2={159} />
        <line className="mean" x1={center} x2={center} y1={20} y2={159} />
        <text
          x={Math.min(509, Math.max(98, center))}
          y={13}
          className="signpost"
          textAnchor="middle"
        >
          {tr('Mean') + ' '}
          {signed(mean, metric === 'dps' ? 2 : 0)}
        </text>
        {counts.map((_, i) => {
          const n = i - left;
          if (n % Math.ceil(counts.length / 6) !== 0 || (!positive && !negative && n)) return null;
          const tick = x(n * step);
          return (
            <text key={i} x={tick} y={179} textAnchor={tick > 548 ? 'end' : 'middle'}>
              {n > 0 ? '+' : ''}
              {tickFormat.format(n * step)}
            </text>
          );
        })}
      </svg>
      <div className="outcomes">
        <div>
          <span className="sideA">
            {tr('A higher in') + ' '}
            <b>{ratio(negative)}</b>
            {' ' + tr('of pairs')}
          </span>
          {ties > 0 && (
            <span>
              {tr('Tied') + ' '}
              <b>{ratio(ties)}</b>
            </span>
          )}
          <span className="sideB">
            {tr('B higher in') + ' '}
            <b>{ratio(positive)}</b>
            {' ' + tr('of pairs')}
          </span>
        </div>
        <div className="outcome-bar">
          {[negative, ties, positive].map(
            (n, i) =>
              n > 0 && (
                <span
                  key={i}
                  style={{ flex: n, background: ['var(--a)', 'var(--dim)', 'var(--b)'][i] }}
                />
              ),
          )}
        </div>
      </div>
    </section>
  );
}
