import { DEFAULT_PRESET_ID, getPresetSource } from '../../domain/presets';
import { object } from './object';
import type { NtesimWasm } from '../wasm/client';
import type { DisplayConfig } from '../../domain/contracts/display';
import { throwDiagnostics } from '../wasm/script';
export interface LocalScript {
  name: string;
  automatic?: boolean;
  source: string;
  preset: string;
}
export interface SavedConfig {
  name?: string;
  automatic?: boolean;
  others?: LocalScript[];
  preview?: boolean;
  revision?: string;
  phoneWrap?: boolean;
  source: string;
  preset: string;
  storageWarning?: string;
  editor?: DisplayConfig['editor'];
}
export const CONFIG_KEY = 'ntesim_config_v3';
function browserStorage(): Storage | undefined {
  try {
    return globalThis.localStorage;
  } catch {
    return undefined;
  }
}
export function normalizeSource(source: string, engine: NtesimWasm): string {
  const response = engine.compileSource(source);
  throwDiagnostics(response.diagnostics);
  if (!response.compiled) throw new Error('Missing compiled source response.');
  return source;
}
export function loadConfig(
  storage: Pick<Storage, 'getItem'> | undefined = browserStorage(),
): SavedConfig {
  try {
    const raw = storage?.getItem(CONFIG_KEY);
    if (raw) {
      const value = object(JSON.parse(raw));
      const settings = value.editor && typeof value.editor === 'object' ? object(value.editor) : {};
      const editor = {
        font:
          typeof settings.font === 'number' && [13, 14, 16, 18].includes(settings.font)
            ? settings.font
            : 14,
        theme:
          typeof settings.theme === 'string' &&
          ['tomorrow-night', 'monokai', 'light'].includes(settings.theme)
            ? settings.theme
            : 'tomorrow-night',
        wrap: settings.wrap === true,
      };
      if (typeof value.source === 'string') {
        const others = Array.isArray(value.others)
          ? value.others.map((raw: unknown) => {
              const item = object(raw);
              if (
                typeof item.name !== 'string' ||
                typeof item.source !== 'string' ||
                typeof item.preset !== 'string'
              )
                throw new Error('Invalid script');
              return {
                name: item.name,
                automatic: typeof item.automatic === 'boolean' ? item.automatic : undefined,
                source: item.source,
                preset: item.preset,
              };
            })
          : [];

        return {
          automatic: typeof value.automatic === 'boolean' ? value.automatic : undefined,
          name: typeof value.name === 'string' ? value.name : undefined,
          others,
          preview: typeof value.preview === 'boolean' ? value.preview : undefined,
          revision: typeof value.revision === 'string' ? value.revision : undefined,
          phoneWrap: typeof value.phoneWrap === 'boolean' ? value.phoneWrap : undefined,
          source: value.source,
          preset: typeof value.preset === 'string' ? value.preset : DEFAULT_PRESET_ID,
          editor,
        };
      }
      return {
        source: getPresetSource(),
        preset: DEFAULT_PRESET_ID,
        storageWarning:
          'Saved config has no source and was left untouched. Use Menu → Save script before leaving.',
      };
    }
  } catch {
    return {
      source: getPresetSource(),
      preset: DEFAULT_PRESET_ID,
      storageWarning:
        'Saved config could not be read and was left untouched. Use Menu → Save script before leaving.',
    };
  }
  return { source: getPresetSource(), preset: DEFAULT_PRESET_ID };
}
export function saveConfig(
  config: SavedConfig,
  storage: Pick<Storage, 'setItem'> | undefined = browserStorage(),
): boolean {
  try {
    storage?.setItem(CONFIG_KEY, JSON.stringify({ schema_version: 3, ...config }));
    return !!storage;
  } catch {
    return false;
  }
}

export function saveWorkspace(config: SavedConfig, expected?: string) {
  const storage = browserStorage();
  if (!storage) return { warning: 'Storage unavailable. Use Menu → Save script before leaving.' };
  try {
    const current = storage.getItem(CONFIG_KEY);
    if ((current ? JSON.parse(current).revision : undefined) !== expected)
      return {
        warning: 'Scripts changed in another tab. Use Menu → Save script before reloading.',
      };
    const revision = crypto.getRandomValues(new Uint32Array(4)).join('-');
    if (saveConfig({ ...config, revision }, storage)) return { revision };
  } catch {
    // Preserve malformed or inaccessible storage.
  }
  return { warning: 'Storage unavailable. Use Menu → Save script before leaving.' };
}
