import { useState } from 'react';
import { Dialog } from '../../components/ui/Dialog';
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
  const [editing, edit] = useState<number | null>(null);
  return (
    <Dialog id="scripts-dialog" title="My scripts" onClose={onClose}>
      <div className="script-actions">
        <button
          className="run-button"
          onClick={() => {
            if (c.preview) c.savePreview();
            else c.duplicate();
            onSelect();
          }}
        >
          {c.preview ? 'Save current' : 'Duplicate current'}
        </button>
        <span>
          {c.storageWarning ??
            (c.preview
              ? 'Team preview · Edits are saved automatically.'
              : 'Autosaved in this browser')}
        </span>
      </div>
      {!c.scripts.length && (
        <p>No saved scripts yet. Edit a team or save a copy to keep it here.</p>
      )}
      {c.scripts.map((s, i) => (
        <div className="script-row" key={s.name}>
          {editing === i ? (
            <form
              onSubmit={(e) => {
                e.preventDefault();
                const name = String(new FormData(e.currentTarget).get('name')).trim();
                if (name) {
                  c.rename(i, name);
                  edit(null);
                }
              }}
            >
              <input
                name="name"
                aria-label="Script name"
                defaultValue={s.name}
                autoFocus
                required
                onFocus={(e) => e.target.select()}
              />
              <button>Save</button>
              <button type="button" onClick={() => edit(null)}>
                Cancel
              </button>
            </form>
          ) : (
            <>
              <button
                className="script-open"
                aria-current={!c.temporary && !c.preview && i === 0}
                onClick={() => {
                  if (c.canLeave()) {
                    c.open(i);
                    onSelect();
                  }
                }}
              >
                {s.name}
              </button>
              <button onClick={() => edit(i)}>Rename</button>
              {(i > 0 || c.preview) && (
                <button
                  onClick={() => {
                    if (window.confirm('Delete “' + s.name + '” from this browser?')) {
                      edit(null);
                      c.remove(i);
                    }
                  }}
                >
                  Delete
                </button>
              )}
            </>
          )}
        </div>
      ))}
    </Dialog>
  );
}
