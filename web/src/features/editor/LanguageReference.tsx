import { getPresetSource } from '../../domain/presets';

export function LanguageReference() {
  return (
    <>
      <p>
        Declare options, builds, targets and the initial active character, then write the rotation.
      </p>
      <pre>{getPresetSource('language-reference')}</pre>
      <p>
        Actions include attack, skill, burst, swap, special (G), dash, arc, jump and plunge. Commas
        execute actions in order, and :N repeats an input. Off-field actions swap automatically.
        Sequential attack inputs use the character model.
      </p>
      <p>
        special enters aiming for Adler, Elyms, Nanally and Jiuyuan. attack then fires a shot. Dash,
        skill and burst exit aiming. Lacrimosa special deals damage and switches her persistent
        ranged/melee form. attack and burst follow that form.
      </p>
      <p>
        Time uses seconds by default and accepts s, ms and us. Use <code>delay(20ms)</code> for
        hesitation between button presses. Use <code>wait()</code> for an idle interval after the
        action completes. <code>wait_until()</code> waits until an absolute time. Set{' '}
        <code>rotation_timing=full_recovery</code> in options to wait for recovery between inputs.
      </p>
      <p>
        Variables use let or const, conditions use if/else, and loops use repeat, while or for let.
        Use <code>for i in 0..6</code> for counters 0 through 5 and <code>for i in 1..=6</code> for
        1 through 6. Numeric built-ins include min, max, clamp, abs, floor and ceil.
      </p>
      <p>
        Use the lowercase catalog identifier for each character, weapon and cartridge. Repeated add
        stats rows sum contributions. Percentage keys end in %, and cr%=0.3 adds 30 percentage
        points to critical rate. HP and Energy start full. The declaration parameter
        +params=[start_hp=1000,start_energy=20] changes those starting values. Use start_hp%=0.5 for
        half of final projected Max HP; the exact decimal ratio is multiplied once and floored, and
        a result below 1 HP is rejected. start_hp and start_hp% cannot be combined. awakening=3
        equals awakening=[1,2,3].
      </p>
      <p>
        ce%=0.12 adds 12 percentage points to Charge Efficiency. It scales character and equipment
        energy grants that support efficiency.
      </p>
      <p>
        Declare each dummy’s hp, def and resist%. Optional element fields such as psyche% override
        the common resistance. Read Cycle with <code>.mint.res.cycle</code> and assign it with{' '}
        <code>set mint.res.cycle = 100;</code>. Break a dummy with a Break profile using{' '}
        <code>set target.t0.break_gauge = 0;</code>.
      </p>
      <p>Ctrl+Enter runs, Ctrl+K opens action search, Ctrl+/ toggles comments, and Tab indents.</p>
    </>
  );
}
