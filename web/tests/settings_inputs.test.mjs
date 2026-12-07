import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { SettingsDialog } from '../src/features/settings/SettingsDialog.tsx';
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
  await assert.rejects(optionInput('start_fons', '0'), /Unsupported option 'start_fons'/);
  await assert.rejects(optionInput('seed', '1.5'), /integer/);
  const engine = await loadEngine();
  const source =
    'options duration=3; mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1; target hp=1000 def=0 resist%=0; active mint; mint attack;';
  const defaults = engine.compileSource(source).options;
  assert.equal(defaults.input_delay_us, 0);
  assert.equal(defaults.swap_delay_us, 0);
  const changes = {
    input_delay: await optionInput('input_delay', '20.125'),
    swap_delay: await optionInput('swap_delay', '60.375'),
  };
  const delayed = engine.editOptions(source, changes);
  const catSource =
    'options duration=3; chiz char lvl=80/80 awakening=0 talent=1,1,1 qte=1; chiz add weapon=fork_mamen refine=1 fons=1000000; target hp=1000 def=0 resist%=0; active chiz; chiz attack;';
  const editedCat = engine.editOptions(catSource, changes);
  assert.equal(
    editedCat,
    catSource.replace('duration=3;', 'duration=3 input_delay=20.125ms swap_delay=60.375ms;'),
  );
  assert.equal(engine.inspectScript(editedCat).party.actors[0].weapon.fons, 1_000_000);
  assert.equal(
    delayed,
    source.replace('duration=3;', 'duration=3 input_delay=20.125ms swap_delay=60.375ms;'),
  );
  assert.equal(
    engine.editOptions(
      delayed.replace('20.125ms', '20125us').replace('60.375ms', '60375us'),
      changes,
    ),
    delayed,
  );
  const delayedOptions = engine.compileSource(delayed).options;
  assert.equal(delayedOptions.input_delay_us, 20_125);
  assert.equal(delayedOptions.swap_delay_us, 60_375);
  const zeroes = engine.editOptions(source, {
    input_delay: await optionInput('input_delay', '0'),
    swap_delay: await optionInput('swap_delay', '0'),
  });
  assert.equal(zeroes, source.replace('duration=3;', 'duration=3 input_delay=0ms swap_delay=0ms;'));
  for (const [options, input, swap] of [
    [defaults, '', ''],
    [delayedOptions, '20.125', '60.375'],
    [engine.compileSource(zeroes).options, '0', '0'],
  ]) {
    const markup = renderToStaticMarkup(
      createElement(SettingsDialog, { options, onApply() {}, onClose() {} }),
    );
    assert.doesNotMatch(markup, /Starting party Fons|setting-start_fons/);
    assert.doesNotMatch(markup, /chart-note/);
    for (const name of ['duration', 'input_delay', 'swap_delay', 'stop']) {
      assert.match(
        markup,
        new RegExp(
          `for="setting-${name}" aria-describedby="setting-${name}-help" tabindex="0">[^<]+<span class="settings-help-icon" aria-hidden="true">\\?</span>`,
        ),
      );
      assert.match(markup, new RegExp(`id="setting-${name}-help" role="tooltip"`));
    }
    assert.equal(markup.match(/id="setting-input_delay"[^>]*value="([^"]*)"/)?.[1], input);
    assert.equal(markup.match(/id="setting-swap_delay"[^>]*value="([^"]*)"/)?.[1], swap);
  }
  assert.equal(
    engine.editOptions(delayed, { swap_delay: await optionInput('swap_delay', '') }),
    delayed.replace('swap_delay=60.375ms', ''),
  );
  assert.equal(
    engine.editOptions(delayed, { input_delay: await optionInput('input_delay', '') }),
    delayed.replace('input_delay=20.125ms', ''),
  );
  assert.equal(
    engine.editOptions(delayed, {
      input_delay: await optionInput('input_delay', ''),
      swap_delay: await optionInput('swap_delay', ''),
    }),
    delayed.replace('input_delay=20.125ms swap_delay=60.375ms', ' '),
  );
  await assert.rejects(optionInput('swap_delay', '-1'));
  await assert.rejects(optionInput('swap_delay', '0.0001'));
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
