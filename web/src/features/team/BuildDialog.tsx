import { tr } from '../../domain/locale';
import { useLayoutEffect, useRef, useState } from 'react';
import { Dialog } from '../../components/ui/Dialog';
import { AddedStats, readAdditions } from './AddedStats';
import { LevelFields, NumberInput } from './BuildNumbers';
import { GearPicker } from './GearPicker';
import { Artwork } from '../../components/ui/Artwork';
import { errorMessage } from '../../components/ui/format';
import { CATALOG } from '../../domain/catalog';
import type { ActorInspection, CharacterBuild, WeaponChoices } from '../../domain/contracts/script';
import { CharacterStats } from './CharacterStats';
import { ReferenceLink } from '../../components/ui/ReferenceLink';

export type BuildField = 'details' | 'level' | 'awakening' | 'talent' | 'weapon' | 'set';
export type EditCard = (actor: ActorInspection, field: BuildField) => void;

export function BuildDialog({
  actor: a,
  field,
  onApply,
  onPreview,
  weaponChoices,
  onNavigate,
  onClose,
}: {
  actor: ActorInspection;
  field: BuildField;
  onApply: (build: CharacterBuild) => void;
  onPreview: (build: CharacterBuild) => ActorInspection;
  weaponChoices: (slot: number) => WeaponChoices;
  onClose: () => void;
  onNavigate: () => void;
}) {
  const character = CATALOG.characters.find((c) => c.id === a.character_id);
  const [weapon, setWeapon] = useState(a.weapon?.id ?? '');
  const [set, setSet] = useState(a.set?.id ?? '');
  const [error, setError] = useState('');
  const clearError = () => setError('');
  const [preview, showStats] = useState(field === 'details' ? a : null);
  const [nodes, selectNodes] = useState(a.awakening);
  const zero = a.character_id === 'character:1046';
  const cat = weapon === 'weapon:fork_mamen';
  const formRef = useRef<HTMLFormElement>(null);
  useLayoutEffect(() => {
    formRef.current?.querySelector<HTMLElement>('[data-focus="true"]')?.focus();
  }, []);
  function submit(form: HTMLFormElement, previewOnly = false) {
    if (!form.reportValidity()) return;
    const data = new FormData(form);
    const get = (key: string) => Number(data.get(key));
    try {
      if (cat && data.get('fons') && !Number.isSafeInteger(get('fons')))
        throw new Error(tr('Enter Fons as a whole number up to 9,007,199,254,740,991.'));
      const gender = data.get('gender');
      const build: CharacterBuild = {
        ...(zero && (gender === 'female' || (gender === 'male' && a.gender)) ? { gender } : {}),
        slot: a.slot,
        additive_stats: readAdditions(data),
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
      };
      if (previewOnly) {
        showStats(onPreview(build));
        clearError();
      } else {
        onApply(build);
        onClose();
      }
    } catch (e) {
      setError(errorMessage(e));
    }
  }
  return (
    <Dialog
      id="build-dialog"
      title={character?.name ?? a.character_id}
      customHeading
      onClose={onClose}
    >
      <div className="dialog-heading build-heading">
        <Artwork category="characters" id={character?.slug} alt="" />
        <div>
          <h2 id="build-dialog-title">{character?.name ?? a.character_id}</h2>
          <span>
            {character && tr(character.element)} · A{nodes.length}{' '}
            <span className="build-preview-level" aria-hidden={!preview}>
              {tr('· Lvl {0}', preview?.level ?? a.level)}
            </span>
          </span>
        </div>
        <button
          className="text-button"
          onClick={() => {
            onClose();
            requestAnimationFrame(onNavigate);
          }}
        >
          {tr('Go to line') + ' '}
          {a.loc.line}
        </button>
        <button onClick={onClose}>{tr('Close')}</button>
      </div>
      <div className="build-tabs">
        <button
          aria-pressed={!preview}
          onClick={() => {
            showStats(null);
            formRef.current?.scrollTo(0, 0);
          }}
        >
          {tr('Edit build')}
        </button>
        <button
          aria-pressed={!!preview}
          onClick={() => {
            if (!preview && formRef.current) submit(formRef.current, true);
          }}
        >
          {tr('Stats')}
        </button>
        <ReferenceLink section="characters-and-equipment">{tr('Build guide')}</ReferenceLink>
      </div>
      {preview && (
        <div className="build-stats">
          <CharacterStats actor={preview} baseline={a} />
        </div>
      )}
      <form
        id="build-form"
        ref={formRef}
        inert={!!preview}
        onSubmit={(e) => {
          e.preventDefault();
          submit(e.currentTarget);
        }}
        onChange={clearError}
      >
        <div className="build-fields">
          <LevelFields
            onEdit={clearError}
            level={a.level}
            cap={a.max_level ?? a.level}
            focus={field === 'level'}
          />
          <fieldset>
            <legend>
              {tr('Awakening · A')}
              {nodes.length}
            </legend>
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
        </div>
        <div className={zero ? 'build-fields build-talents-zero' : 'build-fields'}>
          {zero && (
            <label>
              {tr('Gender')}
              <select name="gender" defaultValue={a.gender ?? 'male'}>
                <option value="male">{tr('Male')}</option>
                <option value="female">{tr('Female')}</option>
              </select>
            </label>
          )}
          <NumberInput
            name="normal"
            label={tr('Normal')}
            value={a.talent_levels[0]}
            focus={field === 'talent'}
          />
          <NumberInput name="skill" label={tr('Skill')} value={a.talent_levels[1]} />
          <NumberInput name="ultimate" label={tr('Ultimate')} value={a.talent_levels[2]} />
          <NumberInput name="qte" label="QTE" value={a.purchased_qte_level} />
        </div>
        <div className="build-fields build-gear">
          <GearPicker
            kind="weapons"
            weaponChoices={() => weaponChoices(a.slot)}
            value={weapon}
            onChange={(id) => {
              setWeapon(id);
              clearError();
            }}
            focus={field === 'weapon'}
          />
          {weapon && (
            <>
              <NumberInput
                max={5}
                name="refine"
                label={tr('Refinement')}
                value={a.weapon?.refinement ?? 1}
              />
              <LevelFields
                weapon
                onEdit={clearError}
                level={a.weapon?.level ?? 80}
                cap={a.weapon?.max_level ?? 80}
              />
              {cat && (
                <label className="gear-field">
                  {tr('Fons')}
                  <input
                    type="number"
                    name="fons"
                    min={0}
                    step={1}
                    defaultValue={a.weapon?.fons}
                    placeholder={tr('Unspecified')}
                  />
                </label>
              )}
            </>
          )}
        </div>
        <div className="build-fields build-gear">
          <GearPicker
            kind="sets"
            value={set}
            onChange={(id) => {
              setSet(id);
              clearError();
            }}
            focus={field === 'set'}
          />
          {set && (
            <label>
              {tr('Pieces')}
              <select
                name="count"
                required
                defaultValue={a.set && ![2, 4].includes(a.set.count) ? '' : (a.set?.count ?? 4)}
              >
                {a.set && ![2, 4].includes(a.set.count) && (
                  <option value="" disabled>
                    {tr('Choose')}
                  </option>
                )}
                <option value="2">2</option>
                <option value="4">4</option>
              </select>
            </label>
          )}
        </div>
        <AddedStats values={a.additive_stats} />
      </form>
      <div className="build-submit">
        {error && <p role="alert">{error}</p>}
        <button type="button" onClick={onClose}>
          {tr('Cancel')}
        </button>
        <button className="run-button" form="build-form">
          {tr('Apply to script')}
        </button>
      </div>
    </Dialog>
  );
}
