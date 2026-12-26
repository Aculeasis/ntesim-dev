import { msg, tr } from '../locale';

// Pools carry owner-qualified IDs. Inspection counters use the public DSL keys.
const resources: Record<string, string> = {
  'adler.karma': msg('Karma'),
  'blackbird.malice': msg('Malice'),
  'chaos.crime': msg('Crime'),
  'chiz.grain': msg('Grain'),
  'chiz.loan_debt': msg('Grain Loan'),
  'chiz.market': msg('Grain Market'),
  'chiz.skill_stocks': msg('Skill Charges'),
  'daffodil.phantom_step_charges': msg('Phantom Step Charges'),
  'daffodil.resonance': msg('Resonance'),
  'edgar.keys_of_truth': msg('Keys of Truth'),
  'edgar.pending_charge': msg("Finnegan's Wake Charges"),
  'haniel.harmony': msg('Four-Part Harmony'),
  'haniel.plot_armor': msg('Plot Armor'),
  'hathor.express_delivery_power': msg('Power'),
  'hathor.a5_earned': 'A5',
  'hotori.timepiece': msg('Non-Closed Timepiece'),
  'linko.modulation': msg('Modulation'),
  'shinku.fading_reason': msg('Fading Reason'),
  string: msg('String Energy'),
  crescendo: msg('Crescendo'),
  words: msg('Power Words'),
  connection: msg('Connection Strength'),
  optical_illusion: msg('Optical Illusion'),
  consumed_stacks: msg('Consumed Stacks'),
  on_the_line: msg('On the Line'),
  frames: msg('Frames'),
  rating: msg('Rating'),
  echoes: msg('Digital Echoes'),
  moon: msg('Imagination'),
  bullets: msg('Rose Pact Bullets'),
  crimson_judgment: msg('Crimson Judgment'),
  menacing_gaze: msg('Menacing Gaze'),
  kindling: msg('Kindling'),
  scattered_thoughts: msg('Scattered Thoughts'),
  condensed_emotion: msg('Condensed Emotion'),
  reforged_self: msg('Reforged Self'),
  renewed_resolve: msg('Renewed Resolve'),
};

export function resourceLabel(id: string) {
  return Object.hasOwn(resources, id) ? tr(resources[id]) : undefined;
}
