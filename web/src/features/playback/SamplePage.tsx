import { tr } from '../../domain/locale';
import { inspectDamage } from './inspectDamage';
import type { DamageInterval } from '../../domain/replay/events';
import { verifyDamageInspection } from '../../domain/replay/damage';
import { useState, useEffect, useEffectEvent, useMemo } from 'react';
import { firstExecution, type TrialResult } from '../../domain/contracts/trials';
import type { SourceExecution } from '../../domain/contracts/source';
import type { SimulationController } from '../../infrastructure/worker/controller';
import { errorMessage, format } from '../../components/ui/format';
import { ReplayPanel } from './ReplayPanel';
import { validateObservations } from '../../domain/reports/validation';
import { usePlayback } from './usePlayback';
import { ReplayPlayer } from './ReplayPlayer';
import { ReplayStage } from './ReplayStage';
import { RotationLanes } from './RotationLanes';
import { EventLog } from './EventLog';
import { StatePanel } from './StatePanel';
export function SamplePage({
  interval,
  result,
  visible,
  running,
  controller,
  onBusy,
}: {
  interval?: DamageInterval;
  result: TrialResult;
  visible: boolean;
  running: boolean;
  controller: () => SimulationController;
  onBusy: (value: boolean) => void;
}) {
  const [execution, setExecution] = useState<SourceExecution>(() => firstExecution(result)),
    [seed, setSeed] = useState(result.report.seed),
    [busy, setBusy] = useState(false),
    [error, setError] = useState('');
  const { request, report } = execution;
  const playback = usePlayback(request, report, visible);
  const [compact, setCompact] = useState(true);
  const [focused, setFocused] = useState(false);
  const [calculations, setCalculations] = useState<ReturnType<typeof verifyDamageInspection>>();
  const [calculationError, setCalculationError] = useState('');
  const loadCalculations = async () => {
    if (busy || running || calculations) return;
    setBusy(true);
    onBusy(true);
    setCalculationError('');
    try {
      const inspected = await controller().execute('INSPECT_DAMAGE', {
        compiled: result.compiled,
        seed: report.seed,
      });
      setCalculations(verifyDamageInspection(report, inspected));
    } catch (error) {
      setCalculationError(errorMessage(error));
    } finally {
      setBusy(false);
      onBusy(false);
    }
  };
  const point = useMemo(
    () => interval && inspectDamage(playback.model.events, playback.model.horizon, interval),
    [playback.model, interval],
  );
  const inspect = useEffectEvent(() => {
    if (!point) return;
    playback.setTimeBasis('absolute');
    playback.seek(point.time, point.limit);
    setSeed(report.seed);
    setFocused(true);
  });
  useEffect(() => {
    if (interval) inspect();
  }, [interval]);
  const load = async () => {
    if (running || busy || !result.samples.some((s) => s.seed === seed)) return;
    setBusy(true);
    onBusy(true);
    setError('');
    try {
      const nextExecution = await controller().execute('SOURCE_SAMPLE', {
        compiled: result.compiled,
        seed,
      });
      const next = nextExecution.report;
      if (!next.execution_completed || !next.invariants_passed)
        throw new Error(tr('Sample did not complete.'));
      if (
        next.seed !== seed ||
        next.content_id !== result.request.content_id ||
        next.clock_contract !== result.request.clock_contract ||
        next.timer_policy !== result.request.timer_policy ||
        next.absolute_limit_us !== result.request.absolute_limit_us ||
        next.relative_duration_us !== result.request.relative_duration_us ||
        next.engine_version !== result.report.engine_version ||
        next.engine_source_sha256 !== result.report.engine_source_sha256
      )
        throw new Error(tr('Sample identity differs from the declared trial run.'));
      if (nextExecution.source !== result.compiled.input.source || nextExecution.diagnostic)
        throw new Error(tr('Sample differs from the executed source.'));
      validateObservations(nextExecution.request, next);
      const observation = result.samples.find((sample) => sample.seed === seed)!;
      if (
        next.relative_elapsed_us !== observation.relative_elapsed_us ||
        next.absolute_elapsed_us !== observation.absolute_elapsed_us ||
        next.total_damage_dealt !== observation.damage ||
        JSON.stringify(next.available_shield_hp) !== JSON.stringify(observation.shp) ||
        next.game_dps_computed !== (observation.dps.relative !== null)
      )
        throw new Error(tr('Regenerated sample differs from its native scalar clock observation.'));
      setFocused(false);
      setCalculations(undefined);
      setCalculationError('');
      setExecution(nextExecution);
    } catch (error) {
      setError(errorMessage(error));
    } finally {
      setBusy(false);
      onBusy(false);
    }
  };
  return (
    <>
      <ReplayPlayer
        playback={playback}
        samples={result.samples}
        seed={seed}
        onSeed={setSeed}
        onLoad={load}
        disabled={running || busy}
      />
      {error && <p role="alert">{error}</p>}
      {focused && interval && point && (
        <div className="interval-note" role="status">
          {tr('Timeline selection · Seed')} {report.seed} · {format(interval.start / 1e6, 6)}–
          {format(interval.end / 1e6, 6)}
          {tr('s ·')} {point.message}
          <button aria-label={tr('Dismiss interval')} onClick={() => setFocused(false)}>
            ×
          </button>
        </div>
      )}
      <ReplayPanel id="party">
        <section
          className="panel sample-panel"
          id="sample"
          aria-label={tr('Replay for seed {0}', report.seed)}
        >
          <ReplayStage playback={playback} />
        </section>
      </ReplayPanel>
      <RotationLanes
        compact={compact}
        setCompact={setCompact}
        key={`rotation-${report.seed}`}
        playback={playback}
      />
      <StatePanel key={report.seed} playback={playback} />
      <EventLog
        key={`event-log-${report.seed}`}
        playback={playback}
        execution={execution}
        calculations={calculations}
        calculationError={
          Number.isSafeInteger(report.seed)
            ? calculationError
            : tr('This seed cannot be replayed exactly in the browser.')
        }
        onCalculate={
          busy || running || !Number.isSafeInteger(report.seed) ? undefined : loadCalculations
        }
      />
    </>
  );
}
