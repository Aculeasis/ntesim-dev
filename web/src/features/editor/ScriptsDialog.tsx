import { tr } from '../../domain/locale';
import { useEffect, useLayoutEffect, useRef, useState } from 'react';
import { Dialog } from '../../components/ui/Dialog';
import { Icon } from '../../components/ui/Artwork';
import { RenameForm } from './ScriptTitle';
import type { ConfigState } from './useConfig';

export function ScriptsDialog({
  config: c,
  onClose,
  onSelect,
}: {
  config: ConfigState;
  onClose: () => void;
  onSelect: () => void;
}) {
  const panel = useRef<HTMLDivElement>(null);
  const [more, setMore] = useState<number | null>(null);
  const [editing, edit] = useState<number | null>(null);
  const [deleting, setDeleting] = useState<number | 'all' | null>(null);
  const count = c.scripts.length;
  const trigger = () => document.getElementById('scripts-btn');
  function close() {
    onClose();
    trigger()?.focus({ preventScroll: true });
  }
  useLayoutEffect(() => {
    panel.current?.focus({ preventScroll: true });
  }, []);
  useEffect(() => {
    const outside = (event: PointerEvent) => {
      const target = event.target as Node;
      if (!panel.current?.contains(target) && !trigger()?.contains(target)) onClose();
    };
    document.addEventListener('pointerdown', outside);
    return () => document.removeEventListener('pointerdown', outside);
  }, [onClose]);
  useLayoutEffect(() => {
    if (more !== null)
      panel.current?.querySelector('.script-options')?.scrollIntoView({ block: 'nearest' });
  }, [more]);
  function finishRow(index: number) {
    setMore(null);
    edit(null);
    requestAnimationFrame(() =>
      panel.current?.querySelectorAll<HTMLButtonElement>('.script-more')[index]?.focus(),
    );
  }
  function confirmDelete() {
    if (deleting === null) return;
    if (deleting === 'all') c.removeAll();
    else c.remove(deleting);
    setMore(null);
    setDeleting(null);
    requestAnimationFrame(() => panel.current?.focus({ preventScroll: true }));
  }
  return (
    <div
      ref={panel}
      id="scripts-dialog"
      role="dialog"
      aria-labelledby="scripts-title"
      tabIndex={-1}
      onKeyDown={(event) => {
        if (event.key !== 'Escape' || event.nativeEvent.isComposing) return;
        event.preventDefault();
        if (more !== null) finishRow(more);
        else close();
      }}
      onBlur={(event) => {
        if (
          event.relatedTarget &&
          !event.currentTarget.contains(event.relatedTarget) &&
          event.relatedTarget !== trigger()
        )
          onClose();
      }}
    >
      <div className="scripts-heading">
        <h2 id="scripts-title">{tr('My scripts')}</h2>
        <span>{count}</span>
        <button aria-label={tr('Close')} onClick={close}>
          <Icon name="close" />
        </button>
      </div>
      <div className="script-actions">
        <div>
          <strong>
            {c.preview
              ? tr('Team preview')
              : c.temporary
                ? tr('Temporary script')
                : tr('Current script')}
          </strong>
          <span>
            {c.storageWarning ??
              (c.preview
                ? tr('Edits save automatically')
                : c.temporary
                  ? tr('Unsaved')
                  : tr('Autosaved in this browser'))}
          </span>
        </div>
        <button
          className="run-button"
          onClick={() => {
            if (c.preview) c.savePreview();
            else c.duplicate();
            onSelect();
          }}
        >
          <Icon name={c.preview ? 'plus' : 'copy'} />
          {c.preview ? tr('Save current') : tr('Duplicate current')}
        </button>
      </div>
      {!count && <p>{tr('No saved scripts yet. Edit a team or save a copy to keep it here.')}</p>}
      {c.scripts.map((s, i) => {
        const current = !c.temporary && !c.preview && i === 0;
        return (
          <div className="script-row" key={s.name}>
            {editing === i ? (
              <RenameForm
                compact
                name={s.name}
                onSave={(name) => {
                  c.rename(i, name);
                  finishRow(i);
                }}
                onCancel={() => finishRow(i)}
              />
            ) : (
              <>
                <button
                  className="script-open"
                  aria-current={current}
                  onClick={() => {
                    if (c.canLeave()) {
                      c.open(i);
                      onSelect();
                    }
                  }}
                >
                  <Icon name={current ? 'check' : 'document'} />
                  {s.name}
                </button>
                <button
                  className="script-more"
                  aria-label={tr('Actions for “{0}”', s.name)}
                  aria-expanded={more === i}
                  onClick={() => {
                    edit(null);
                    setMore(more === i ? null : i);
                  }}
                >
                  •••
                </button>
                {more === i && (
                  <div className="script-options">
                    <button
                      onClick={() => {
                        setMore(null);
                        edit(i);
                      }}
                    >
                      <Icon name="pencil" />
                      {tr('Rename')}
                    </button>
                    <button
                      onClick={() => {
                        if (!c.canLeave()) return;
                        c.duplicate(s);
                        onSelect();
                      }}
                    >
                      <Icon name="copy" />
                      {tr('Duplicate')}
                    </button>
                    {(i > 0 || c.preview) && (
                      <button
                        className="script-delete"
                        aria-haspopup="dialog"
                        onClick={() => setDeleting(i)}
                      >
                        <Icon name="trash" />
                        {tr('Delete')}
                      </button>
                    )}
                  </div>
                )}
              </>
            )}
          </div>
        );
      })}
      {count > 0 && (
        <div className="scripts-footer">
          <button
            className="script-delete"
            aria-haspopup="dialog"
            onClick={() => setDeleting('all')}
          >
            <Icon name="trash" />
            {tr('Delete all')}
          </button>
        </div>
      )}
      {deleting !== null && (
        <Dialog
          id="delete-script-dialog"
          title={tr('Delete script')}
          onClose={() => setDeleting(null)}
          customHeading
        >
          <div className="dialog-heading">
            <h2 id="delete-script-dialog-title">
              {deleting === 'all'
                ? tr('Delete all saved scripts ({0})?', count)
                : tr('Delete “{0}”?', c.scripts[deleting].name)}
            </h2>
          </div>
          <p>
            {deleting === 'all'
              ? tr(
                  'This removes every saved script from this browser, including any open local script. This can’t be undone.',
                )
              : tr('This removes the script from this browser and can’t be undone.')}
          </p>
          <div className="delete-script-actions">
            <button onClick={() => setDeleting(null)}>{tr('Cancel')}</button>
            <button className="delete-script-confirm" onClick={confirmDelete}>
              {deleting === 'all' ? tr('Delete all') : tr('Delete')}
            </button>
          </div>
        </Dialog>
      )}
    </div>
  );
}
