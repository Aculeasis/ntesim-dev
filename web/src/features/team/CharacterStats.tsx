import type { ActorInspection } from '../../domain/contracts/script';
import { Icon } from '../../components/ui/Artwork';
import { statRows } from './stat-rows';

export function CharacterStats({
  actor,
  baseline,
  mode = 'total',
}: {
  actor: ActorInspection;
  baseline?: ActorInspection;
  mode?: string;
}) {
  const rows = mode === 'equipment' ? [] : statRows(actor, baseline);
  return (
    <div className="total-stats">
      <strong>{mode === 'equipment' ? 'Build contributions' : 'Stats'}</strong>
      {rows.some((row) => row.change) && (
        <span className="stats-comparison">Compared with the script</span>
      )}
      {mode === 'equipment' ? (
        <table aria-label="Build contributions">
          <thead>
            <tr>
              <th>Source</th>
              <th>Attribute</th>
              <th>Exact amount</th>
            </tr>
          </thead>
          <tbody>
            {actor.build_decomposition.contributions.map((c, i) => (
              <tr key={i}>
                <td>{c.source}</td>
                <td>{c.attribute_id}</td>
                <td>{c.amount}</td>
              </tr>
            ))}
          </tbody>
        </table>
      ) : (
        <table aria-label="Character stats and initial resources">
          <tbody>
            {rows.map(({ icon, label, value, exact, change }) => (
              <tr
                className="stat-row"
                tabIndex={0}
                key={label}
                title={change ? `Exact: ${change.previous} → ${exact}` : `Exact: ${exact}`}
              >
                <td>
                  <Icon name={icon} />
                  {label}
                </td>
                <td data-change={change?.direction}>
                  {change && (
                    <span aria-label={change.direction === 'up' ? 'Increased' : 'Decreased'}>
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
      )}
      {actor.unmodeled_attribute_ids.length > 0 && (
        <p className="unavailable">
          Unmodeled attributes: {actor.unmodeled_attribute_ids.join(', ')}
        </p>
      )}
      <details>
        <summary>Exact build and initial resources</summary>
        <pre>{JSON.stringify(actor, null, 2)}</pre>
      </details>
    </div>
  );
}
