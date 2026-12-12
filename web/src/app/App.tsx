import { Icon } from '../components/ui/Artwork';
import type { DamageInterval } from '../features/playback/inspectDamage';
import { useCallback, useEffect, useRef, useState } from 'react';
import { useConfig } from '../features/editor/useConfig';
import { EditorPage } from '../features/editor/EditorPage';
import type { EditorHandle } from '../features/editor/CodeEditor';
import { useSimulation } from '../features/simulation/useSimulation';
import { RunProgress } from '../features/simulation/RunProgress';
import { ResultsPage } from '../features/results/ResultsPage';
import { SamplePage } from '../features/playback/SamplePage';
import { FailureReport } from '../features/results/FailureReport';
import { downloadFile, generateConfigFilename } from '../infrastructure/storage/files';
import type { ExportFile } from '../features/import-export/ExportDialog';
import { Tabs, type View } from './Tabs';
import { StudioDialogs, type StudioDialog } from './StudioDialogs';
import { ToolsDropdown } from '../features/import-export/ToolsDialog';
import { ReportExport } from '../features/import-export/ReportExport';
import { UpdateNotice } from './UpdateNotice';
import { emptyTeamFilters } from '../domain/team-list';
import { StudioVersion } from './BuildIdentity';
import { ShareLinkNotice, useShareCopy } from '../features/import-export/ShareLinkNotice';
import { makeScriptLink } from '../features/import-export/script-share';
import { useSharedScenario } from './useSharedScenario';
export function App() {
  const config = useConfig(),
    run = useSimulation(),
    inspect = useRef<((interval: DamageInterval) => void) | null>(null),
    editor = useRef<EditorHandle>(null),
    actionsHeader = useRef<HTMLDivElement>(null);
  const [view, setView] = useState<View>('config'),
    [dialog, setDialog] = useState<StudioDialog>(null),
    [toolsPlacement, setToolsPlacement] = useState<'bottom' | 'top'>('bottom'),
    [sampling, setSampling] = useState(false),
    [floatingActions, setFloatingActions] = useState(false);
  const [teamFilters, setTeamFilters] = useState(emptyTeamFilters);
  const share = useShareCopy();
  const available = !!run.result,
    busy = run.status === 'running' || sampling;
  const changed = run.status !== 'idle' && config.source !== run.source;
  const issue = config.diagnostics[0];
  const show = useCallback((view: View) => {
    setView(view);
    setFloatingActions(false);
    window.scrollTo({ top: 0, behavior: 'instant' });
  }, []);
  const sharedScenario = useSharedScenario(
    config,
    busy,
    () => {
      show('config');
      setDialog(null);
      share.dismiss();
    },
    share.showError,
    share.dismiss,
  );
  const saveSharedDraft = () => {
    sharedScenario.clear();
    config.saveSharedDraft();
  };
  const start = useCallback(() => {
    if (!config.compiled || busy) return;
    setView('config');
    void run.run(config.source, config.options?.workers ?? 0);
  }, [config.compiled, config.source, config.options?.workers, busy, run.run]);
  useEffect(() => {
    if (available) show('results');
  }, [available, run.runId, show]);
  useEffect(() => {
    const handle = (e: KeyboardEvent) => {
      if (dialog || document.querySelector('dialog:modal')) return;
      if ((e.ctrlKey || e.metaKey) && e.key === 'Enter') {
        e.preventDefault();
        start();
      }
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') {
        e.preventDefault();
        setView('config');
        setDialog({ kind: 'search', category: 'actions' });
      }
    };
    document.addEventListener('keydown', handle);
    return () => document.removeEventListener('keydown', handle);
  }, [start, dialog]);
  useEffect(() => {
    // Keep the actions in the header until it scrolls away, then float them.
    const header = actionsHeader.current;
    if (!header || view !== 'config') {
      setFloatingActions(false);
      return;
    }
    const observer = new IntersectionObserver(([entry]) =>
      setFloatingActions(!entry.isIntersecting),
    );
    observer.observe(header);
    return () => observer.disconnect();
  }, [view]);
  const exportFile = (file: ExportFile) => setDialog({ kind: 'export', file });
  return (
    <>
      <a className="skip-link" href="#main-content">
        Skip to simulator
      </a>
      <UpdateNotice busy={busy} />
      <header className="site-header">
        <a href="./" className="brand">
          <span className="brand-mark">N</span>nte<span>sim</span>
        </a>
        <StudioVersion mobile={config.mobile} wasmBuildTime={config.wasmBuildTime} />
      </header>
      <main id="main-content" tabIndex={-1}>
        <div className="studio-navigation">
          <Tabs view={view} available={available} onChange={show} />
          <button
            id="scripts-btn"
            aria-haspopup="dialog"
            onClick={() => setDialog({ kind: 'scripts' })}
          >
            My scripts
          </button>
          <button
            id="team-list-btn"
            aria-haspopup="dialog"
            onClick={() => setDialog({ kind: 'teams' })}
          >
            Team list
          </button>
        </div>
        <div className="view-header" ref={actionsHeader}>
          <div className="view-header-title">
            <div className="view-heading">
              <h1 id="view-title">
                {view === 'config'
                  ? config.name
                  : view === 'results'
                    ? 'Simulation results'
                    : 'Replay'}
              </h1>
            </div>
            <p className="intro">
              {view === 'config' && config.compiled && (
                <span>
                  {config.compiled.trials.toLocaleString('en')} iterations ·{' '}
                  {config.options?.stop === 'time'
                    ? config.compiled.request.relative_duration_us / 1e6 + 's'
                    : 'Victory'}{' '}
                </span>
              )}
              <button
                id="language-help"
                aria-haspopup="dialog"
                className="text-button"
                onClick={() => setDialog({ kind: 'language' })}
              >
                Language &amp; supported mechanics
              </button>
            </p>
          </div>
          <div className="editor-actions" data-floating={view === 'config' && floatingActions}>
            {view === 'config' && issue && (
              <button
                className="run-issue"
                onClick={() => editor.current?.reveal(issue.loc)}
                aria-label={'Go to error on line ' + issue.loc.line}
              >
                Error · L{issue.loc.line}
              </button>
            )}
            <button
              id="settings-btn"
              disabled={!config.options}
              onClick={() => setDialog({ kind: 'settings' })}
            >
              Settings
            </button>
            <div className="tools-anchor">
              <button
                id="tools-btn"
                aria-haspopup="menu"
                aria-expanded={dialog?.kind === 'tools'}
                onClick={() => setDialog((d) => (d?.kind === 'tools' ? null : { kind: 'tools' }))}
              >
                Menu{' '}
                <span className="dropdown-caret" aria-hidden="true">
                  {toolsPlacement === 'top' && dialog?.kind === 'tools' ? '▴' : '▾'}
                </span>
              </button>
              {dialog?.kind === 'tools' && (
                <ToolsDropdown
                  onPlacementChange={setToolsPlacement}
                  onImportScript={(source) => {
                    if (!config.canLeave()) return;
                    sharedScenario.clear();
                    config.setLocalSource(source);
                    show('config');
                    setDialog(null);
                  }}
                  onImportReport={(bundle) => {
                    if (!config.canLeave()) return;
                    sharedScenario.clear();
                    config.setLocalSource(bundle.source, 'Imported report');
                    run.loadReport(
                      bundle.source,
                      bundle.result,
                      bundle.failure,
                      bundle.failedTrial,
                    );
                    setView('results');
                    setDialog(null);
                  }}
                  onExport={() => {
                    const characterIds = config.party?.actors.map((a) => a.character_id) ?? [];
                    downloadFile(generateConfigFilename(characterIds), config.source, 'text/plain');
                    setDialog(null);
                  }}
                  onCopyScript={() => {
                    void share.copy(makeScriptLink(window.location.href, config.source));
                    setDialog(null);
                  }}
                  onParameters={() => setDialog({ kind: 'parameters' })}
                  onError={share.showError}
                  onClose={() => setDialog(null)}
                />
              )}
            </div>
            {view === 'results' ? (
              <ReportExport run={run} busy={busy} />
            ) : (
              <button
                id="run-btn"
                className="run-button"
                disabled={!config.compiled || busy}
                onClick={start}
              >
                <Icon name="play" /> Run
              </button>
            )}
            {run.status === 'running' && (
              <button id="stop-btn" onClick={run.cancel}>
                ■ Stop
              </button>
            )}
          </div>
        </div>
        <ShareLinkNotice feedback={share.feedback} onDismiss={share.dismiss} />
        {changed && (view !== 'config' || config.compiled) && (
          <div className="stale-note" role="status">
            {view === 'config'
              ? 'Draft changed · Run to update results.'
              : 'This run uses a different script. Settings and script actions apply to the draft.'}
          </div>
        )}
        {!(changed && view === 'config' && run.status === 'completed') && <RunProgress run={run} />}
        {run.failedTrial && (
          <FailureReport
            key={run.runId}
            failure={run.failedTrial}
            controller={run.controller}
            busy={busy}
            onBusy={setSampling}
            onExport={exportFile}
          />
        )}
        <section
          id="config"
          role="tabpanel"
          aria-labelledby="tab-config"
          hidden={view !== 'config'}
        >
          <EditorPage
            config={config}
            editorRef={editor}
            onSearch={(category) => setDialog({ kind: 'search', category })}
            onSaveSharedDraft={saveSharedDraft}
          />
        </section>
        <section
          id="results"
          role="tabpanel"
          aria-labelledby="tab-results"
          hidden={view !== 'results'}
        >
          {run.result && (
            <ResultsPage
              onInspect={
                sampling
                  ? undefined
                  : (interval) => {
                      inspect.current?.(interval);
                      show('sample');
                    }
              }
              run={run}
              onExportFile={exportFile}
              onBusy={setSampling}
              busy={busy}
            />
          )}
        </section>
        <section
          id="sample-view"
          role="tabpanel"
          aria-labelledby="tab-sample"
          hidden={view !== 'sample'}
        >
          {run.result && (
            <SamplePage
              inspectRef={inspect}
              key={run.runId}
              result={run.result}
              visible={view === 'sample'}
              running={busy}
              controller={run.controller}
              onBusy={setSampling}
              onExport={exportFile}
            />
          )}
        </section>
        <footer>ntesim · Original code and icons MIT · Third-party licenses included</footer>
      </main>
      <StudioDialogs
        dialog={dialog}
        setDialog={setDialog}
        config={config}
        teamFilters={teamFilters}
        onTeamFilters={setTeamFilters}
        busy={busy}
        onScriptSelect={() => {
          sharedScenario.clear();
          show('config');
          setDialog(null);
        }}
        onTeamSelect={(id) => {
          if (!busy && config.canLeave()) {
            sharedScenario.clear();
            config.setPreset(id);
            show('config');
            setDialog(null);
          }
        }}
      />
    </>
  );
}
