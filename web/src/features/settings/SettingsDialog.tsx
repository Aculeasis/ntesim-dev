import { useState } from 'react';
import type { OptionValue } from '../../domain/contracts/display';
import type { CompiledOptions } from '../../domain/contracts/script';
import { Dialog } from '../../components/ui/Dialog';
import { errorMessage } from '../../components/ui/format';
import { optionInput } from './option-input';
const fields = [
  ['iteration', 'Iterations'],
  ['seed', 'Seed'],
  ['duration', 'Duration (seconds)'],
  ['rotation_timing', 'Rotation timing'],
  ['input_delay', 'Input delay (ms)'],
  ['swap_delay', 'Swap delay (ms)'],
  ['start_fons', 'Starting party Fons'],
  ['stop', 'Stop policy'],
];
const choices: Record<string, [string, string][]> = {
  rotation_timing: [
    ['normal', 'Normal'],
    ['full_recovery', 'Full recovery'],
  ],
  stop: [
    ['time', 'Time'],
    ['victory', 'Victory or end of rotation'],
  ],
};

function formatDelay(microseconds: number): string {
  const remainder = microseconds % 1000;
  const milliseconds = (microseconds - remainder) / 1000;
  const fraction = String(remainder).padStart(3, '0').replace(/0+$/, '');
  return fraction ? `${milliseconds}.${fraction}` : String(milliseconds);
}

export function SettingsDialog({
  options,
  onApply,
  onClose,
}: {
  options: CompiledOptions;
  onApply: (changes: Record<string, OptionValue>) => void;
  onClose: () => void;
}) {
  const [values, setValues] = useState<Record<string, string>>({
    iteration: String(options.trials),
    seed: String(options.seed),
    duration: options.duration_specified ? String(options.relative_duration_us / 1e6) : '',
    rotation_timing: options.rotation_timing ?? 'normal',
    input_delay: formatDelay(options.input_delay_us),
    swap_delay: formatDelay(options.swap_delay_us),
    start_fons: options.start_fons === null ? '' : String(options.start_fons),
    stop: options.stop,
  });
  const [error, setError] = useState('');
  const apply = async () => {
    try {
      const changes = Object.fromEntries(
        await Promise.all(fields.map(async ([k]) => [k, await optionInput(k, values[k])])),
      );
      onApply(changes);
      onClose();
    } catch (error) {
      setError(errorMessage(error));
    }
  };
  return (
    <Dialog id="settings-dialog" title="Settings" onClose={onClose}>
      <div className="settings-grid">
        {fields.map(([k, label]) => (
          <label key={k}>
            {label}
            {choices[k] ? (
              <select
                id={'setting-' + k}
                value={values[k]}
                onChange={(e) => setValues({ ...values, [k]: e.target.value })}
              >
                {choices[k].map(([v, label]) => (
                  <option key={v} value={v}>
                    {label}
                  </option>
                ))}
              </select>
            ) : (
              <input
                type="number"
                id={'setting-' + k}
                aria-describedby={
                  k === 'input_delay' || k === 'swap_delay' ? 'input-delay-help' : undefined
                }
                min={k === 'iteration' ? 1 : 0}
                step={k === 'iteration' || k === 'seed' ? 1 : 'any'}
                value={values[k]}
                onChange={(e) => setValues({ ...values, [k]: e.target.value })}
              />
            )}
          </label>
        ))}
      </div>
      <p className="chart-note" id="input-delay-help">
        Swap delay applies to explicit and implicit switches. Input delay applies to other presses.
        Both apply after the first press. Use <code>delay()</code> for a single late press or{' '}
        <code>wait()</code> for an idle interval after the action completes.
      </p>
      <p className="chart-note">Victory mode uses the actual fight length. Duration is optional.</p>
      <p id="settings-error" role="alert">
        {error}
      </p>
      <button id="apply-settings" className="run-button" onClick={apply}>
        Apply to config
      </button>
    </Dialog>
  );
}
