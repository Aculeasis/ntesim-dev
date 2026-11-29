import { useEffect, useMemo, useState } from 'react';
import { getPresetSource } from '../../domain/presets';
import type { OptionValue } from '../../domain/contracts/display';
import type { SourceCompileResponse } from '../../domain/contracts/script';
import { loadConfig, saveConfig, type SavedConfig } from '../../infrastructure/storage/config';
import { loadEngine } from '../../infrastructure/wasm/load';
import type { NtesimWasm } from '../../infrastructure/wasm/client';

const empty: SourceCompileResponse = {
  compiled: null,
  party: null,
  options: null,
  diagnostics: [],
};
export function useConfig() {
  const [{ local, shared }, setDrafts] = useState(() => ({
      local: loadConfig(),
      shared: null as SavedConfig | null,
    })),
    [editor, setEditor] = useState(
      local.editor ?? { font: 14, theme: 'tomorrow-night', wrap: false },
    ),
    [saved, setSaved] = useState(() => !local.storageWarning),
    [engine, setEngine] = useState<NtesimWasm>(),
    [wasmBuildTime, setWasmBuildTime] = useState<string>(),
    [engineError, setEngineError] = useState<Error>();
  const draft = shared ?? local;
  useEffect(() => {
    let active = true;
    loadEngine()
      .then((wasm) => {
        if (active) {
          setEngine(wasm);
          setWasmBuildTime(wasm.buildStartedAt());
        }
      })
      .catch((error) => {
        if (active) setEngineError(error instanceof Error ? error : new Error(String(error)));
      });
    return () => {
      active = false;
    };
  }, []);
  const analysis = useMemo(() => {
    try {
      if (!engine)
        return { ...empty, error: engineError ?? new Error('Loading WebAssembly engine…') };
      return { ...engine.compileSource(draft.source), error: null };
    } catch (error) {
      return { ...empty, error: error instanceof Error ? error : new Error(String(error)) };
    }
  }, [draft.source, engine, engineError]);
  useEffect(() => {
    if (local.storageWarning) return;
    setSaved(saveConfig({ ...local, editor }));
  }, [local, editor]);
  const setSource = (source: string) =>
    setDrafts(({ local, shared }) =>
      shared
        ? { local, shared: { ...shared, source } }
        : { local: { preset: local.preset, source }, shared },
    );
  const setLocalSource = (source: string) =>
    setDrafts(({ local }) => ({ local: { preset: local.preset, source }, shared: null }));
  const setPreset = (preset: string) =>
    setDrafts({ local: { preset, source: getPresetSource(preset) }, shared: null });
  const openSharedDraft = (source: string, preset?: string) =>
    setDrafts(({ local }) => ({ local, shared: { source, preset: preset ?? local.preset } }));
  const leaveSharedDraft = () =>
    setDrafts((drafts) => (drafts.shared ? { local: drafts.local, shared: null } : drafts));
  const saveSharedDraft = () =>
    setDrafts((drafts) => (drafts.shared ? { local: drafts.shared, shared: null } : drafts));
  const changeOptions = (changes: Record<string, OptionValue>) => {
    if (!engine) throw new Error('Loading WebAssembly engine…');
    setSource(engine.editOptions(draft.source, changes));
  };
  return {
    ...draft,
    ...analysis,
    draft,
    temporary: !!shared,
    saved,
    setSource,
    setLocalSource,
    setPreset,
    openSharedDraft,
    leaveSharedDraft,
    saveSharedDraft,
    changeOptions,
    editor,
    setEditor,
    wasmBuildTime,
  };
}
export type ConfigState = ReturnType<typeof useConfig>;
