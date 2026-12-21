import assert from 'node:assert/strict';
import { buildReference } from '../reference';
import { siteTools, type SiteWorkspace } from '../src/app/siteTools';
import type { TrialResult } from '../src/domain/contracts/trials';
import { engine } from './native-compiler';

export async function checkSiteTools(result: TrialResult) {
  const source = result.compiled.input.source;
  const validate = (text: string) => engine.compileSource(text);
  const config = {
    ...validate(source),
    name: 'Current',
    draftRevision: 0,
    temporary: false,
    source,
    validate,
  };
  const outcome = { status: 'completed', result, failedTrial: null, failure: null } as const;
  const runs: (string | null)[] = [],
    copies: string[] = [];
  let state: SiteWorkspace = {
    config,
    run: { ...outcome, source, progress: 100 },
    busy: false,
    compare: async (baseline, candidates) => ({ baseline, candidates }),
    start: async (script, _, name) => {
      assert.equal(script, source);
      runs.push(name);
      return outcome;
    },
    write: (text) => {
      state.config = {
        ...config,
        ...validate(text),
        source: text,
        draftRevision: state.config.draftRevision + 1,
      };
    },
    openCopy: (text) => {
      copies.push(text);
      return true;
    },
  };
  const help = buildReference('# Guide\n\n## Options\n\nUse `iteration`.\n\n## Other', []);
  const tools = siteTools(() => state, help.content);
  const call = (name: string, input: unknown = {}) =>
    tools.find((t) => t.name === name)!.execute(input);
  assert.deepEqual(
    tools.filter((t) => !t.annotations.readOnlyHint).map((t) => t.name),
    ['run_simulation', 'edit_script', 'update_script', 'create_script'],
  );
  assert.deepEqual(await call('get_script_help', { section: 'options' }), {
    text: 'Options\n\nUse iteration.',
  });
  for (const input of [null, [], { source: 5 }, { source, replace: true }])
    assert.ok('error' in (await call('run_simulation', input)));
  assert.ok('error' in (await call('create_script')));
  for (const name of ['validate_script', 'run_simulation', 'create_script']) {
    const bad = await call(name, { source: '???' });
    assert.ok('diagnostics' in bad && Array.isArray(bad.diagnostics) && bad.diagnostics.length);
  }
  assert.deepEqual(await call('compare_scripts', { candidates: [source] }), {
    baseline: source,
    candidates: [source],
  });
  for (const candidates of [[], [42], source])
    assert.ok('error' in (await call('compare_scripts', { candidates })));
  state.engineIssue = 'Loading';
  assert.deepEqual(await call('validate_script', { source }), { error: 'Loading' });
  assert.deepEqual(await call('get_script'), { error: 'Loading' });
  state.engineIssue = undefined;
  const original = await call('get_script');
  assert.ok('revision' in original);
  const revision = original.revision;
  const edit = { find: 'wait(1)', replace: 'wait(2)' };
  for (const edits of [
    [],
    [null],
    [{ find: '', replace: '' }],
    [edit, { find: 'absent', replace: '' }],
    [{ find: 'mint', replace: '' }],
    [edit, { find: 'wait', replace: '' }],
  ]) {
    assert.ok('error' in (await call('edit_script', { revision, edits })));
  }
  assert.ok(
    'diagnostics' in
      (await call('edit_script', { revision, edits: [{ ...edit, replace: '???' }] })),
  );
  assert.ok('diagnostics' in (await call('update_script', { revision, source: '???' })));
  assert.equal(state.config.source, source);
  const changed = await call('edit_script', {
    revision,
    edits: [edit, { find: 'options', replace: '# $& 🦀\r\noptions' }],
  });
  assert.ok('revision' in changed && changed.revision !== revision);
  assert.equal(state.config.source, '# $& 🦀\r\n' + source.replace(edit.find, edit.replace));
  assert.ok('error' in (await call('update_script', { revision, source })));
  const restored = await call('update_script', { revision: changed.revision, source });
  assert.ok('revision' in restored && restored.revision !== revision);
  state.config.draftRevision++;
  assert.ok('error' in (await call('edit_script', { revision: restored.revision, edits: [edit] })));
  assert.equal(state.config.source, source);
  await call('run_simulation');
  state = { ...state, config: { ...config, source: '???', ...validate('???') } };
  const draft = await call('get_script');
  assert.ok('source' in draft && draft.source === '???');
  const current = await call('get_result');
  assert.ok(
    'source' in current &&
      current.source === source &&
      'matchesDraft' in current &&
      !current.matchesDraft,
  );
  const candidate = await call('run_simulation', { source });
  assert.ok('dps' in candidate);
  assert.deepEqual(candidate.dps, result.aggregate.metrics.dps);
  await call('create_script', { source });
  state.busy = true;
  for (const [name, args] of Object.entries({
    run_simulation: { source },
    edit_script: { revision, edits: [edit] },
    update_script: { revision, source },
    create_script: { source },
    compare_scripts: { candidates: [source] },
  }))
    assert.deepEqual(await call(name, args), { error: 'Studio is busy.' });
  assert.deepEqual(runs, ['Current', null]);
  assert.deepEqual(copies, [source]);
  for (const status of ['running', 'partial', 'stopped', 'failed'] as const) {
    state.run.status = status;
    assert.ok(!('dps' in (await call('get_result'))));
  }
  state.run = { ...state.run, status: 'completed', result: { ...result, partial: true } };
  assert.ok(!('damage' in (await call('get_result'))));
}
