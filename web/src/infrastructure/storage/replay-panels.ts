export type ReplayPanelId = 'party' | 'rotation' | 'state' | 'log';
export type ReplayFlag = `collapsed_${ReplayPanelId}` | 'player_left';

// Keep unsaved choices across sample and clock changes if storage is blocked.
const unsaved = new Map<ReplayFlag, boolean>();

function key(id: ReplayFlag) {
  return 'ntesim_replay_' + id;
}

export function readReplayFlag(id: ReplayFlag) {
  try {
    return unsaved.get(id) ?? globalThis.localStorage?.getItem(key(id)) === '1';
  } catch {
    return false;
  }
}

export function saveReplayFlag(id: ReplayFlag, enabled: boolean) {
  try {
    if (enabled) globalThis.localStorage.setItem(key(id), '1');
    else globalThis.localStorage.removeItem(key(id));
    unsaved.delete(id);
  } catch {
    unsaved.set(id, enabled);
  }
}
