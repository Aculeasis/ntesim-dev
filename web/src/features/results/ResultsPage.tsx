import type { TimeBasis } from '../../domain/contracts/clocks';
import type { DamageInterval } from '../../domain/replay/events';
import { useState } from 'react';
import type { SimulationState } from '../simulation/useSimulation';
import { Panel, Select } from '../../components/ui/Panel';
import { Histogram } from '../../components/charts/Histogram';
import { TeamCards } from '../team/TeamCards';
import { Targets } from './Targets';
import { Summary } from './Summary';
import { DamagePanels } from './DamagePanels';
import { EnergyPanels } from './EnergyPanels';
import { ComparisonPanel } from './ComparisonPanel';
import type { ExportFile } from '../import-export/ExportDialog';
export function ResultsPage({
  onInspect,
  run,
  onExportFile,
  onBusy,
  busy,
}: {
  onInspect?: (interval: DamageInterval) => void;
  run: SimulationState;
  onExportFile: (file: ExportFile) => void;
  onBusy: (busy: boolean) => void;
  busy: boolean;
}) {
  const [distribution, setDistribution] = useState('dps'),
    [basisByRun, setBasisByRun] = useState<Record<number | string, TimeBasis>>({}),
    [sourceModeByRun, setSourceModeByRun] = useState<Record<number | string, 'full' | 'comp'>>({}),
    result = run.result;
  if (!result) return null;
  const timeBasis = basisByRun[run.runId] ?? 'relative';
  const setTimeBasis = (basis: TimeBasis) =>
    setBasisByRun((prev) => ({ ...prev, [run.runId]: basis }));
  const sourceMode = sourceModeByRun[run.runId] ?? 'full';
  const setSourceMode = (mode: 'full' | 'comp') =>
    setSourceModeByRun((prev) => ({ ...prev, [run.runId]: mode }));
  const { request } = result;
  return (
    <div className="simulation-report">
      <div id="report-capture" className="simulation-report">
        <div className="team-grid result-team" id="result-team">
          <TeamCards party={result.party} />
        </div>
        <Summary
          key={run.runId}
          result={result}
          timeBasis={timeBasis}
          onTimeBasisChange={setTimeBasis}
        />
        <div className="two-column report-overview">
          <Panel title={request.targets.length >= 3 ? undefined : 'Target Information'}>
            <div id="target-information">
              <Targets targets={request.targets} />
            </div>
          </Panel>
          <Panel
            title="Distribution"
            controls={
              <Select
                id="distribution-type"
                label="Type"
                value={distribution}
                onChange={setDistribution}
                options={[
                  ['dps', 'DPS'],
                  ['eps', 'EPS'],
                  ['hps', 'HPS'],
                  ['shp', 'SHP'],
                  ['duration', 'Duration'],
                  ['hits', 'Damage instances'],
                ]}
              />
            }
          >
            <div id="distribution-chart">
              <Histogram samples={result.samples} statKey={distribution} timeBasis={timeBasis} />
            </div>
          </Panel>
        </div>
        <DamagePanels
          onInspect={onInspect}
          result={result}
          timeBasis={timeBasis}
          sourceMode={sourceMode}
          onSourceModeChange={setSourceMode}
        />
        <EnergyPanels result={result} timeBasis={timeBasis} onTimeBasisChange={setTimeBasis} />
      </div>
      <ComparisonPanel
        key={run.runId}
        baseline={result.compiled.input.source}
        controller={run.controller}
        onBusy={onBusy}
        disabled={busy}
        onExport={onExportFile}
      />
    </div>
  );
}
