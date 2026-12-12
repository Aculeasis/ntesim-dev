import { useEffect, useMemo, useState } from 'react';
import { useDrafts } from './useDrafts';
import type { OptionValue } from '../../domain/contracts/display';
import type { CharacterBuild, SourceCompileResponse } from '../../domain/contracts/script';

import { loadEngine } from '../../infrastructure/wasm/load';
import type { NtesimWasm } from '../../infrastructure/wasm/client';

const empty: SourceCompileResponse = {
  compiled: null,
  party: null,
  options: null,
  diagnostics: [],
};
export function useConfig() {
  const drafts = useDrafts();
  const { draft, setSource } = drafts;
  const [engine, setEngine] = useState<NtesimWasm>(),
    [wasmBuildTime, setWasmBuildTime] = useState<string>(),
    [engineError, setEngineError] = useState<Error>();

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
  const changeOptions = (changes: Record<string, OptionValue>) => {
    if (!engine) throw new Error('Loading WebAssembly engine…');
    setSource(engine.editOptions(draft.source, changes));
  };
  const changeBuild = (build: CharacterBuild) => {
    if (!engine) throw new Error('Loading WebAssembly engine…');
    setSource(engine.editBuild(draft.source, build));
  };
  return {
    ...drafts,
    ...analysis,
    changeOptions,
    weaponChoices: (slot: number) => {
      if (!engine) throw new Error('Loading WebAssembly engine…');
      return engine.weaponChoices(draft.source, slot);
    },
    changeBuild,
    wasmBuildTime,
  };
}
export type ConfigState = ReturnType<typeof useConfig>;
