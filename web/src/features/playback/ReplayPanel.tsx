import { msg, tr } from '../../domain/locale';
import type { ReactNode } from 'react';
import type { ReplayPanelId } from '../../infrastructure/storage/replay-panels';
import { useReplayFlag } from './useReplayFlag';

const names = {
  party: msg('Team and targets'),
  rotation: msg('Rotation'),
  state: msg('Combat state'),
  log: msg('Combat event log'),
};

export function ReplayPanel({ id, children }: { id: ReplayPanelId; children: ReactNode }) {
  const [collapsed, toggle] = useReplayFlag(`collapsed_${id}`);
  const label = (collapsed ? tr('Expand') + ' ' : tr('Collapse') + ' ') + tr(names[id]);
  return (
    <div className="replay-section" data-panel={id}>
      <button
        type="button"
        className="replay-collapse"
        title={label}
        aria-label={label}
        aria-expanded={!collapsed}
        onClick={toggle}
      >
        {collapsed ? '+' : '−'}
      </button>
      {collapsed ? <div className="panel replay-strip">{tr(names[id])}</div> : children}
    </div>
  );
}
