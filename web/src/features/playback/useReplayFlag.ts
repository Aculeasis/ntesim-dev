import { useState } from 'react';
import {
  readReplayFlag,
  saveReplayFlag,
  type ReplayFlag,
} from '../../infrastructure/storage/replay-panels';

export function useReplayFlag(id: ReplayFlag) {
  const [enabled, setEnabled] = useState(() => readReplayFlag(id));
  function toggle() {
    setEnabled(!enabled);
    saveReplayFlag(id, !enabled);
  }
  return [enabled, toggle] as const;
}
