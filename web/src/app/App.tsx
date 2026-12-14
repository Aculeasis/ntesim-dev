import { duration, plural, tr, locale } from '../domain/locale';
import { useLanguage } from './LanguageSelector';
import { ComparePage } from '../features/compare/ComparePage';
import { useHistory } from '../features/compare/useHistory';
import { Icon } from '../components/ui/Artwork';
import { useRef, useState } from 'react';
import { useWorkspaceView } from './useWorkspaceView';
import { useConfig } from '../features/editor/useConfig';
import { withoutName } from '../domain/script-name';
import { ScriptTitle } from '../features/editor/ScriptTitle';
import { EditorPage } from '../features/editor/EditorPage';
import { ReferenceProvider } from '../features/editor/LanguageReference';
import type { EditorHandle } from '../features/editor/CodeEditor';
import { useSimulation } from '../features/simulation/useSimulation';
import { RunProgress } from '../features/simulation/RunProgress';
import { ResultsPage } from '../features/results/ResultsPage';
import { SamplePage } from '../features/playback/SamplePage';
import { FailureReport } from '../features/results/FailureReport';
import { downloadFile, generateConfigFilename } from '../infrastructure/storage/files';
import { Tabs } from './Tabs';
import { StudioDialogs } from './StudioDialogs';
import { ToolsDropdown } from '../features/import-export/ToolsDialog';
import { ReportExport } from '../features/import-export/ReportExport';
import { UpdateNotice } from './UpdateNotice';
import { emptyTeamFilters } from '../domain/team-list';
import { StudioVersion } from './BuildIdentity';
import { ShareLinkNotice, useShareCopy } from '../features/import-export/ShareLinkNotice';
import { makeScriptLink } from '../features/import-export/script-share';
import { useSharedScenario } from './useSharedScenario';
export function App() {
  const languageSelector = useLanguage();
  const config = useConfig(),
    run = useSimulation(),
    editor = useRef<EditorHandle>(null);
  const [teamFilters, setTeamFilters] = useState(emptyTeamFilters);
  const share = useShareCopy();
  const history = useHistory(run);
  const available = !!run.result;
  const {
    start,
    actionsHeader,
    view,
    setView,
    show,
    replay,
    dialog,
    setDialog,
    toolsPlacement,
    setToolsPlacement,
    sampling,
    setSampling,
    floatingActions,
  } = useWorkspaceView(
    available,
    run.runId,
    !!config.compiled && run.status !== 'running',
    () =>
      void run.run(
        config.source,
        config.options?.workers ?? 0,
        config.temporary ? null : config.name,
      ),
  );
  const busy = run.status === 'running' || sampling;
  const changed =
    run.status !== 'idle' &&
    config.source !== run.source &&
    withoutName(config.source) !== withoutName(run.source);
  const issue = config.diagnostics[0];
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
            id="scripts-btn"
            aria-haspopup="dialog"
            onClick={() => setDialog({ kind: 'scripts' })}
          >
            {tr('My scripts')}
          </button>
          <button
            id="team-list-btn"
            aria-haspopup="dialog"
            onClick={() => setDialog({ kind: 'teams' })}
          >
            {tr('Team list')}
          </button>
        </div>
        {view !== 'compare' && (
          <div className="view-header" ref={actionsHeader}>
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
                  {tr('Language & supported mechanics')}
                </button>
              </p>
            </div>
            <div className="editor-actions" data-floating={view === 'config' && floatingActions}>
              {view === 'config' && issue && (
                <button
                  className="run-issue"
                  onClick={() => editor.current?.reveal(issue.loc)}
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
                      config.setLocalSource(bundle.source);
                      run.loadReport(bundle);
                      setView('results');
                      setDialog(null);
                    }}
                    onExport={() => {
                      const characterIds = config.party?.actors.map((a) => a.character_id) ?? [];
                      downloadFile(
                        generateConfigFilename(characterIds),
                        config.source,
                        'text/plain',
                      );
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
                <ReportExport
                  run={run}
                  busy={busy}
                  onPreparing={share.showPending}
                  onError={share.showError}
                />
              ) : (
                <button
                  id="run-btn"
                  className="run-button"
                  disabled={!config.compiled || busy}
                  onClick={start}
                >
                  <Icon name="play" />
                  {' ' + tr('Run')}
                </button>
              )}
              {run.status === 'running' && (
                <button id="stop-btn" onClick={run.cancel}>
                  {tr('■ Stop')}
                </button>
              )}
            </div>
          </div>
        )}
        <ShareLinkNotice feedback={share.feedback} onDismiss={share.dismiss} />
        {view !== 'compare' && changed && (view !== 'config' || config.compiled) && (
          <div className="stale-note" role="status">
            {view === 'config'
              ? tr('Draft changed · Run to update results.')
              : tr(
                  'This run uses a different script. Settings and script actions apply to the draft.',
                )}
          </div>
        )}
        {view !== 'compare' && !(changed && view === 'config' && run.status === 'completed') && (
          <RunProgress run={run} />
        )}
        {view !== 'compare' && run.failedTrial && (
          <FailureReport
            key={run.runId}
            failure={run.failedTrial}
            controller={run.controller}
            busy={busy}
            onBusy={setSampling}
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
          {run.result && replay && (
            <SamplePage
              interval={replay.interval}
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
    </ReferenceProvider>
  );
}
