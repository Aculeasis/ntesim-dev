import { tr } from '../../domain/locale';
import { format, palette } from '../ui/format';
import type { Series } from './models';
export function StackedBars({
  rows,
  series,
  unit = 'DPS',
  share = false,
}: {
  rows: { name: string; values: number[] }[];
  series: Series[];
  unit?: string;
  share?: boolean;
}) {
  const totals = rows.map((r) => r.values.reduce((n, v) => n + v, 0));
  const max = Math.max(1, ...totals);
  const ticks = [0, 0.25, 0.5, 0.75, 1];
  if (!rows.length)
    return <p className="empty-chart">{tr('No delivered observations for this selection.')}</p>;
  return (
    <>
      <div className="stack-legend">
        {series.map((s, i) => (
          <span key={i}>
            <i style={{ background: s.color || palette[i % 4] }} />
            {s.name}
          </span>
        ))}
      </div>
      <div className={share ? 'stacked-chart stacked-chart-share' : 'stacked-chart'}>
        {rows.map((r, index) => {
          const total = totals[index];
          const scale = share ? total || 1 : max;
          return (
            <div className="chart-row" key={index}>
              <span className="chart-name" title={r.name}>
                {r.name}
              </span>
              <div className="stack-space">
                {r.values.map((v, i) => {
                  if (share && v === 0) return null;
                  const width = (v / scale) * 100;
                  const amount = `${format(v, 2)} ${unit}`;
                  const percentage = `${format(width, 2)}%`;
                  const label = `${r.name} ${series[i].name}`;
                  return (
                    <div
                      className="stack-segment"
                      key={i}
                      style={{
                        width: `${width}%`,
                        background: series[i].color || palette[i % 4],
                      }}
                      tabIndex={v ? 0 : undefined}
                      aria-label={
                        share ? `${label} ${percentage}, ${amount}` : `${label} ${amount}`
                      }
                    >
                      <span className="chart-tooltip">
                        {share ? (
                          <>
                            {label}
                            <br />
                            <strong>{percentage}</strong>
                            <br />
                            {amount}
                          </>
                        ) : (
                          <>
                            <strong>{r.name}</strong>
                            <br />
                            {series[i].name}: {amount}
                            <br />
                            {tr('Row total:') + ' '}
                            {format(total, 2)} {unit}
                          </>
                        )}
                      </span>
                    </div>
                  );
                })}
              </div>
              {!share && <span className="chart-value">{format(total, 2)}</span>}
            </div>
          );
        })}
        <div className={share ? 'chart-row stack-axis' : 'stack-axis'}>
          <div className="bar-axis">
            {ticks.map((f) => (
              <span key={f}>{share ? `${f * 100}%` : format(max * f, 2)}</span>
            ))}
          </div>
        </div>
      </div>
    </>
  );
}
