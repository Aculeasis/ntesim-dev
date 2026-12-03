import assert from 'node:assert/strict';
import { validateTargetStatuses } from '../src/domain/reports/validation-support.ts';

const request = { actors: [{ slot: 0 }] };
const validateReduction = (reduction) =>
  validateTargetStatuses(request, [
    {
      statuses: [
        {
          id: 'test_reduction',
          source_actor_index: 0,
          clock_basis: { kind: 'world' },
          expires_at_us: 1,
          stacks: 1,
          resistance_reductions: { cosmos: reduction },
        },
      ],
    },
  ]);
const firstOutOfRange = 1n << 128n;
assert.doesNotThrow(() => validateReduction(`1/${firstOutOfRange - 1n}`));
for (const reduction of [`1/${firstOutOfRange}`, `${'1'.repeat(40)}/1`]) {
  assert.throws(() => validateReduction(reduction), /report fraction/i);
}
