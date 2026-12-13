import type { TrialSample } from '../../domain/contracts/trials';
import { validateSnapshot, type Snapshot, type Summary } from '../../domain/reports/comparison';
import { object } from './object';

// Keep the operation order used by Rust's Measurements::sample.
const relativeDps = (damage: number, us: number) => damage / (us / 1e6);
const validTime = (us: unknown): us is number =>
  typeof us === 'number' && Number.isSafeInteger(us) && us > 0;

function storedSamples({ damage, dps }: Snapshot['samples'], trials: readonly TrialSample[]) {
  const first = trials[0].relative_elapsed_us;
  let fixed = true;
  for (let i = 0; i < trials.length; i++) {
    const us = trials[i].relative_elapsed_us;
    // Keep explicit rates whenever the elapsed time cannot reproduce them exactly.
    if (!validTime(us) || !Object.is(relativeDps(damage[i], us), dps[i])) return { damage, dps };
    if (us !== first) fixed = false;
  }
  return { damage, relativeUs: fixed ? first : trials.map((trial) => trial.relative_elapsed_us) };
}

export function encodeComparisonRecord(item: Snapshot, trials: readonly TrialSample[]) {
  if (trials.length !== item.summary.count) throw new Error('Comparison trial count mismatch.');
  const samples = storedSamples(item.samples, trials);
  return new TextEncoder().encode(JSON.stringify({ ...item, samples }));
}

export function decodeComparisonRecord(bytes: Uint8Array, expected: Summary): Snapshot {
  const value = object(JSON.parse(new TextDecoder('utf-8', { fatal: true }).decode(bytes)));
  const samples = object(value.samples);
  if (Object.hasOwn(samples, 'relativeUs')) {
    const { damage, relativeUs } = samples;
    if (
      Object.hasOwn(samples, 'dps') ||
      !Array.isArray(damage) ||
      damage.length !== expected.count ||
      (Array.isArray(relativeUs)
        ? relativeUs.length !== expected.count || !relativeUs.every(validTime)
        : !validTime(relativeUs))
    ) {
      throw new Error('Invalid comparison samples. Select another run.');
    }
    value.samples = {
      damage,
      dps: damage.map((n: number, i: number) =>
        relativeDps(n, Array.isArray(relativeUs) ? relativeUs[i] : relativeUs),
      ),
    };
  }
  return validateSnapshot(value, expected);
}
