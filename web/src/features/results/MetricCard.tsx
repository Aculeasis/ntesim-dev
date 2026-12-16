import { tr } from '../../domain/locale';
import type { CSSProperties, ReactNode } from 'react';
import type { Statistics } from '../../domain/reports/statistics';
import { format } from '../../components/ui/format';
export function MetricCard({
  label,
  stat,
  color,
  unit = '',
  compact = false,
  note = '',
  control,
}: {
  label: string;
  stat: Statistics | null;
  color: string;
  unit?: string;
  compact?: boolean;
  note?: string;
  control?: ReactNode;
}) {
  return (
    <article
      className={compact ? 'rollup-card compact' : 'rollup-card'}
      style={{ '--metric': color } as CSSProperties}
    >
      <div className="rollup-heading">
        <h3>{label}</h3>
        {control}
      </div>
      <div className="rollup-value">
        {stat ? format(stat.mean, stat.mean < 100 ? 2 : 0) : '—'}
        <small>{unit}</small>
      </div>
      {stat && !compact && (
        <div className="stat-grid">
          {(['min', 'max', 'std', 'p25', 'p50', 'p75'] as const).map((k) => (
            <span key={k}>
              {tr(k)}
              <b>{format(stat[k], stat[k] < 100 ? 2 : 0)}</b>
            </span>
          ))}
        </div>
      )}
      {!stat && <p className="unavailable">{tr('Not available in this partial model')}</p>}
      {note && <p className="metric-note">{note}</p>}
    </article>
  );
}
