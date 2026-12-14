import { ReferenceIcon, ReferenceLink } from '../../components/ui/ReferenceLink';
import { useState, type ReactNode } from 'react';
import type { OptionValue } from '../../domain/contracts/display';
import type { CompiledOptions } from '../../domain/contracts/script';
import { Dialog } from '../../components/ui/Dialog';
import { errorMessage } from '../../components/ui/format';
import { optionInput } from './option-input';

const delayHelp = (
  <>
    Use <code>delay()</code> for a single late press or <code>wait()</code> for an idle interval
    after the action completes. Leave the field empty to remove this option.
  </>
);
const fields = [
  ['iteration', 'Iterations'],
  ['seed', 'Seed'],
  ['duration', 'Duration (seconds)'],
  ['rotation_timing', 'Rotation timing'],
  ['input_delay', 'Input delay (ms)'],
  ['swap_delay', 'Swap delay (ms)'],
  ['stop', 'Stop policy'],
  ['puka', 'Puka Boot Camp'],
];
const help: Record<string, ReactNode> = {
  iteration: 'Number of trials. Each trial starts from the same configuration.',
  seed: 'First trial seed. Subsequent trials use consecutive seeds.',
  rotation_timing: 'Full recovery waits for the full action recovery before the next input.',
  duration: 'Duration is optional in Victory mode.',
  input_delay: <>Applies to presses other than switches, after the first press. {delayHelp}</>,
  swap_delay: <>Applies to explicit and implicit switches, after the first press. {delayHelp}</>,
  stop: 'Victory mode uses the actual fight length.',
  puka: 'Team level from 0 to 20. Zero grants no bonuses. Leave blank to remove the option.',
};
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
    input_delay: options.input_delay_specified ? formatDelay(options.input_delay_us) : '',
    swap_delay: options.swap_delay_specified ? formatDelay(options.swap_delay_us) : '',
    stop: options.stop,
    puka: String(options.puka ?? ''),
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
      <form
        onSubmit={(event) => {
          event.preventDefault();
          void apply();
        }}
      >
        <div className="settings-grid">
          {fields.map(([k, label]) => {
            const id = 'setting-' + k;
            const helpId = help[k] ? id + '-help' : undefined;
            return (
              <div className="settings-field" key={k}>
                <label htmlFor={id} aria-describedby={helpId} tabIndex={helpId ? 0 : undefined}>
                  {label}
                  {helpId && (
                    <span className="settings-help-icon" aria-hidden="true">
                      ?
                    </span>
                  )}
                </label>
                {choices[k] ? (
                  <select
                    id={id}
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
                    id={id}
                    min={k === 'iteration' ? 1 : 0}
                    max={k === 'puka' ? 20 : undefined}
                    step={k === 'iteration' || k === 'seed' || k === 'puka' ? 1 : 'any'}
                    value={values[k]}
                    onChange={(e) => setValues({ ...values, [k]: e.target.value })}
                  />
                )}
                {helpId && (
                  <div className="settings-tooltip" id={helpId} role="tooltip">
                    {help[k]}
                  </div>
                )}
              </div>
            );
          })}
        </div>
        <p id="settings-error" role="alert">
          {error}
        </p>
        <div className="settings-actions">
          <button id="apply-settings" className="run-button" type="submit">
            Apply to config
          </button>
          <ReferenceLink section="options">
            <ReferenceIcon size={17} />
            Options guide
          </ReferenceLink>
        </div>
      </form>
    </Dialog>
  );
}
