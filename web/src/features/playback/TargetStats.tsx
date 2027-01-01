import { tr } from '../../domain/locale';
import type { Target } from '../../domain/contracts/target';
import type { ScenarioReport } from '../../domain/contracts/report';
import type { ExactFraction } from '../../domain/contracts/ratio';
import { resistanceChannels } from '../../domain/elements';
import { fraction } from '../../domain/reports/statistics';
import { Stat } from './CombatStats';
import type { effects } from './inspection';

type TargetStatsProps = {
  input: Target;
  live: ScenarioReport['final_target_states'][number];
  initialAttack?: ExactFraction;
  parts: ReturnType<typeof effects>['parts'];
};

const sum = (values: number[]) => values.reduce((total, value) => total + value, 0);

export function targetDefense({ input, live, parts }: TargetStatsProps) {
  const defense = parts(
    'def_percent_reduction',
    -(live.base_defense ?? input.base_defense ?? live.defense),
  );
  return { base: live.defense, value: Math.max(0, live.defense + sum(defense)), parts: defense };
}

export function TargetStats({ input, live, initialAttack, parts }: TargetStatsProps) {
  const attack = initialAttack === undefined ? undefined : fraction(initialAttack);
  return (
    <>
      {input.level !== undefined && <Stat name={tr('Level')} value={input.level} />}
      <Stat name={tr('DEF')} {...targetDefense({ input, live, parts })} />
      {live.attack !== undefined && (
        <Stat
          name={tr('ATK')}
          base={attack}
          value={fraction(live.attack)}
          parts={parts('atk_percent_reduction', -(attack ?? 0))}
        />
      )}
      {resistanceChannels.map(([id, label]) => {
        const base = fraction(input.elemental_resistances?.[id] ?? input.resistance);
        // The short alias may coexist with the native element key. Count it only once.
        const channel =
          id === 'MENTAL' ? id : 'ECharacterElementType::CHARACTER_ELEMENT_TYPE_' + id;
        const reduction = parts('resistance_reduction:' + channel, -1);
        return (
          <Stat
            key={id}
            name={tr(label) + ' ' + tr('RES')}
            base={base}
            value={base + sum(reduction)}
            parts={reduction}
            rate
          />
        );
      })}
    </>
  );
}
