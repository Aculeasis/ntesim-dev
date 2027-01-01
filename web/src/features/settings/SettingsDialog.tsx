import { tr } from '../../domain/locale';
import { ReferenceIcon, ReferenceLink } from '../../components/ui/ReferenceLink';
import { useLayoutEffect, useRef, useState, type ReactNode } from 'react';
import type { OptionValue } from '../../domain/contracts/display';
import type { CompiledOptions } from '../../domain/contracts/script';
import { Dialog } from '../../components/ui/Dialog';
import { errorMessage } from '../../components/ui/format';
import { loadEngine } from '../../infrastructure/wasm/load';

function optionError(field: string, cause: unknown) {
  const message = errorMessage(cause);
  // The engine requires whole microseconds, while the form accepts fractional ms and s.
  if (message === 'Expected an integer.') {
    if (field === 'input_delay' || field === 'swap_delay')
      return tr('Use up to 3 decimal places in milliseconds, for example 20.125.');
    if (field === 'duration')
      return tr('Use up to 6 decimal places in seconds, for example 1.000001.');
  }
  return message;
}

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
  const form = useRef<HTMLFormElement>(null);
  const [constrained, setConstrained] = useState(false);
  useLayoutEffect(() => {
    const content = form.current!;
    const dialog = content.closest('dialog')!;
    const observer = new ResizeObserver(() =>
      setConstrained(dialog.scrollHeight > dialog.clientHeight),
    );
    observer.observe(dialog);
    observer.observe(content);
    return () => observer.disconnect();
  }, []);
  const delayHelp = (
    <>
      {tr('An exact press such as burst[after=300ms] replaces this delay.') + ' '}
      {tr('Use') + ' '}
      <code>delay()</code>
      {' ' + tr('for a single late press or') + ' '}
      <code>wait()</code>
      {' ' +
        tr(
          'for an idle interval after the action completes. Leave the field empty to remove this option.',
        )}
    </>
  );
  const fields = [
    ['iteration', tr('Iterations')],
    ['seed', tr('Seed')],
    ['duration', tr('Duration (seconds)')],
    ['input_delay', tr('Input delay (ms)')],
    ['swap_delay', tr('Swap delay (ms)')],
    ['strict', tr('Blocked actions')],
    ['stop', tr('Stop policy')],
    ['puka', tr('Puka Boot Camp')],
  ];
  const help: Record<string, ReactNode> = {
    iteration: tr('Number of trials. Each trial starts from the same configuration.'),
    seed: tr('First trial seed. Subsequent trials use consecutive seeds.'),
    duration: tr('Duration is optional in Victory mode.'),
    input_delay: (
      <>
        {tr('Applies to presses other than switches, after the first press.') + ' '}
        {delayHelp}
      </>
    ),
    swap_delay: (
      <>
        {tr('Applies to explicit and implicit switches, after the first press.') + ' '}
        {delayHelp}
      </>
    ),
    strict: tr(
      'Strict stops at a blocked input. Relaxed waits for recovery or skips unavailable actions and records warnings. With random crit, Relaxed also allows and reports CRIT Rate above 100%.',
    ),
    stop: tr('Victory mode uses the actual fight length.'),
    puka: tr('Team level from 0 to 20. Zero grants no bonuses. Leave blank to remove the option.'),
  };
  const choices: Record<string, [string, string][]> = {
    strict: [
      ['true', tr('Strict')],
      ['false', tr('Relaxed')],
    ],
    stop: [
      ['time', tr('Time')],
      ['victory', tr('Victory or end of rotation')],
    ],
  };

  const [values, setValues] = useState<Record<string, string>>({
    iteration: String(options.trials),
    seed: String(options.seed),
    duration: options.duration_specified ? String(options.relative_duration_us / 1e6) : '',
    input_delay: options.input_delay_specified ? formatDelay(options.input_delay_us) : '',
    swap_delay: options.swap_delay_specified ? formatDelay(options.swap_delay_us) : '',
    strict: String(options.strict ?? true),
    stop: options.stop,
    puka: String(options.puka ?? ''),
  });
  const [error, setError] = useState<{ field?: string; message: string }>();
  const apply = async () => {
    const changes: Record<string, OptionValue> = {};
    for (const [field] of fields) {
      try {
        changes[field] = (await loadEngine()).parseOptionInput(field, values[field]);
      } catch (cause) {
        setError({ field, message: optionError(field, cause) });
        document.getElementById('setting-' + field)?.focus();
        return;
      }
    }
    try {
      onApply(changes);
      onClose();
    } catch (cause) {
      setError({ message: tr('Could not apply settings. {0}', errorMessage(cause)) });
    }
  };
  return (
    <Dialog id="settings-dialog" title={tr('Settings')} onClose={onClose}>
      <form
        ref={form}
        onSubmit={(event) => {
          event.preventDefault();
          void apply();
        }}
      >
        <div className="settings-grid">
          {fields.map(([k, label]) => {
            const id = 'setting-' + k;
            const helpId = help[k] ? id + '-help' : undefined;
            const invalid = error?.field === k;
            const control = {
              id,
              value: values[k],
              'aria-invalid': invalid || undefined,
              'aria-describedby': invalid ? id + '-error' : undefined,
              onChange: (event: React.ChangeEvent<HTMLInputElement | HTMLSelectElement>) => {
                if (invalid || !error?.field) setError(undefined);
                setValues({ ...values, [k]: event.target.value });
              },
            };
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
                  <select {...control}>
                    {choices[k].map(([v, label]) => (
                      <option key={v} value={v}>
                        {label}
                      </option>
                    ))}
                  </select>
                ) : (
                  <input
                    type="number"
                    {...control}
                    required={k === 'iteration' || k === 'seed'}
                    min={k === 'iteration' ? 1 : 0}
                    max={k === 'puka' ? 20 : undefined}
                    step={k === 'iteration' || k === 'seed' || k === 'puka' ? 1 : 'any'}
                  />
                )}
                {invalid && (
                  <span role="alert" id={id + '-error'}>
                    {error.message}
                  </span>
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
          {!error?.field && error?.message}
        </p>
        <div className="settings-actions">
          <button id="apply-settings" className="run-button" type="submit">
            {constrained ? tr('Apply to script') : tr('Apply to config')}
          </button>
          <ReferenceLink section="options">
            <ReferenceIcon size={17} />
            {tr('Options guide')}
          </ReferenceLink>
        </div>
      </form>
    </Dialog>
  );
}
