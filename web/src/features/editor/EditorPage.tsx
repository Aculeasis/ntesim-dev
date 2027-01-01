import type { ScriptDiagnostic } from '../../domain/contracts/script';
import type { TrialRecovery } from '../simulation/useTrialRecovery';
import {
  diagnosticLabel,
  diagnosticLocation,
  diagnosticMessage,
} from '../../components/ui/diagnostic';
import { TrialDiagnostic } from './TrialDiagnostic';
import { tr } from '../../domain/locale';
import { Icon } from '../../components/ui/Artwork';
import { ReferenceLink } from '../../components/ui/ReferenceLink';
import type { RefObject } from 'react';
import { useState, useLayoutEffect, useRef } from 'react';
import type { ConfigState } from './useConfig';
import { CodeEditor, type EditorHandle } from './CodeEditor';
import { TeamCards, TeamCardsPlaceholder } from '../team/TeamCards';
import { Select } from '../../components/ui/Panel';

import { BuildDialog, type EditCard } from '../team/BuildDialog';
export function EditorPage({
  config: c,
  recovery,
  busy,
  editorRef,
  onInspect,
  onSearch,
  onSaveSharedDraft,
}: {
  config: ConfigState;
  recovery: TrialRecovery;
  busy: boolean;
  onInspect: (issue: ScriptDiagnostic) => void;
  editorRef: RefObject<EditorHandle | null>;
  onSearch: (category: string) => void;
  onSaveSharedDraft: () => void;
}) {
  const [editing, setEditing] = useState<Parameters<EditCard> | null>(null);
  const [lastValid, remember] = useState(c.party);
  useLayoutEffect(() => {
    if (c.party) remember(c.party);
  }, [c.party]);
  const stale = !c.party && !!lastValid;
  const party = c.party ?? lastValid;
  const loading = !c.wasmBuildTime && !c.error;
  const editor = c.editor;
  const diagnostic = recovery.compilerIssue ?? c.diagnostics[0] ?? recovery.diagnostic;
  const remaining = c.diagnostics.filter((d) => !recovery.open || d !== recovery.compilerIssue);
  const fold = useRef<HTMLDetailsElement>(null);
  useLayoutEffect(() => {
    if (
      fold.current &&
      (!c.mobile || c.temporary || c.storageWarning || c.error || remaining.length)
    )
      fold.current.open = true;
  }, [c.mobile, c.temporary, c.storageWarning, c.error, remaining.length]);
  return (
    <>
      {stale && (
        <div className="stale-note">
          {tr('Last valid team · Read-only until the script is fixed')}
        </div>
      )}
      <div
        data-stale={stale}
        className="team-grid"
        id="team-cards"
        aria-live="polite"
        aria-busy={loading}
      >
        {party ? (
          <TeamCards party={party} onEdit={c.party ? (...args) => setEditing(args) : undefined} />
        ) : (
          loading && <TeamCardsPlaceholder />
        )}
      </div>
      {editing && c.party?.actors.includes(editing[0]) && (
        <BuildDialog
          actor={editing[0]}
          field={editing[1]}
          weaponChoices={c.weaponChoices}
          onApply={c.changeBuild}
          onPreview={c.previewBuild}
          onNavigate={() => editorRef.current?.reveal(editing[0].loc)}
          onClose={() => setEditing(null)}
        />
      )}
      {c.storageWarning && (
        <p className="stale-note" role="alert">
          {c.storageWarning}
        </p>
      )}
      <details ref={fold} className="script-fold" open>
        <summary>
          {tr('Script')}
          <span>{tr('Copy script snippets')}</span>
        </summary>
        <div className="search-panel">
          <div className="name-search" role="group" aria-label={tr('Name search')}>
            {[
              ['characters', 'characters', tr('Characters')],
              ['weapons', 'weapon', tr('Weapons')],
              ['cartridges', 'cartridge', tr('Cartridges')],
              ['targets', 'targets', tr('Targets')],
              ['actions', 'actions', tr('Actions')],
              ['stats', 'stats', tr('Stats')],
            ].map(([category, icon, label]) => (
              <button key={category} data-search={category} onClick={() => onSearch(category)}>
                <Icon name={icon} />
                {label}
              </button>
            ))}
          </div>
        </div>
        <div className="editor-toolbar">
          <ReferenceLink section="editor-shortcuts">{tr('Shortcuts')}</ReferenceLink>
          <span id="save-status">
            {c.temporary
              ? tr('Temporary shared script')
              : c.storageWarning
                ? tr('Autosave unavailable')
                : c.preview
                  ? tr('Team preview · Edits autosave')
                  : tr('Saved locally')}
          </span>
          <div className="editor-display">
            <Select
              id="font-size"
              label={tr('Font size')}
              value={String(editor.font)}
              onChange={(v) => c.setEditor({ ...editor, font: Number(v) })}
              options={['13', '14', '16', '18'].map((v) => [v, v])}
            />
            <Select
              id="editor-theme"
              label={tr('Theme')}
              value={editor.theme}
              onChange={(v) => c.setEditor({ ...editor, theme: v })}
              options={[
                ['tomorrow-night', 'Tomorrow Night'],
                ['monokai', 'Monokai'],
                ['light', 'GitHub'],
              ]}
            />
          </div>
          <div className="editor-commands">
            {c.temporary && (
              <button onClick={onSaveSharedDraft}>{tr('Save as local draft')}</button>
            )}
            <button
              id="format-btn"
              title={tr('Format script') + ' (Shift+Alt+F)'}
              aria-keyshortcuts="Alt+Shift+F"
              onClick={() => editorRef.current?.format()}
            >
              {tr('Format')}
            </button>
            <button
              id="wrap-btn"
              aria-pressed={editor.wrap}
              onClick={() => c.setEditor({ ...editor, wrap: !editor.wrap })}
            >
              {tr('Wrap lines')}
            </button>
          </div>
        </div>
        {(c.error || remaining.length > 0) && (
          <div id="diagnostics" role="alert">
            {c.error?.message}
            {remaining.map((diagnostic, index) => (
              <p key={index}>
                <button
                  className="text-button"
                  data-diagnostic-code={diagnostic.code}
                  onClick={() => onInspect(diagnostic)}
                >
                  {diagnosticLocation(diagnostic)} · {diagnosticLabel(diagnostic)} —{' '}
                  {diagnosticMessage(diagnostic.message)}
                </button>
              </p>
            ))}
          </div>
        )}
        <CodeEditor
          diagnostic={diagnostic}
          runtime={!!recovery.diagnostic && !c.diagnostics.length}
          inline={
            recovery.editing && recovery.open && diagnostic
              ? {
                  jump: recovery.jump,
                  dismiss: recovery.dismiss,
                  content: (
                    <TrialDiagnostic
                      key={recovery.jump}
                      recovery={recovery}
                      busy={busy}
                      config={c}
                      diagnostic={diagnostic}
                      onEdit={() => {
                        recovery.dismiss();
                        editorRef.current?.reveal(diagnostic.loc);
                      }}
                    />
                  ),
                }
              : undefined
          }
          ref={editorRef}
          source={c.source}
          onChange={c.setSource}
          editor={editor}
        />
        <div className="editor-status editor-status-footer">
          <span id="syntax-status" role="status">
            {c.compiled
              ? tr(
                  '✓ {0} characters · {1} iterations',
                  c.compiled.request.actors.length,
                  c.compiled.trials,
                )
              : tr('Configuration needs attention')}
          </span>
        </div>
      </details>
    </>
  );
}
