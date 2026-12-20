import { wasmBytes as bytes } from './fixtures/wasm.ts';
import { nativeJson } from './fixtures/native.ts';
import assert from 'node:assert/strict';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';
import { NtesimWasm } from '../src/infrastructure/wasm/client.ts';
import { buildSearchItems } from '../src/features/editor/snippets.ts';
import { ScriptError } from '../src/infrastructure/wasm/script.ts';
import { validateRejectedAction } from '../src/domain/reports/rejection.ts';
import { nativeSourceFixtures } from './native_source_fixtures.mjs';
import { openWorker } from './fixtures/worker.mjs';

const { NtesimWasm: Universal } = createRequire(import.meta.url)('../../crates/wasm/js/ntesim.js');
const typed = await NtesimWasm.create(bytes);
const universal = await Universal.create(bytes);
assert.deepEqual(typed.version(), universal.version());
assert.match(typed.version().engine_source_sha256, /^[0-9a-f]{64}$/);
assert.equal(typeof typed.buildStartedAt(), 'string');
assert.ok(typed.buildStartedAt().length > 0);
assert.equal(typed.buildStartedAt(), universal.buildStartedAt());
assert.equal(typed.buildStartedAt(), typed.version().build_started_at);
const path = new URL('../../presets/studio/s1.nte', import.meta.url);
const source = readFileSync(path, 'utf8');
const compiled = typed.compileScript(source);
assert.deepEqual(compiled, universal.invoke('compile_script', { source }).data.compiled);
assert.equal(compiled.language, 'nte-gcsl-1');
assert.deepEqual(
  compiled.actionLocations.map(({ offset, length }) => source.slice(offset, offset + length)),
  ['attack', 'skill', 'burst', 'wait'],
);
assert.equal(compiled.request.actions.length, compiled.actionLocations.length);
assert.equal(typeof compiled.optionRanges[0].valueStart, 'number');
assert.deepEqual(typed.validateScript(source), []);
function compileNative(filename, expectedStatus = 0) {
  return nativeJson(['compile-script', filename], expectedStatus);
}
const native = compileNative(fileURLToPath(path));
assert.deepEqual(typed.compileSource(source), native);
assert.deepEqual(native, universal.invoke('compile_source', { source }).data);
const chunk = { compiled: native.compiled, start_offset: 0, count: 1 };
assert.deepEqual(universal.runSourceChunkBin(chunk, true), typed.runSourceChunkBin(chunk));
for (const item of buildSearchItems('cartridges')) {
  const inspection =
    typed.inspectScript(`options duration=4; mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
    ${item.code.replace('count=4', 'count=1')}
    target hp=100000000 def=0 resist%=0; active mint; mint attack;`);
  assert.deepEqual(inspection.diagnostics, [], item.name);
  assert.deepEqual(inspection.party.actors[0].set, { id: item.id, count: 1 });
}
const work = mkdtempSync(new URL('../../cache/dummy-indices-', import.meta.url));
try {
  const filename = join(work, 'index.nte');
  for (const [actor, declaration] of [
    ['mint', 'incoming mint at=1s damage=1000 source='],
    ['hathor', 'dummy proximity at=100ms in_proximity=true target='],
  ]) {
    for (const reference of ['0', 't0', '4294967296', '4294967295+1', 't4294967296']) {
      const input = `options duration=5;
${actor} char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
target hp=100000000 def=0 resist%=0; active ${actor};
${declaration}${reference};
${actor} attack;
`;
      writeFileSync(filename, input);
      const valid = reference === '0' || reference === 't0';
      const result = typed.compileSource(input);
      assert.deepEqual(result, compileNative(filename, valid ? 0 : 2), input);
      if (valid) {
        const request = result.compiled.request;
        const target =
          actor === 'mint'
            ? request.incoming_dummy_sources[0]
            : request.dummy_combat_events[0].target_index;
        assert.equal(target, 0);
      } else {
        assert.equal(result.compiled, null);
        assert.equal(result.diagnostics[0].message, "Unknown target 't4294967296'.");
      }
    }
  }
} finally {
  rmSync(work, { recursive: true, force: true });
}
const timedSource = `options stop=victory input_delay=60ms;
  nanally char lvl=80/80 awakening=0 talent=8,8,8 qte=8 start_energy=100;
  target hp=100000000 def=0 resist%=0; active nanally;
  nanally skill, burst[after=500ms];`;
assert.deepEqual(universal.invoke('validate_source', { source: timedSource }).data, []);
const timed = universal.invoke('run_script', { source: timedSource }).data.execution;
assert.equal(timed.occurrences[1].after_us, 500_000);
assert.equal(timed.occurrences[1].started_us, 500_000);
assert.deepEqual(timed.report, typed.simulateGame(timed.request));

for (const fixture of nativeSourceFixtures) {
  const livePath = new URL(`../../presets/native/${fixture}.nte`, import.meta.url);
  const liveSource = readFileSync(livePath, 'utf8');
  const liveCompiled = typed.compileSource(liveSource);
  if (fixture === 'intensity-control') {
    assert.equal(liveCompiled.compiled.request.actors[0].static_stats.cycle_intensity, '348/1');
    assert.equal(liveCompiled.compiled.request.actors[0].static_stats.break_intensity, '337/2');
  }
  assert.deepEqual(liveCompiled, compileNative(fileURLToPath(livePath)));
  assert.deepEqual(universal.invoke('validate_source', { source: liveSource }).data, []);
  const executed = universal.invoke('run_compiled_source', liveCompiled).data;
  assert.equal(executed.execution.report.execution_completed, true);
  assert.deepEqual(executed, universal.invoke('run_script', { source: liveSource }).data);
  assert.deepEqual(executed.execution.report, typed.simulateGame(executed.execution.request));
}
const resourceSource = `options stop=victory;
  shinku char lvl=80/80 awakening=[] talent=1,1,1 qte=1;
  mint char lvl=80/80 awakening=[] talent=1,1,1 qte=1;
  target hp=100000000 def=0 resist%=0; active shinku;
  set mint.res.cycle = 100; set shinku.res.menacing_gaze = 8;`;
const resourceExecution = universal.invoke('run_script', { source: resourceSource }).data.execution;
assert.equal(resourceExecution.report.execution_completed, true);
assert.deepEqual(
  resourceExecution.occurrences.map(({ kind }) => kind),
  ['set_cycle_energy', 'set_menacing_gaze'],
);
assert.deepEqual(resourceExecution.report, typed.simulateGame(resourceExecution.request));
const rejectedResource = universal.invoke('run_script', {
  source: resourceSource.replace('active shinku;', 'active mint;'),
}).data.execution;
assert.equal(rejectedResource.report.rejected_action.actor_index, 0);
assert.match(rejectedResource.diagnostic.message, /requires A3/);
validateRejectedAction(rejectedResource.request, rejectedResource.report);
const inspection = typed.inspectScript(source);
assert.deepEqual(inspection.party, native.party);
assert.deepEqual(inspection.diagnostics, []);
const envelope = { action: 'inspect_script', payload: { source } };
assert.deepEqual(universal.call('invoke', envelope), universal.call('invoke', envelope, true));
assert.deepEqual(nativeJson(['inspect-script', fileURLToPath(path)]), inspection);
const invalidRotation = source.replace(/# Rotation[\s\S]*/, 'wait(-1);');
const failed = universal.invoke('compile_script', { source: invalidRotation }).data;
assert.equal(failed.compiled, null);
assert.deepEqual(failed.party, inspection.party);
assert.ok(failed.diagnostics.length > 0);
assert.deepEqual(
  universal.invoke('inspect_script', { source: invalidRotation }).data.party,
  inspection.party,
);
const diagnostics = typed.validateScript('options duration=1; wait(1 2);');
assert.equal(diagnostics[0].code, 'syntax');
assert.equal(typeof diagnostics[0].loc.length, 'number');
const unicodeError = '# 🦀\r\noptions duration=10;\r\nwait(1 2);';
const located = universal.invoke('inspect_script', { source: unicodeError }).data;
assert.equal(located.party, null);
assert.deepEqual(located.diagnostics[0].loc, { line: 3, column: 8, offset: 35, length: 1 });
assert.throws(
  () => typed.compileScript('options duration=1; wait(1 2);'),
  (error) =>
    error instanceof ScriptError && error.code === 'syntax' && error.line === 1 && error.length > 0,
);
const request = compiled.request;
assert.deepEqual(typed.simulateGame(request), universal.simulateGame(request));
assert.throws(() => typed.simulateGame({ schema_version: 1 }), /wasm error/);

const legacy = [
  ['SIMULATE_ROTATION', 'simulate_rotation', 'simulateRotation'],
  ['RUN_BATCH', 'run_batch', 'runBatch'],
  ['VERIFY_TABULAR', 'verify_tabular', 'verifyTabular'],
  ['ENUMERATE_COMPOSITIONS', 'enumerate_compositions', 'enumerateCompositions'],
];
const worker = openWorker();
try {
  for (const [command, action, method] of legacy) {
    assert.equal(method in typed, false);
    assert.equal(method in universal, false);
    for (const json of [false, true]) {
      for (const name of [action, `ntesim_wasm_${action}`]) {
        assert.throws(() => universal.call(name, {}, json), /unsupported action/);
      }
      assert.throws(
        () => universal.call('invoke', { action, payload: {} }, json),
        /unsupported action/,
      );
      for (const [operation, payload] of [
        [action, {}],
        ['invoke', { action, payload: {} }],
      ]) {
        assert.deepEqual(
          universal.bindings.transport_bytes(
            operation,
            new TextEncoder().encode(JSON.stringify(payload)),
            json,
          ),
          universal.responseBytes(operation, payload, json),
        );
      }
    }
    const rejected = await worker.request(command, {});
    assert.equal(rejected.type, 'ERROR');
    assert.match(rejected.error, /Unsupported worker request type/);
    const invoked = await worker.request('INVOKE', { action, payload: {} });
    assert.equal(invoked.type, 'ERROR');
    assert.match(invoked.error, /unsupported action/);
  }
  assert.deepEqual(await worker.success('VERSION'), typed.version());
} finally {
  await worker.terminate();
}
