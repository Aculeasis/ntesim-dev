import { useEffect, useRef, useState, useSyncExternalStore } from 'react';
import { getPresetSource, SCRIPT_PRESETS } from '../../domain/presets';
import { loadConfig, saveWorkspace, type LocalScript } from '../../infrastructure/storage/config';

function presetName(preset: string) {
  return SCRIPT_PRESETS.find((p) => p.id === preset)?.label ?? 'Local script';
}
function named(name: string, scripts: LocalScript[]) {
  const base = name.trim() || 'Untitled';
  let next = base;
  for (let n = 2; scripts.some((s) => s.name === next); n++) next = base + ' (' + n + ')';
  return next;
}
function unchangedTeam(script: LocalScript) {
  const team = SCRIPT_PRESETS.find((p) => p.id === script.preset);
  return !!team && team.label === script.name && team.source === script.source;
}
function initial() {
  const c = loadConfig();
  const active = { source: c.source, preset: c.preset, name: c.name ?? presetName(c.preset) };
  // Only exact, default-named catalog entries are recoverable from Team list.
  // Once a workspace distinguishes previews, even identical explicit saves are kept.
  const preview = c.preview !== false && unchangedTeam(active) ? active : null;
  const others = (c.others ?? []).filter((s) => c.preview !== undefined || !unchangedTeam(s));
  return {
    preview,
    scripts: preview ? others : [active, ...others],
    shared: null as LocalScript | null,
    editor: c.editor ?? { font: 14, theme: 'tomorrow-night', wrap: false },
    phoneWrap: c.phoneWrap ?? true,
    revision: c.revision,
    warning: c.storageWarning,
  };
}
const phone = () => window.matchMedia('(max-width: 700px)');
function subscribe(listener: () => void) {
  const media = phone();
  media.addEventListener('change', listener);
  return () => media.removeEventListener('change', listener);
}
function useWorkspaceStorage(state: ReturnType<typeof initial>, current: LocalScript) {
  const { scripts, preview, editor, phoneWrap, warning } = state;
  const revision = useRef(state.revision);
  const [storageWarning, report] = useState(warning);
  const previous = useRef({ scripts, preview, editor, phoneWrap });
  useEffect(() => {
    if (
      previous.current.scripts === scripts &&
      previous.current.preview === preview &&
      previous.current.editor === editor &&
      previous.current.phoneWrap === phoneWrap
    )
      return;
    previous.current = { scripts, preview, editor, phoneWrap };
    if (warning) return;
    const saved = saveWorkspace(
      {
        ...current,
        preview: !!preview,
        others: preview ? scripts : scripts.slice(1),
        editor,
        phoneWrap,
      },
      revision.current,
    );
    if (saved.revision) revision.current = saved.revision;
    report(saved.warning);
  }, [scripts, preview, current, editor, phoneWrap, warning]);
  return storageWarning;
}

export function useDrafts() {
  const [state, set] = useState(initial);
  const { scripts, preview, shared, editor, phoneWrap } = state;
  const mobile = useSyncExternalStore(
    subscribe,
    () => phone().matches,
    () => false,
  );
  const current = preview ?? scripts[0];
  const draft = shared ?? current;
  const storageWarning = useWorkspaceStorage(state, current);
  useEffect(() => {
    if (!storageWarning && !shared) return;
    const warn = (e: BeforeUnloadEvent) => {
      if (storageWarning || (shared && editedShared.current)) {
        e.preventDefault();
        e.returnValue = true;
      }
    };
    window.addEventListener('beforeunload', warn);
    return () => window.removeEventListener('beforeunload', warn);
  }, [storageWarning, shared]);
  const editedShared = useRef(false);
  const setSource = (source: string) => {
    if (source === draft.source) return;
    if (!shared && preview) {
      add({ ...preview, source });
      return;
    }
    if (shared) editedShared.current = true;
    set((s) =>
      s.shared
        ? { ...s, shared: { ...s.shared, source } }
        : { ...s, scripts: [{ ...s.scripts[0], source }, ...s.scripts.slice(1)] },
    );
  };
  function add(script: LocalScript) {
    set((s) => ({
      ...s,
      shared: null,
      preview: null,
      scripts: [{ ...script, name: named(script.name, s.scripts) }, ...s.scripts],
    }));
  }
  function open(index: number) {
    set((s) => ({
      ...s,
      shared: null,
      preview: null,
      scripts: [s.scripts[index], ...s.scripts.filter((_, i) => i !== index)],
    }));
  }
  function rename(index: number, name: string) {
    set((s) => ({
      ...s,
      scripts: s.scripts.map((item, i) =>
        index === i
          ? {
              ...item,
              name: named(
                name,
                s.scripts.filter((_, j) => j !== i),
              ),
            }
          : item,
      ),
    }));
  }
  const setPreset = (preset: string) => {
    const source = getPresetSource(preset);
    set((s) => ({ ...s, shared: null, preview: { source, preset, name: presetName(preset) } }));
  };
  return {
    ...draft,
    draft,
    scripts,
    temporary: !!shared,
    preview: !!preview && !shared,
    savePreview: () => {
      if (preview && !shared) add(preview);
    },
    storageWarning,
    mobile,
    editor: mobile ? { ...editor, wrap: phoneWrap } : editor,
    setEditor: (next: typeof editor) =>
      set((s) => ({
        ...s,
        editor: mobile ? { ...next, wrap: s.editor.wrap } : next,
        phoneWrap: mobile ? next.wrap : s.phoneWrap,
      })),
    setSource,
    setPreset,
    open,
    rename,
    remove: (index: number) =>
      set((s) => ({ ...s, scripts: s.scripts.filter((_, i) => i !== index) })),
    duplicate: () => add({ ...draft, name: draft.name + ' copy' }),
    setLocalSource: (source: string, name = 'Imported script') =>
      add({ source, preset: current.preset, name }),
    openSharedDraft: (source: string, preset?: string) => {
      editedShared.current = false;
      set((s) => ({
        ...s,
        shared: {
          source,
          preset: preset ?? current.preset,
          name: preset ? presetName(preset) : 'Shared script',
        },
      }));
    },
    leaveSharedDraft: () => set((s) => (s.shared ? { ...s, shared: null } : s)),
    saveSharedDraft: () => {
      if (shared) add(shared);
    },
    canLeave: () =>
      !shared ||
      !editedShared.current ||
      window.confirm(
        'Discard changes to this temporary script? Save it as a local draft to keep them.',
      ),
  };
}
