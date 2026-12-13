import { useRef, useState } from 'react';
import { Icon } from '../../components/ui/Artwork';
import { cleanName, nameLimit } from '../../domain/script-name';
import type { ConfigState } from './useConfig';

export function RenameForm({
  name,
  onSave,
  onCancel,
  compact = false,
}: {
  name: string;
  onSave: (name: string) => void;
  onCancel: () => void;
  compact?: boolean;
}) {
  const [value, setValue] = useState(name);
  const title = cleanName(value);
  return (
    <form
      className={compact ? 'title-edit' : undefined}
      onSubmit={(e) => {
        e.preventDefault();
        if (title) onSave(title);
      }}
      onKeyDown={(e) => {
        if (e.key === 'Escape' && !e.nativeEvent.isComposing) {
          e.preventDefault();
          e.stopPropagation();
          onCancel();
        }
      }}
    >
      <input
        aria-label="Script name"
        value={value}
        onChange={(e) => setValue([...e.target.value].slice(0, nameLimit).join(''))}
        autoFocus
        required
        onFocus={(e) => e.target.select()}
      />
      <button type="submit" disabled={!title} aria-label="Save name" title="Save name (Enter)">
        {compact ? <Icon name="check" /> : 'Save'}
      </button>
      <button
        type="button"
        onClick={onCancel}
        aria-label="Cancel rename"
        title="Cancel rename (Esc)"
      >
        {compact ? <Icon name="close" /> : 'Cancel'}
      </button>
    </form>
  );
}

export function ScriptTitle({ config }: { config: ConfigState }) {
  const [editing, edit] = useState<number>();
  const button = useRef<HTMLButtonElement>(null);
  function close() {
    edit(undefined);
    requestAnimationFrame(() => button.current?.focus({ preventScroll: true }));
  }
  if (editing === config.draftRevision)
    return (
      <RenameForm
        compact
        name={config.name}
        onSave={(name) => {
          config.renameCurrent(name);
          close();
        }}
        onCancel={close}
      />
    );
  return (
    <h1 id="view-title">
      <button
        ref={button}
        className="script-title"
        title="Rename script"
        aria-label={`Rename script “${config.name}”`}
        onClick={() => edit(config.draftRevision)}
      >
        <span>{config.name}</span>
        <Icon name="pencil" />
      </button>
    </h1>
  );
}
