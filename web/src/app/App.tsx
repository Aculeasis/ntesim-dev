import { duration, plural, tr, locale } from '../domain/locale';
import { useLanguage } from './LanguageSelector';
import { ComparePage } from '../features/compare/ComparePage';
import { useHistory } from '../features/compare/useHistory';
import { errorMessage } from '../components/ui/format';
import { ReferenceIcon } from '../components/ui/ReferenceLink';
import { Icon } from '../components/ui/Artwork';
import { useRef, useState } from 'react';
import { flushSync } from 'react-dom';
import { useWorkspaceView } from './useWorkspaceView';
import { useConfig } from '../features/editor/useConfig';
import { RunFeedback } from './RunFeedback';
import { ScriptsDialog } from '../features/editor/ScriptsDialog';
import { ScriptTitle } from '../features/editor/ScriptTitle';
import { EditorPage } from '../features/editor/EditorPage';
import { ReferenceProvider } from '../features/editor/LanguageReference';
import type { EditorHandle } from '../features/editor/CodeEditor';
import { useSimulation } from '../features/simulation/useSimulation';
import { useTrialRecovery } from '../features/simulation/useTrialRecovery';
import { ResultsPage } from '../features/results/ResultsPage';
import { SamplePage } from '../features/playback/SamplePage';
import { downloadFile, generateConfigFilename } from '../infrastructure/storage/files';
import { Tabs } from './Tabs';
import { StudioDialogs } from './StudioDialogs';
import { ToolsDropdown } from '../features/import-export/ToolsDialog';
import { useReportExport } from '../features/import-export/ReportExport';
import { UpdateNotice } from './UpdateNotice';
import { emptyTeamFilters } from '../domain/team-list';
import { StudioVersion } from './BuildIdentity';
import { ShareLinkNotice, useShareCopy } from '../features/import-export/ShareLinkNotice';
import type { ScriptLinkMode } from '../infrastructure/storage/script-payload';
import { makeScriptLink } from '../features/import-export/script-share';
import { useSiteComparison } from './siteComparison';
import { useSiteTools } from './useSiteTools';
import { useSharedScenario } from './useSharedScenario';
export function App() {
  const languageSelector = useLanguage();
  const config = useConfig(),
    run = useSimulation(),
    editor = useRef<EditorHandle>(null);
  const [teamFilters, setTeamFilters] = useState(emptyTeamFilters);
  const share = useShareCopy();
  const [linkMode, setLinkMode] = useState<ScriptLinkMode>('short');
  const history = useHistory(run);
  const available = !!run.result;
  const running = run.status === 'running';
  const comparison = useSiteComparison();
  const workspace = useWorkspaceView(
    available,
    run.runId,
    !!config.compiled && !running && !comparison.progress,
    () =>
      void run.run(
        config.source,
        config.options?.workers ?? 0,
        config.temporary ? null : config.name,
      ),
  );
  const { view, setView, show, dialog, setDialog, sampling, setSampling } = workspace;
  const busy = running || sampling || !!comparison.progress;
  const report = useReportExport(run, busy, share.showPending, share.showError);
  const recovery = useTrialRecovery(run, config, setSampling, view === 'config');
  const issue = config.diagnostics[0] ?? recovery.diagnostic;
  const inspectIssue = (diagnostic: NonNullable<typeof issue>) => {
    if (diagnostic !== recovery.diagnostic) editor.current?.reveal(diagnostic.loc);
    recovery.show(diagnostic);
  };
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
  const openCopy = (source: string) => {
    if (!config.canLeave()) return false;
    sharedScenario.clear();
    share.dismiss();
    config.setLocalSource(source);
    show('config');
    setDialog(null);
    return true;
  };
  useSiteTools({
    config,
    run,
    busy: busy || !!dialog,
    engineIssue: config.wasmBuildTime
      ? undefined
      : (config.error?.message ?? 'Studio is loading. Retry shortly.'),
    openCopy: (source) => flushSync(() => openCopy(source)),
    compare: comparison.compare,
    write: (source) => {
      // Publish the revision before a second tool call can read or change this draft.
      flushSync(() => {
        config.setSource(source);
        show('config');
      });
    },
    start: (source, workers, name) => {
      show('config');
      return run.run(source, workers, name);
    },
  });
  const saveSharedDraft = () => {
    sharedScenario.clear();
    config.saveSharedDraft();
  };
  return (
    <ReferenceProvider>
      <a className="skip-link" href="#main-content">
        {tr('Skip to simulator')}
      </a>
      <UpdateNotice busy={busy} />
      <header className="site-header">
        <a href="./" className="brand">
          <span className="brand-mark">N</span>nte<span>sim</span>
        </a>
        <StudioVersion mobile={config.mobile} wasmBuildTime={config.wasmBuildTime} />
        {languageSelector}
      </header>
      <main id="main-content" tabIndex={-1}>
        <div className="studio-navigation">
          <Tabs view={view} available={available} onChange={show} />
          <button
            id="team-list-btn"
            aria-haspopup="dialog"
            onClick={() => setDialog({ kind: 'teams' })}
          >
            <Icon name="teams" />
            {tr('Team list')}
          </button>
          <button
            id="scripts-btn"
            aria-haspopup="dialog"
            aria-expanded={dialog?.kind === 'scripts'}
            aria-controls="scripts-dialog"
            onClick={() => setDialog((d) => (d?.kind === 'scripts' ? null : { kind: 'scripts' }))}
          >
            <Icon name="folder" />
            {tr('My scripts')}
            <Icon name="expand" />
          </button>
          {dialog?.kind === 'scripts' && (
            <ScriptsDialog
              config={config}
              onClose={() => setDialog(null)}
              onSelect={() => {
                sharedScenario.clear();
                show('config');
                setDialog(null);
              }}
            />
          )}
        </div>
        {view !== 'compare' && (
          <div className="view-header" ref={workspace.actionsHeader}>
            <div className="view-header-title">
              <div className="view-heading">
                {view === 'config' ? (
                  <ScriptTitle config={config} />
                ) : (
                  <h1 id="view-title">
                    {view === 'results' ? tr('Simulation results') : tr('Replay')}
                  </h1>
                )}
              </div>
              <p className="intro">
                {view === 'config' && config.compiled && (
                  <span>
                    {config.compiled.trials.toLocaleString(locale)}
                    {' ' + plural(config.compiled.trials, 'iteration', 'iterations') + ' ·'}{' '}
                    {config.options?.stop === 'time'
                      ? duration(config.compiled.request.relative_duration_us)
                      : tr('Victory')}{' '}
                  </span>
                )}
                <button
                  id="language-help"
                  aria-haspopup="dialog"
                  className="text-button"
                  onClick={() => setDialog({ kind: 'language' })}
                >
                  <ReferenceIcon size={16} />
                  {tr('Script guide & mechanics')}
                </button>
              </p>
            </div>
            <div
              className="editor-actions"
              data-floating={view === 'config' && workspace.floatingActions}
            >
              {view === 'config' && issue && (
                <button
                  className="run-issue"
                  onClick={() => inspectIssue(issue)}
                  aria-label={tr('Go to error on line') + ' ' + issue.loc.line}
                >
                  {tr('Error · L')}
                  {issue.loc.line}
                </button>
              )}
              <button
                id="settings-btn"
                disabled={!config.options}
                onClick={() => setDialog({ kind: 'settings' })}
              >
                {tr('Settings')}
              </button>
              <div className="tools-anchor">
                <button
                  id="tools-btn"
                  aria-haspopup="menu"
                  aria-expanded={dialog?.kind === 'tools'}
                  onClick={() => setDialog((d) => (d?.kind === 'tools' ? null : { kind: 'tools' }))}
                >
                  {tr('Menu')}{' '}
                  <span className="dropdown-caret" aria-hidden="true">
                    {workspace.toolsPlacement === 'top' && dialog?.kind === 'tools' ? '▴' : '▾'}
                  </span>
                </button>
                {dialog?.kind === 'tools' && (
                  <ToolsDropdown
                    key={`${config.draftRevision}:${run.runId}:${busy}`}
                    report={report}
                    onPlacementChange={workspace.setToolsPlacement}
                    onImportScript={openCopy}
                    onImportReport={(bundle) => {
                      if (!config.canLeave() || !run.loadReport(bundle)) return;
                      sharedScenario.clear();
                      share.dismiss();
                      config.setLocalSource(bundle.source);
                      setView('results');
                      setDialog(null);
                    }}
                    onExport={() => {
                      const characterIds = config.party?.actors.map((a) => a.character_id) ?? [];
                      try {
                        downloadFile(
                          generateConfigFilename(characterIds),
                          config.source,
                          'text/plain',
                        );
                      } catch (error) {
                        share.showError(() =>
                          tr('Could not save the script. {0}', tr(errorMessage(error))),
                        );
                      }
                      setDialog(null);
                    }}
                    linkMode={linkMode}
                    onLinkMode={setLinkMode}
                    onCopyScript={() => {
                      void share.copy(
                        makeScriptLink(window.location.href, config.source, linkMode),
                      );
                      setDialog(null);
                    }}
                    onError={share.showError}
                    onClose={() => setDialog(null)}
                  />
                )}
              </div>
              <button
                id={running ? 'stop-btn' : 'run-btn'}
                className="run-button"
                disabled={!running && (!config.compiled || busy)}
                onClick={running ? run.cancel : workspace.start}
              >
                {running ? (
                  tr('■ Stop')
                ) : (
                  <>
                    <Icon name="play" />
                    {tr('Run')}
                  </>
                )}
              </button>
            </div>
          </div>
        )}
        {comparison.progress && (
          <div className="run-status-panel running">
            <div className="run-message">
              <span className="spinner" />
              <strong role="status">
                {tr(
                  'Comparing scripts {0} / {1}',
                  comparison.progress.script,
                  comparison.progress.total,
                )}
              </strong>
              <button onClick={comparison.cancel}>{tr('Stop comparison')}</button>
            </div>
          </div>
        )}
        <ShareLinkNotice feedback={share.feedback} onDismiss={share.dismiss} />
        {view !== 'compare' && (
          <RunFeedback
            onReveal={(location) => {
              show('config');
              requestAnimationFrame(() => editor.current?.reveal(location));
            }}
            run={run}
            recovery={recovery}
            config={config}
            busy={busy}
            workspace={workspace}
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
            onInspect={inspectIssue}
            recovery={recovery}
            busy={busy}
            onSearch={(category) => setDialog({ kind: 'search', category })}
            onSaveSharedDraft={saveSharedDraft}
          />
        </section>
        <section
          id="results"
          role="tabpanel"
          aria-labelledby="tab-results"
          hidden={view !== 'results' && report.preparing !== 'png'}
          inert={view !== 'results'}
        >
          {run.result && (
            <ResultsPage
              key={run.runId}
              onInspect={sampling ? undefined : (interval) => show('sample', interval)}
              run={run}
            />
          )}
        </section>
        <section
          id="sample-view"
          role="tabpanel"
          aria-labelledby="tab-sample"
          hidden={view !== 'sample'}
        >
          {run.result && workspace.replay && (
            <SamplePage
              interval={workspace.replay.interval}
              key={run.runId}
              result={run.result}
              visible={view === 'sample'}
              running={busy}
              controller={run.controller}
              onBusy={setSampling}
            />
          )}
        </section>
        <section
          id="compare"
          role="tabpanel"
          aria-labelledby="tab-compare"
          hidden={view !== 'compare'}
        >
          {view === 'compare' && (
            <ComparePage
              history={history}
              status={run.status}
              imported={!!run.result && !run.runName}
              onSimulator={() => show('config')}
            />
          )}
        </section>
        <footer>
          {tr('ntesim · Original code and icons MIT · Third-party licenses included')}
        </footer>
      </main>
      <StudioDialogs
        dialog={dialog}
        setDialog={setDialog}
        config={config}
        teamFilters={teamFilters}
        onTeamFilters={setTeamFilters}
        busy={busy}
        onTeamSelect={(id) => {
          if (!busy && config.canLeave()) {
            sharedScenario.clear();
            config.setPreset(id);
            show('config');
            setDialog(null);
          }
        }}
      />
    </ReferenceProvider>
  );
}
