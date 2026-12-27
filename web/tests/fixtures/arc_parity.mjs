import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createReplay } from '../../src/domain/replay/model.ts';
import { copyForReceiptEdit } from './equipment_scenarios.mjs';

const sources = ['black-tome-cycles', 'officer-whisker-cycles'].map((name) =>
  readFileSync(new URL(`../../../examples/${name}.nte`, import.meta.url), 'utf8'),
);

export function arcCycleSources(tier) {
  const variants = sources.map((source) => source.replace('refine=1', `refine=${tier}`));
  return variants.concat(
    variants[1].replace(
      'target hp=100000000 def=0 resist%=0 boss=false;',
      'target hp=1 def=0 resist%=0 boss=false;',
    ),
  );
}

export function verifyArcOrigins(request, report) {
  if (!report.action_metadata_ledger?.length) return;
  const index = report.hit_receipts.findIndex((hit) =>
    report.player_input_receipts?.some(
      (input) => input.ability_id === report.metadata_catalog[hit.metadata_id].action.ability_id,
    ),
  );
  if (index < 0) return;
  const parent = report.player_input_receipts.findIndex(
    (input) => input.command_index === report.hit_receipts[index].command_index,
  );
  const wrongCommand = copyForReceiptEdit(report, 'hit_receipts', index);
  wrongCommand.hit_receipts[index].command_index = request.actions.length;
  assert.throws(() => createReplay(request, wrongCommand), /command identity/);
  const wrongAbility = copyForReceiptEdit(report, 'player_input_receipts', parent);
  wrongAbility.player_input_receipts[parent].ability_id = 'weapon:unrelated:arc';
  assert.throws(() => createReplay(request, wrongAbility), /admitted action metadata occurrence/);
  const missing = copyForReceiptEdit(report, 'player_input_receipts', parent);
  delete missing.player_input_receipts[parent].ability_id;
  assert.throws(() => createReplay(request, missing), /admitted action metadata occurrence/);
  const future = copyForReceiptEdit(report, 'player_input_receipts', parent);
  future.player_input_receipts[parent].time_us = report.hit_receipts[index].time_us + 1;
  assert.throws(() => createReplay(request, future), /admitted command/);
}
