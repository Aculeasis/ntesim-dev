import { useLayoutEffect, useRef, useState } from 'react';
import { Dialog } from '../../components/ui/Dialog';
import { GearPicker } from './GearPicker';
import { Artwork } from '../../components/ui/Artwork';
import { errorMessage } from '../../components/ui/format';
import { CATALOG } from '../../domain/catalog';
import type { ActorInspection, CharacterBuild, WeaponChoices } from '../../domain/contracts/script';
import { CharacterStats } from './CharacterStats';
import { ReferenceLink } from '../../components/ui/ReferenceLink';

export type BuildField = 'details' | 'level' | 'awakening' | 'talent' | 'weapon' | 'set';
export type EditCard = (actor: ActorInspection, field: BuildField) => void;

function NumberInput({
  label,
  name,
  value,
  focus = false,
  max = 10,
  cap = false,
}: {
  label: string;
  name: string;
  value: number;
  focus?: boolean;
  max?: number;
  cap?: boolean;
}) {
  const [text, update] = useState(String(value));
  const min = cap ? 20 : 1;
  const levels = max === 80;
  const step = (amount: number) =>
    update(String(Math.max(min, Math.min(max, Number(text) + amount))));
  return (
    <div className="build-number">
      <label htmlFor={'build-' + name}>{label}</label>
      <div className={levels ? 'level-stepper' : undefined}>
        {levels && (
          <button
            type="button"
            aria-label={label + ' minus 10'}
            disabled={Number(text) <= min}
            onClick={() => step(-10)}
          >
            −
          </button>
        )}
        <input
          id={'build-' + name}
          name={name}
          type="number"
          step={cap ? 10 : 1}
          required
          min={min}
          max={max}
          value={text}
          onChange={(e) => update(e.target.valueAsNumber > max ? String(max) : e.target.value)}
          onKeyDown={(e) => {
            if (levels && (e.key === 'ArrowUp' || e.key === 'ArrowDown')) {
              e.preventDefault();
              step(e.key === 'ArrowUp' ? 10 : -10);
            }
          }}
          data-focus={focus}
        />
        {levels && (
          <button
            type="button"
            aria-label={label + ' plus 10'}
            disabled={Number(text) >= max}
            onClick={() => step(10)}
          >
            +
          </button>
        )}
      </div>
    </div>
  );
}
export function BuildDialog({
  actor: a,
  field,
  onApply,
  weaponChoices,
  onNavigate,
  onClose,
}: {
  actor: ActorInspection;
  field: BuildField;
  onApply: (build: CharacterBuild) => void;
  weaponChoices: (slot: number) => WeaponChoices;
  onClose: () => void;
  onNavigate: () => void;
}) {
  const character = CATALOG.characters.find((c) => c.id === a.character_id);
  const [weapon, setWeapon] = useState(a.weapon?.id ?? '');
  const [set, setSet] = useState(a.set?.id ?? '');
  const [error, setError] = useState('');
  const [details, showDetails] = useState(field === 'details');
  const [nodes, selectNodes] = useState(a.awakening);
  const cat = weapon === 'weapon:fork_mamen';
  const formRef = useRef<HTMLFormElement>(null);
  useLayoutEffect(() => {
    formRef.current?.querySelector<HTMLElement>('[data-focus="true"]')?.focus();
  }, []);
  function apply(form: HTMLFormElement) {
    const data = new FormData(form);
    const get = (key: string) => Number(data.get(key));
    try {
      if (cat && data.get('fons') && !Number.isSafeInteger(get('fons')))
        throw new Error('Fons must be a safe integer.');
      onApply({
        slot: a.slot,
        level: get('level'),
        max_level: get('cap'),
        awakening: nodes,
        talent_levels: [get('normal'), get('skill'), get('ultimate')],
        purchased_qte_level: get('qte'),
        weapon: weapon
          ? {
              id: weapon,
              level: get('weaponLevel'),
              max_level: get('weaponCap'),
              refinement: get('refine'),
              ...(cat && data.get('fons') ? { fons: get('fons') } : {}),
            }
          : null,
        set: set ? { id: set, count: get('count') } : null,
      });
      onClose();
    } catch (e) {
      setError(errorMessage(e));
    }
  }
  return (
    <Dialog id="build-dialog" title={character?.name ?? a.character_id} onClose={onClose}>
      <div className="build-heading">
        <Artwork category="characters" id={character?.slug} alt="" />
        <div>
          <strong>
            {character?.element} · A{a.awakening.length} · Lvl {a.level}
          </strong>
          <p>
            Added stats stay as written.{' '}
            <button
              className="text-button"
              onClick={() => {
                onClose();
                requestAnimationFrame(onNavigate);
              }}
            >
              Go to line {a.loc.line}
            </button>
          </p>
        </div>
      </div>
      <div className="build-tabs">
        <button aria-pressed={!details} onClick={() => showDetails(false)}>
          Edit build
        </button>
        <button aria-pressed={details} onClick={() => showDetails(true)}>
          Current stats
        </button>
        <ReferenceLink section="characters-and-equipment">Build guide</ReferenceLink>
      </div>
      {details && (
        <div className="build-stats">
          <CharacterStats actor={a} mode="total" />
          <CharacterStats actor={a} mode="equipment" />
        </div>
      )}
      <form
        ref={formRef}
        hidden={details}
        onSubmit={(e) => {
          e.preventDefault();
          apply(e.currentTarget);
        }}
        onChange={() => setError('')}
      >
        <div className="build-fields">
          <NumberInput
            max={80}
            name="level"
            label="Level"
            value={a.level}
            focus={field === 'level'}
          />
          <NumberInput max={80} cap name="cap" label="Level cap" value={a.max_level ?? a.level} />
          <fieldset>
            <legend>Awakening · A{nodes.length}</legend>
            {[1, 2, 3, 4, 5, 6].map((n) => (
              <label key={n}>
                <input
                  type="checkbox"
                  checked={nodes.includes(n)}
                  data-focus={field === 'awakening' && n === 1}
                  onChange={(e) =>
                    selectNodes(e.target.checked ? [...nodes, n] : nodes.filter((x) => x !== n))
                  }
                />
                {n}
              </label>
            ))}
          </fieldset>
          <NumberInput
            name="normal"
            label="Normal"
            value={a.talent_levels[0]}
            focus={field === 'talent'}
          />
          <NumberInput name="skill" label="Skill" value={a.talent_levels[1]} />
          <NumberInput name="ultimate" label="Ultimate" value={a.talent_levels[2]} />
          <NumberInput name="qte" label="QTE" value={a.purchased_qte_level} />
        </div>
        <div className="build-fields build-weapon">
          <GearPicker
            kind="weapons"
            weaponChoices={() => weaponChoices(a.slot)}
            value={weapon}
            onChange={(id) => {
              setWeapon(id);
              setError('');
            }}
            focus={field === 'weapon'}
          />
          {weapon && (
            <>
              <NumberInput
                max={5}
                name="refine"
                label="Refinement"
                value={a.weapon?.refinement ?? 1}
              />
              <NumberInput
                max={80}
                name="weaponLevel"
                label="Weapon level"
                value={a.weapon?.level ?? 80}
              />
              <NumberInput
                max={80}
                cap
                name="weaponCap"
                label="Weapon cap"
                value={a.weapon?.max_level ?? 80}
              />
              {cat && (
                <label className="gear-field">
                  Fons
                  <input
                    type="number"
                    name="fons"
                    min={0}
                    step={1}
                    defaultValue={a.weapon?.fons}
                    placeholder="Unspecified"
                  />
                </label>
              )}
            </>
          )}
        </div>
        <div className="build-fields">
          <GearPicker
            kind="sets"
            value={set}
            onChange={(id) => {
              setSet(id);
              setError('');
            }}
            focus={field === 'set'}
          />
          {set && (
            <label>
              Pieces
              <select
                name="count"
                required
                defaultValue={a.set && ![2, 4].includes(a.set.count) ? '' : (a.set?.count ?? 4)}
              >
                {a.set && ![2, 4].includes(a.set.count) && (
                  <option value="" disabled>
                    Choose
                  </option>
                )}
                <option value="2">2</option>
                <option value="4">4</option>
              </select>
            </label>
          )}
        </div>
        <div className="build-submit">
          {error && <p role="alert">{error}</p>}
          <button type="button" onClick={onClose}>
            Cancel
          </button>
          <button className="run-button">Apply to script</button>
        </div>
      </form>
    </Dialog>
  );
}
