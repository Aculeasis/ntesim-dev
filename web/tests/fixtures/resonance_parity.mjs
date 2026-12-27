import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { assertNativeParity } from '../native-suite.mjs';
import { createReplay } from '../../src/domain/replay/model.ts';

export async function verifyResonanceParity({ engine, simulate }) {
  const nativeCases = [];
  const characters = JSON.parse(
    readFileSync(new URL('../../src/generated/catalog.json', import.meta.url), 'utf8'),
  ).characters;
  for (const { slug } of characters) {
    for (const awakening of [0, 3]) {
      const { request } = engine.compileScript(`options iteration=1 duration=4 crit=fixed;
        ${slug} char lvl=80/80 awakening=${awakening} talent=1;
        target hp=100000000 def=0 resist%=0;
        active ${slug}; ${slug} attack;`);
      const report = await simulate(request);
      assert.ok(
        report.success && report.execution_completed && report.invariants_passed,
        `${slug} A${awakening}`,
      );
      nativeCases.push({ request, report });
      assert.equal(
        createReplay(request, report).stateAt(report.absolute_elapsed_us).hits,
        report.hits_settled,
      );
    }
  }
  assertNativeParity(nativeCases);
}
