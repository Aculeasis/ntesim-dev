import { tr } from '../../domain/locale';
import type { ActorInspection } from '../../domain/contracts/script';
import { Icon } from '../../components/ui/Artwork';
import { statRows } from './stat-rows';

export function CharacterStats({
  actor,
  baseline,
}: {
  actor: ActorInspection;
  baseline?: ActorInspection;
}) {
  const rows = statRows(actor, baseline);
  return (
    <div className="total-stats">
      <strong>{tr('Stats')}</strong>
      {rows.some((row) => row.change) && (
        <span className="stats-comparison">{tr('Compared with the script')}</span>
      )}
      <table aria-label={tr('Character stats and initial resources')}>
        <tbody>
          {rows.map(({ icon, label, value, change }) => (
            <tr className="stat-row" key={label}>
              <td>
                <Icon name={icon} />
                {label}
              </td>
              <td data-change={change?.direction}>
                {change && (
                  <span aria-label={change.direction === 'up' ? tr('Increased') : tr('Decreased')}>
                    {change.direction === 'up' ? '↑' : '↓'}{' '}
                  </span>
                )}
                {value}
                {change?.percent && <small> ({change.percent})</small>}
              </td>
            </tr>
          ))}
        </tbody>
      </table>
      {actor.unmodeled_attribute_ids.length > 0 && (
        <p className="unavailable">
          {tr('Unmodeled attributes:') + ' '}
          {actor.unmodeled_attribute_ids.join(', ')}
        </p>
      )}
    </div>
  );
}
