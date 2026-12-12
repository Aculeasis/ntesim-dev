import assert from 'node:assert/strict';
import { loadConfig, saveConfig, CONFIG_KEY } from '../src/infrastructure/storage/config';

export function checkDraftStorage() {
  const storage = new Map<string, string>(),
    adapter = {
      getItem: (key: string) => storage.get(key) ?? null,
      setItem: (key: string, value: string) => {
        storage.set(key, value);
      },
    };
  assert.equal(loadConfig(adapter).preset, 'nanally-blossom');
  assert.ok(saveConfig({ source: 'invalid draft', preset: 's1' }, adapter));
  assert.equal(loadConfig(adapter).source, 'invalid draft');
  assert.deepEqual([...storage.keys()], [CONFIG_KEY]);
  const blockedStorage = {
    getItem: () => {
      throw Error('blocked');
    },
    setItem: () => {
      throw Error('blocked');
    },
  };
  assert.equal(saveConfig({ source: 'x', preset: 's1' }, blockedStorage), false);
  assert.equal(loadConfig(blockedStorage).preset, 'nanally-blossom');
  const malformedSavedConfig = '{not-json';
  let preservedMalformedValue = malformedSavedConfig;
  const recovery = loadConfig({
    getItem: () => preservedMalformedValue,
  });
  assert.ok(recovery.storageWarning?.includes('left untouched'));
  assert.equal(preservedMalformedValue, malformedSavedConfig);
}
