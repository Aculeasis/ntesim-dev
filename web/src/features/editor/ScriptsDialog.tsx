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
  const [deleting, setDeleting] = useState<number | null>(null);
  const cancelDelete = () => setDeleting(null);
  function confirmDelete(index: number) {
    edit(null);
    setDeleting(null);
    c.remove(index);
    // The button that opened the confirmation disappears with its row.
    requestAnimationFrame(() =>
      document.getElementById('scripts-dialog')?.focus({ preventScroll: true }),
    );
  }

  const list = (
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
                <button aria-haspopup="dialog" onClick={() => setDeleting(i)}>
                  Delete
                </button>
              )}
            </>
          )}
        </div>
      ))}
    </Dialog>
  );
  return (
    <>
      {list}
      {deleting !== null && (
        <Dialog
          id="delete-script-dialog"
          title="Delete script"
          onClose={cancelDelete}
          customHeading
        >
          <div className="dialog-heading">
            <h2 id="delete-script-dialog-title">Delete “{c.scripts[deleting].name}”?</h2>
          </div>
          <p>This removes the script from this browser and can’t be undone.</p>
          <div className="delete-script-actions">
            <button onClick={cancelDelete}>Cancel</button>
            <button className="delete-script-confirm" onClick={() => confirmDelete(deleting)}>
              Delete
            </button>
          </div>
        </Dialog>
      )}
    </>
  );
}
