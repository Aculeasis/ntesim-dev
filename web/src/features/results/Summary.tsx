import { duration, tr } from '../../domain/locale';
import type { TimeBasis } from '../../domain/contracts/clocks';
import type { AggregateMetrics, TrialResult } from '../../domain/contracts/trials';
import type { Statistics } from '../../domain/reports/statistics';
import { format } from '../../components/ui/format';
import { MetricCard } from './MetricCard';

function isConstant(stat: Statistics | null, value = stat?.mean) {
  return stat != null && stat.min === value && stat.max === value && stat.std === 0;
}

function SupportCards({ metrics, timeBasis }: { metrics: AggregateMetrics; timeBasis: TimeBasis }) {
  const hps = metrics.hps?.[timeBasis] ?? null;
  const shp = metrics.shp?.[timeBasis] ?? null;
  const elapsed = timeBasis === 'relative' ? metrics.duration : metrics.absolute_duration;
  const fixedDuration = isConstant(elapsed);
  if (fixedDuration && isConstant(hps, 0) && isConstant(shp, 0)) return null;

  const compact = fixedDuration && isConstant(hps) && isConstant(shp);
  return (
    <>
      <MetricCard
        label={tr('Healing Per Second (HPS)')}
        stat={hps}
        color="#62d8b1"
        unit={tr('HP/s')}
        compact={compact}
      />
      <MetricCard
        label={tr('Effective Shield HP (SHP)')}
        stat={shp}
        color="#ecdb68"
        unit={tr('HP')}
        compact={compact}
      />
      <MetricCard
        label={tr('Sim Duration (Dur)')}
        stat={elapsed}
        color="#1bac9f"
        unit={tr('s')}
        compact={compact}
      />
    </>
  );
}

export function Summary({
  result,
  timeBasis = 'relative',
  onTimeBasisChange,
}: {
  result: TrialResult;
  timeBasis?: TimeBasis;
  onTimeBasisChange?: (basis: TimeBasis) => void;
}) {
  const { request, aggregate: a } = result;
  const eventCount =
    result.samples?.[0]?.events ??
    result.report?.total_events_processed ??
    Math.round(a.metrics?.events?.mean ?? 0);
  const durationText =
    request.stop === 'victory' && a.metrics?.duration?.mean != null
      ? format(a.metrics.duration.mean, 1) + tr('s')
      : duration(request.relative_duration_us);
  const metadata = [
    [tr('iterations'), `${a.completed} / ${a.requested}`],
    [tr('duration'), durationText],
    [tr('targets'), request.targets.length],
    [tr('events'), eventCount],
  ];
  return (
    <>
      <div className="metadata" id="result-meta">
        {metadata.map(([k, v]) => (
          <span key={k}>
            {k} <b>{v}</b>
          </span>
        ))}
      </div>
      <div id="rollup-cards" className="rollup-grid">
        <MetricCard
          label={tr('Damage Per Second (DPS)')}
          stat={a.metrics.dps?.[timeBasis] ?? null}
          color="#dc512d"
          control={
            <button
              type="button"
              className="time-basis-toggle"
              aria-label={tr('Damage per second time basis')}
              onClick={() =>
                onTimeBasisChange?.(timeBasis === 'relative' ? 'absolute' : 'relative')
              }
            >
              {timeBasis === 'relative' ? tr('relative') : tr('absolute')}
            </button>
          }
        />
        <MetricCard
          label={tr('Effective Energy Per Second (EPS)')}
          stat={a.metrics.eps?.[timeBasis] ?? null}
          color="#3993d5"
        />
        <MetricCard label={tr('Damage')} stat={a.metrics.damage} color="#aa439f" />
        <SupportCards metrics={a.metrics} timeBasis={timeBasis} />
      </div>
    </>
  );
}
