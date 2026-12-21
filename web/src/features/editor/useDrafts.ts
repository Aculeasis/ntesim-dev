import { tr } from '../../domain/locale';
import { useEffect, useRef, useState, useSyncExternalStore } from 'react';
import { cleanName, nameTag, renameSource, uniqueName } from '../../domain/script-name';
import { DEFAULT_PRESET_ID, getPresetSource, SCRIPT_PRESETS } from '../../domain/presets';
import { loadConfig, saveWorkspace, type LocalScript } from '../../infrastructure/storage/config';

function presetName(preset: string) {
  return SCRIPT_PRESETS.find((p) => p.id === preset)?.label ?? 'Local script';
}
function teamPreview(id: string): LocalScript {
  const preset = SCRIPT_PRESETS.some((team) => team.id === id) ? id : DEFAULT_PRESET_ID;
  return { source: getPresetSource(preset), preset, name: presetName(preset) };
}
function renamed(script: LocalScript, name: string, others: LocalScript[]) {
  const title = uniqueName(name, others);
  const source = renameSource(script.source, title);
  return { ...script, source, name: title, automatic: !!nameTag(source) };
}
function unchangedTeam(script: LocalScript) {
  const team = SCRIPT_PRESETS.find((p) => p.id === script.preset);
  return !!team && team.label === script.name && team.source === script.source;
}
function initial() {
  const c = loadConfig();
  const active: LocalScript = {
    source: c.source,
    preset: c.preset,
    name: c.name ?? presetName(c.preset),
    automatic: c.automatic,
  };
  // Only exact, default-named catalog entries are recoverable from Team list.
  // Once a workspace distinguishes previews, even identical explicit saves are kept.
  const preview = c.preview !== false && unchangedTeam(active) ? active : null;
  const others = (c.others ?? []).filter((s) => c.preview !== undefined || !unchangedTeam(s));
  const scripts: LocalScript[] = [];
  for (const script of preview ? others : [active, ...others]) {
    const automatic =
      script.automatic ??
      (!!nameTag(script.source) ||
        (script.name === presetName(script.preset) && !unchangedTeam(script)));
    scripts.push({ ...script, automatic, name: uniqueName(script.name, scripts) });
  }
  return {
    preview,
    scripts,
    shared: null as LocalScript | null,
    editor: c.editor ?? { font: 14, theme: 'tomorrow-night', wrap: false },
    phoneWrap: c.phoneWrap ?? true,
    draftRevision: 0,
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
function useWorkspaceStorage(state: Workspace, current: LocalScript) {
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

type Workspace = ReturnType<typeof initial>;
function active(s: Workspace) {
  return s.shared ?? s.preview ?? s.scripts[0];
}

export function useDrafts() {
  const [state, setState] = useState(initial);
  // Only user edits or navigation should interrupt a pending share link or rename.
  function set(update: (previous: Workspace) => Workspace) {
    setState((previous) => {
      const next = update(previous);
      return active(previous) === active(next)
        ? next
        : { ...next, draftRevision: previous.draftRevision + 1 };
    });
  }
  const { scripts, preview, shared, editor, phoneWrap } = state;
  const mobile = useSyncExternalStore(
    subscribe,
    () => phone().matches,
    () => false,
  );
  const current = preview ?? scripts[0];
  const draft = active(state);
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
  function updateDraft(next: LocalScript) {
    if (shared) {
      editedShared.current = true;
      set((s) => ({ ...s, shared: next }));
    } else if (preview) add(next);
    else set((s) => ({ ...s, scripts: [next, ...s.scripts.slice(1)] }));
  }
  const setSource = (source: string, replaced = false) => {
    if (source === draft.source && !replaced) return;
    const automatic = replaced || draft.automatic !== false || !!nameTag(source);
    updateDraft({ ...draft, source, automatic });
  };
  function setAutomaticName(name: string) {
    const next = { ...draft, name };
    if (shared) setState({ ...state, shared: next });
    else setState({ ...state, scripts: [next, ...scripts.slice(1)] });
  }
  function add(script: LocalScript) {
    set((s) => ({
      ...s,
      shared: null,
      preview: null,
      scripts: [{ ...script, name: uniqueName(script.name, s.scripts) }, ...s.scripts],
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
    if (!cleanName(name)) return;
    set((s) => ({
      ...s,
      scripts: s.scripts.map((item, i) =>
        index === i
          ? renamed(
              item,
              name,
              s.scripts.filter((_, j) => j !== i),
            )
          : item,
      ),
    }));
  }
  function renameCurrent(name: string) {
    if (!cleanName(name) || name === draft.name) return;
    if (shared || preview) updateDraft(renamed(draft, name, shared ? [] : scripts));
    else rename(0, name);
  }
  const setPreset = (preset: string) => {
    set((s) => ({ ...s, shared: null, preview: teamPreview(preset) }));
  };
  return {
    ...draft,
    draftRevision: state.draftRevision,
    draft,
    scripts,
    temporary: !!shared,
    preview: !!preview && !shared,
    savePreview: () => {
      if (preview && !shared) add({ ...preview, automatic: true });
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
    renameCurrent,
    setAutomaticName,
    remove: (index: number) =>
      set((s) => ({ ...s, scripts: s.scripts.filter((_, i) => i !== index) })),
    removeAll: () =>
      set((s) => ({
        ...s,
        preview: s.preview ?? teamPreview(s.scripts[0].preset),
        scripts: [],
      })),
    duplicate: (script = draft) => add(renamed(script, script.name + ' copy', scripts)),
    setLocalSource: (source: string) =>
      add({ source, preset: current.preset, name: 'Untitled', automatic: true }),
    openSharedDraft: (source: string, preset?: string) => {
      editedShared.current = false;
      set((s) => ({
        ...s,
        shared: {
          source,
          preset: preset ?? current.preset,
          name: preset ? presetName(preset) : 'Untitled',
          automatic: preset ? undefined : true,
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
        tr('Discard changes to this temporary script? Save it as a local draft to keep them.'),
      ),
  };
}
