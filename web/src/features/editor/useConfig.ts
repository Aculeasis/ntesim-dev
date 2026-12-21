import { useCallback, useEffect, useMemo, useState } from 'react';
import { errorMessage } from '../../components/ui/format';
import { tr } from '../../domain/locale';
import { nameTag, partyName, uniqueName } from '../../domain/script-name';
import { useDrafts } from './useDrafts';
import type { OptionValue } from '../../domain/contracts/display';
import type { CharacterBuild, SourceCompileResponse } from '../../domain/contracts/script';

import { throwDiagnostics } from '../../infrastructure/wasm/script';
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
        if (active)
          setEngineError(
            new Error(
              tr(
                'Could not load the simulation engine. Reload Studio to try again. {0}',
                errorMessage(error),
              ),
            ),
          );
      });
    return () => {
      active = false;
    };
  }, []);
  const analysis = useMemo(() => {
    try {
      if (!engine) return { ...empty, error: engineError ?? null };
      return { ...engine.compileSource(draft.source), error: null };
    } catch (error) {
      return {
        ...empty,
        error: new Error(tr('Could not check the script. {0}', errorMessage(error))),
      };
    }
  }, [draft.source, engine, engineError]);
  const { scripts, temporary } = drafts;
  const title = useMemo(() => {
    if (!draft.automatic) return;
    const base = nameTag(draft.source)?.name ?? (engine && partyName(analysis.party));
    if (!base) return;
    return temporary ? base : uniqueName(base, scripts.slice(1));
  }, [draft, scripts, temporary, engine, analysis.party]);
  // Resolve before autosave so the library and header always see the same title.
  if (title && title !== draft.name) drafts.setAutomaticName(title);
  function requireEngine() {
    if (engineError) throw engineError;
    if (!engine) throw new Error(tr('Loading WebAssembly engine') + '…');
    return engine;
  }
  const editedSource = (build: CharacterBuild) => requireEngine().editBuild(draft.source, build);
  return {
    ...drafts,
    ...analysis,
    validate: (source: string) => requireEngine().compileSource(source),
    compile: useCallback(
      (source: string) => engine?.compileSource(source).compiled ?? null,
      [engine],
    ),
    changeOptions: (changes: Record<string, OptionValue>) =>
      setSource(requireEngine().editOptions(draft.source, changes)),
    weaponChoices: (slot: number) => requireEngine().weaponChoices(draft.source, slot),
    changeBuild: (build: CharacterBuild) => setSource(editedSource(build)),
    previewBuild: (build: CharacterBuild) => {
      const result = requireEngine().inspectScript(editedSource(build));
      throwDiagnostics(result.diagnostics);
      const actor = result.party?.actors[build.slot];
      if (!actor) throw new Error(tr('Missing build preview.'));
      return actor;
    },
    wasmBuildTime,
  };
}
export type ConfigState = ReturnType<typeof useConfig>;
