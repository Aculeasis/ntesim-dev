export const INPUT_ACTION_ROLES = [
  'normal',
  'redirect_skill',
  'ultimate',
  'qte',
  'critical_riposte',
  'parry_attack',
  'other',
] as const;

export type InputActionRole = (typeof INPUT_ACTION_ROLES)[number];

// Ordered as displayed in the action charts. The player input labels are
// also used for admitted commands in replay.
export const ACTION_LABELS = {
  attack: 'Attack',
  skill: 'Skill',
  burst: 'Ult',
  qte: 'QTE',
  arc: 'Arc',
  special: 'Special (G)',
  dash: 'Dash',
  jump: 'Jump',
  invoke: 'Other',
} as const;
export type ActionCategoryKey = keyof typeof ACTION_LABELS;
