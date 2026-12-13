import {
  cleanName,
  nameTag,
  renameSource,
  uniqueName,
  withoutName,
} from '../src/domain/script-name';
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

const tagged = '  #@name = "Akane Rin · Stain / Linko"  \r\nwait(1);';
assert.equal(nameTag(tagged)?.name, 'Akane Rin · Stain / Linko');
const hostile = '<img src=x>\u202e "quoted" \\ $&\nwait(999);\u2028#';
const renamed = renameSource(tagged, hostile);
assert.equal(nameTag(renamed)?.name, 'img src=x "quoted" \\ $& wait(999); #');
assert.equal(renamed.split('\n').length, 2);
assert.equal(withoutName(renamed), 'wait(1);');
assert.equal(withoutName(tagged), withoutName(renamed));
assert.notEqual(withoutName(tagged + 'wait(2);'), withoutName(renamed));
assert.equal(renameSource('wait(1); #@name="inline"', hostile), 'wait(1); #@name="inline"');
assert.equal(nameTag('#@name="bad" trailing\n#@name="Привет"\n#@name="second"')?.name, 'Привет');
assert.equal(nameTag('#@name="\\u0000\\n"'), undefined);
assert.equal(cleanName('😀'.repeat(150)), '😀'.repeat(120));
assert.equal(uniqueName('x'.repeat(125), [{ name: 'x'.repeat(120) }]), 'x'.repeat(116) + ' (2)');
assert.equal(nameTag('let text = "begin\n#@name="inside"\nend";'), undefined);
