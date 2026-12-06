import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { optionInput } from '../src/features/settings/option-input.ts';
import { loadEngine } from '../src/infrastructure/wasm/load.ts';

const originalFetch = globalThis.fetch;
const bytes = readFileSync(
  new URL('../../target/wasm-bindgen/ntesim_wasm_bg.wasm', import.meta.url),
);
let loads = 0;
globalThis.fetch = async () => {
  loads++;
  return new Response(bytes, { headers: { 'Content-Type': 'application/wasm' } });
};
try {
  await assert.rejects(optionInput('mode', 'research'), /Unsupported option 'mode'/);
  assert.equal(await optionInput('crit', 'random'), 'random');
  assert.equal(await optionInput('start_fons', ''), null);
  await assert.rejects(optionInput('seed', '1.5'), /integer/);
  const engine = await loadEngine();
  const source =
    'options duration=3; mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1; target hp=1000 def=0 resist%=0; active mint; mint attack;';
  const normal = await optionInput('rotation_timing', 'normal');
  const recovery = await optionInput('rotation_timing', 'full_recovery');
  assert.equal(engine.compileSource(source).options.rotation_timing, undefined);
  assert.equal(engine.editOptions(source, { rotation_timing: normal }), source);
  const edited = engine.editOptions(source, { rotation_timing: recovery });
  assert.equal(edited, source.replace('duration=3;', 'duration=3 rotation_timing=full_recovery;'));
  assert.equal(engine.compileSource(edited).options.rotation_timing, 'full_recovery');
  for (const timing of ['normal', 'full_recovery']) {
    assert.equal(
      engine.editOptions(edited.replace('full_recovery', timing), { rotation_timing: normal }),
      source.replace('duration=3;', 'duration=3 ;'),
    );
  }
  assert.equal(loads, 1, 'Settings reuse the shared WASM loader');
} finally {
  globalThis.fetch = originalFetch;
}
