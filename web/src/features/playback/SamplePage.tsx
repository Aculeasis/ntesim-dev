import { diagnosticLocation, diagnosticMessage } from '../../components/ui/diagnostic';
import { tr } from '../../domain/locale';
import { inspectDamage } from './inspectDamage';
import type { DamageInterval } from '../../domain/replay/events';
import { verifyDamageInspection } from '../../domain/replay/damage';
import { useCallback, useState, useEffect, useEffectEvent, useMemo } from 'react';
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

export function replayFailure({ diagnostic, report }: SourceExecution) {
  if (diagnostic)
    return diagnosticLocation(diagnostic) + ' · ' + diagnosticMessage(diagnostic.message);
  if (!report.success || !report.execution_completed || !report.invariants_passed)
    return diagnosticMessage(
      report.halt_diagnostic || tr('The simulation did not produce a valid replay.'),
    );
}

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
  const selectSeed = useCallback((next: number) => {
    setSeed(next);
    setError('');
  }, []);
  const playback = usePlayback(request, report, visible);
  const [compact, setCompact] = useState(false);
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
      setCalculationError(
        tr('Could not verify damage for seed {0}. {1}', report.seed, errorMessage(error)),
      );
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
    setError('');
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
      if (
        next.engine_version !== result.report.engine_version ||
        next.engine_source_sha256 !== result.report.engine_source_sha256
      )
        throw new Error(tr('The engine has changed. Run the script again to create a new replay.'));
      if (next.seed !== seed)
        throw new Error(tr('The simulator returned seed {0} instead of {1}.', next.seed, seed));
      if (
        next.content_id !== result.request.content_id ||
        next.clock_contract !== result.request.clock_contract ||
        next.timer_policy !== result.request.timer_policy ||
        next.absolute_limit_us !== result.request.absolute_limit_us ||
        next.relative_duration_us !== result.request.relative_duration_us
      )
        throw new Error(tr('Simulation settings differ from the original run.'));
      if (nextExecution.source !== result.compiled.input.source)
        throw new Error(tr('The replay script differs from the original run.'));
      const reason = replayFailure(nextExecution);
      if (reason) throw new Error(reason);
      validateObservations(nextExecution.request, next);
      const observation = result.samples.find((sample) => sample.seed === seed)!;
      if (
        next.relative_elapsed_us !== observation.relative_elapsed_us ||
        next.absolute_elapsed_us !== observation.absolute_elapsed_us
      )
        throw new Error(tr('Replay duration differs from the saved result.'));
      if (next.total_damage_dealt !== observation.damage)
        throw new Error(tr('Replay damage differs from the saved result.'));
      if (JSON.stringify(next.available_shield_hp) !== JSON.stringify(observation.shp))
        throw new Error(tr('Replay shield HP differs from the saved result.'));
      if (next.game_dps_computed !== (observation.dps.relative !== null))
        throw new Error(tr('DPS availability differs from the saved result.'));
      setFocused(false);
      setCalculations(undefined);
      setCalculationError('');
      setExecution(nextExecution);
    } catch (error) {
      setError(
        tr(
          'Could not load seed {0}. Still showing seed {1}. {2}',
          seed,
          report.seed,
          errorMessage(error),
        ),
      );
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
        onSeed={selectSeed}
        onLoad={load}
        disabled={running || busy}
      />
      {error && (
        <p className="stale-note" role="alert">
          {error}
        </p>
      )}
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
