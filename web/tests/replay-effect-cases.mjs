import assert from 'node:assert/strict';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { createReplay } from '../src/domain/replay/model.ts';
import { countdownSeconds, effects } from '../src/features/playback/inspection.ts';
import { ActiveEffects } from '../src/features/playback/ActiveEffects.tsx';
import { StatePanel } from '../src/features/playback/StatePanel.tsx';
import { usePlayback } from '../src/features/playback/usePlayback.ts';
import { getPresetSource } from '../src/domain/presets.ts';

export function checkReplayEffects(engine) {
  function run(declarations, actions, duration = 25) {
    const source = `options duration=${duration} crit=fixed;
      ${declarations}
      target hp=1000000000 def=1080 resist%=0.2 boss=true;
      ${actions} wait(${duration * 2});`;
    const { compiled, diagnostics } = engine.compileSource(source);
    assert.ok(compiled, JSON.stringify(diagnostics));
    const { request, report } = engine.runSourceSample({ compiled, seed: 42 });
    assert.ok(report.success && report.execution_completed, report.halt_diagnostic);
    return createReplay(request, report);
  }
  function at(model, time, slot = 0, target = false) {
    const state = model.inspectedState(model.stateAt(time));
    return { state, ...effects(model, state, slot, target) };
  }
  function effect(model, time, pattern, slot = 0, target = false) {
    const found = at(model, time, slot, target).active.filter((e) => pattern.test(e.label));
    assert.equal(found.length, 1, String(pattern));
    return found[0];
  }
  function panel(model, time) {
    function Contents() {
      const playback = usePlayback(model.request, model.report, true);
      return createElement(StatePanel, { playback: { ...playback, state: model.cursorAt(time) } });
    }
    return renderToStaticMarkup(createElement(Contents)).replace(/<[^>]*>/g, '');
  }
  for (const [name, awakening, id, stat, expected, idle] of [
    ['nanally', '[]', /Authority/, 'crit_damage_bonus', '4/5', 20_000_000],
    ['aurelia', '[1]', /A1 Cadenza/, 'crit_rate', '1/5', 18_000_000],
  ]) {
    const model = run(
      `${name} char lvl=80/80 awakening=${awakening} talent=8;`,
      `active ${name}; ${name} skill; ${name} attack;`,
    );
    const during = model.report.hit_receipts.at(-1).time_us;
    const active = at(model, during);
    assert.equal(active.state.native.inspection[0][stat], expected);
    assert.ok(effect(model, during, id).remainingUs > 0);
    assert.doesNotMatch(panel(model, during), /Recorded at/);
    const expired = at(model, idle);
    assert.equal(expired.state.native.inspection[0][stat], expected);
    assert.equal(expired.expired, true);
    assert.equal(expired.active.length, 0);
    assert.match(panel(model, idle), /Combat stats · Recorded at \d+\.\d{3}s/);
    assert.equal(at(model, model.horizon).expired, false);
    const rewound = at(model, during);
    assert.deepEqual(rewound.state, active.state, 'rewind restores the recorded state');
    assert.deepEqual(rewound.active, active.active, 'rewind restores the effect and its countdown');
    assert.equal(rewound.expired, false);
    const observation = active.state.native.inspection[0].effects.find((e) =>
      id.test(e.id.replace(/[_.]/g, ' ').replace(/\b[a-z]/g, (c) => c.toUpperCase())),
    );
    assert.ok(observation);
    const expiry = model.clocks.absoluteAt(observation.expires_at_us);
    // The effect deadline is a clock coordinate, not the unpaused cursor.
    assert.equal(observation.clock_basis.kind, 'world');
    assert.ok(Number.isFinite(expiry));
    assert.ok(effect(model, expiry - 1, id).remainingUs > 0);
    assert.equal(at(model, expiry).expired, true);
    for (const corrupt of [
      (e) => {
        e.clock_basis.kind = 'unknown';
      },
      (e) => {
        e.recipient = { type: 'specific_actor', target: 100 };
      },
      (e) => {
        e.expires_at_us = -1;
      },
      (e) => {
        e.modifiers.crit_rate_bonus = '1/0';
      },
      (e) => {
        e.condition = 'unknown';
      },
      (e) => {
        e.buff_instance_id = 0;
      },
    ]) {
      const bad = structuredClone(model.report);
      const observed = bad.state_timeline
        .flatMap((frame) => frame.inspection ?? [])
        .flatMap((entry) => entry.effects ?? [])[0];
      corrupt(observed);
      assert.throws(() => createReplay(model.request, bad));
    }
  }

  const chiz = run(
    `chiz char lvl=80/80 awakening=6 talent=8;
    chiz add weapon=fork_mamen refine=5 fons=1000000;
    chiz add cartridge=lostradiance count=4;
    chiz add stats ce%=0.33;
    zero char lvl=80/80 awakening=0 talent=8;
    zero add weapon=fork_rishi refine=1;`,
    'active chiz; chiz attack; wait(2); zero swap;',
  );
  const firstHit = chiz.report.hit_receipts[0].time_us;
  const swap = chiz.report.trace.find((event) => event.event_kind === 'switch_actor').time_us;
  assert.equal(effect(chiz, firstHit, /Contemplative Cat/).bonuses, 'Cosmos DMG Bonus 45%');
  assert.equal(effect(chiz, firstHit, /Hoarding/).bonuses, 'Charge efficiency 20%');
  const details = panel(chiz, firstHit);
  assert.match(details, /Contemplative CatCosmos DMG Bonus 45%Permanent/);
  assert.match(details, /HoardingCharge efficiency 20%While on field/);
  assert.equal(effect(chiz, swap, /Contemplative Cat/).remainingUs, null);
  assert.ok(at(chiz, swap).active.every((e) => !/Hoarding/.test(e.label)));
  assert.equal(effect(chiz, swap, /Day Off/, 1).bonuses, 'Base ATK 30%');
  assert.ok(at(chiz, swap, 1).active.every((e) => !/Hoarding|Contemplative Cat/.test(e.label)));
  const homecoming = effect(chiz, firstHit, /Homecoming/, 0, true);
  assert.equal(homecoming.bonuses, 'Cosmos RES reduction 10%');
  assert.equal(homecoming.remainingUs, 50_000);
  assert.ok(
    at(chiz, firstHit, 0, true).active.every((e) => !/Hoarding|Contemplative Cat/.test(e.label)),
  );
  assert.ok(at(chiz, firstHit + 50_000, 0, true).active.every((e) => !/Homecoming/.test(e.label)));
  assert.equal(effect(chiz, firstHit, /Hoarding/).bonuses, 'Charge efficiency 20%');

  const adlerSolo = run(
    'adler char lvl=80/80 awakening=[] talent=8; adler add stats def%=0.48;',
    'active adler; adler attack;',
  );
  // The only change is Righteous Heart's 20% of 994, with no build rounding term.
  assert.match(panel(adlerSolo, 0), /DEF1,471\.12 \+198\.81,471\.12 \+ 198\.8 = 1,669\.92/);

  const stopped = run(
    'hotori char lvl=80/80 awakening=[2,6] talent=8;',
    'active hotori; hotori burst;',
  );
  const stop = stopped.report.timer_pauses.find((p) => p.kind === 'active_stop');
  const duringStop = effect(stopped, stop.start_absolute_us + 1, /Time Stop/);
  assert.equal(duringStop.bonuses, 'DMG Bonus 20% · DEF ignore 30%');
  assert.equal(effect(stopped, stop.end_absolute_us - 1, /Time Stop/).remainingUs, 1);
  assert.ok(at(stopped, stop.end_absolute_us).active.every((e) => !/Time Stop/.test(e.label)));

  const paused = run(
    `aurelia char lvl=80/80 awakening=[1] talent=8;
    hotori char lvl=80/80 awakening=[] talent=8;`,
    'active aurelia; aurelia skill; aurelia attack; hotori swap; hotori burst;',
  );
  const pause = paused.report.timer_pauses.find(
    (p) => p.kind === 'cinematic' && p.owner.owner === 1,
  );
  assert.ok(pause);
  const duringPause = effect(paused, pause.start_absolute_us + 1, /A1 Cadenza/);
  assert.equal(
    effect(paused, pause.end_absolute_us - 1, /A1 Cadenza/).remainingUs,
    duringPause.remainingUs,
    'Cadenza countdown pauses on the World clock',
  );

  const mint = 'mint char lvl=80/80 awakening=[] talent=8;';
  for (const [declarations, actions, pattern, description] of [
    [
      `${mint} blackbird char lvl=80/80 awakening=6 talent=8;`,
      'active mint; mint attack;',
      /Blackbird R6/,
      'CRIT DMG 30%',
    ],
    [
      `${mint} hotori char lvl=80/80 awakening=6 talent=8;`,
      'active mint; mint attack;',
      /Hotori R6/,
      'Base ATK 30%',
    ],
    [
      `${mint} hotori char lvl=80/80 awakening=6 talent=8;`,
      'active mint; mint attack;',
      /Hotori A5 Single Target/,
      'DMG Bonus 15%',
    ],
    [
      `${mint} elyms char lvl=80/80 awakening=6 talent=8;`,
      'active mint; mint attack;',
      /Elyms A4/,
      'CRIT DMG 20%',
    ],
    [
      `${mint} elyms char lvl=80/80 awakening=6 talent=8;`,
      'active mint; mint attack;',
      /Elyms R6/,
      'RES ignore 12%',
    ],
    [
      'mint char lvl=80/80 awakening=[4] talent=8;',
      'active mint; mint attack;',
      /Mint A4 Single Target/,
      'CRIT Rate 12%',
    ],
    [
      'linko char lvl=80/80 awakening=[1,2,3] talent=8;',
      'active linko; linko attack;',
      /Linko R3/,
      'Base ATK 20%',
    ],
    [
      'nanally char lvl=80/80 awakening=6 talent=8;',
      'active nanally; nanally attack;',
      /Nanally R6/,
      'DMG Bonus 15%',
    ],
    [
      'exe char lvl=80/80 awakening=[] talent=8; exe add weapon=fork_exe refine=1;',
      'active exe; exe attack;',
      /Dotted Horizon/,
      'Base ATK 28% · CRIT DMG 28%',
    ],
    [
      `${mint} mint add cartridge=devilsbloodcurse count=4;`,
      'active mint; mint attack;',
      /Devil's Blood: Curse · 4-piece/,
      'DMG Bonus 18%',
    ],
  ]) {
    const model = run(declarations, actions);
    assert.equal(effect(model, 0, pattern).bonuses, description);
    assert.ok(
      at(model, 0, 0, true).active.every((e) => !pattern.test(e.label)),
      'actor bonuses must not become target debuffs',
    );
  }

  const baicang = run(
    'baicang char lvl=80/80 awakening=[2,6] talent=8;',
    'active baicang; baicang attack:5; baicang burst; baicang attack:5;',
  );
  assert.equal(effect(baicang, 0, /Baicang ETD-4 passive/).bonuses, 'Base ATK 20%');
  const word = baicang.report.state_timeline.find((frame) =>
    frame.inspection?.some(
      (entry) => entry.effects?.filter((e) => e.id === 'baicang.a2_word').length > 1,
    ),
  );
  assert.ok(word);
  const words = at(baicang, word.time_us).active.filter((e) => /A2 Word/.test(e.label));
  assert.ok(words.every((e) => e.bonuses === 'Base ATK 6%' && e.remainingUs > 0));
  assert.ok(new Set(words.map((e) => e.remainingUs)).size > 1, 'independent Word lifetimes');
  assert.equal(new Set(words.map((e) => e.groupKey)).size, 1);
  const varied = structuredClone(at(baicang, word.time_us).state);
  const firstWord = varied.native.inspection[0].effects.find((e) => e.id === 'baicang.a2_word');
  firstWord.modifiers.atk_percent = '60001/1000000';
  const variants = effects(baicang, varied, 0, false).active.filter((e) => /A2 Word/.test(e.label));
  assert.ok(variants.every((e) => e.bonuses === 'Base ATK 6%'));
  assert.equal(new Set(variants.map((e) => e.groupKey)).size, 2, 'compare unrounded bonuses');
  const domain = baicang.report.state_timeline.find((frame) =>
    frame.inspection?.some((entry) => entry.effects?.some((e) => e.id === 'baicang.a6_domain')),
  );
  assert.ok(domain);
  assert.equal(effect(baicang, domain.time_us, /Baicang A6 Domain/).bonuses, 'CRIT Rate 30%');

  const hathor = run(
    'hathor char lvl=80/80 awakening=6 talent=8 start_energy=100 start_power=6;',
    'active hathor; hathor burst; hathor attack;',
  );
  const emergency = hathor.report.state_timeline.find((frame) =>
    frame.inspection?.some((entry) =>
      entry.effects?.some(
        (e) => e.id === 'hathor.emergency_delivery' && e.modifiers.atk_percent === '9/10',
      ),
    ),
  );
  assert.ok(emergency);
  assert.equal(
    effect(hathor, emergency.time_us, /^Hathor Emergency Delivery$/).bonuses,
    'Base ATK 90%',
  );
  assert.equal(effect(hathor, emergency.time_us, /Hathor A6 Emergency/).bonuses, 'CRIT DMG 30%');
  assert.equal(effect(hathor, emergency.time_us, /Hathor R6 Emergency/).bonuses, 'DEF ignore 10%');

  const rose = run(
    'lacrimosa char lvl=80/80 awakening=[] talent=8; lacrimosa add weapon=fork_rose refine=1;',
    'active lacrimosa; lacrimosa skill; lacrimosa attack:5;',
  );
  const thornFrame = rose.report.state_timeline.find((frame) =>
    frame.buff_diff?.upsert?.some(
      (ref) =>
        ref.stacks === 10 && rose.report.buff_catalog[ref.buff_def_id].id === 'rose.chaos_thorn',
    ),
  );
  assert.ok(thornFrame);
  assert.equal(effect(rose, thornFrame.time_us, /Rose Chaos Thorn ×10/).bonuses, 'CRIT DMG 60%');

  const bitgame = run(
    'haniel char lvl=80/80 awakening=[] talent=8; haniel add weapon=fork_bitgame refine=1;',
    'active haniel; haniel attack:2;',
  );
  assert.equal(effect(bitgame, 0, /Bit Game.*Base/).bonuses, 'Psyche DMG Bonus 12%');
  const stackTime = bitgame.report.hit_receipts[0].time_us + 100_000;
  assert.equal(
    effect(bitgame, stackTime, /Psyche Stack/).bonuses,
    'Psyche DMG Bonus 2% · While the on-field Psyche bonus is active',
  );

  const chaos = run(
    'chaos char lvl=80/80 awakening=[2,5] talent=8;',
    'active chaos; chaos skill; chaos attack;',
  );
  const normal = chaos.report.hit_receipts.find((hit) => hit.command_index === 1);
  assert.ok(normal);
  const warrant = effect(chaos, normal.time_us, /Chaos Warrant/, 0, true);
  assert.match(warrant.bonuses, /DMG Bonus 50% · DEF ignore 20%/);
  assert.match(
    warrant.bonuses,
    /Owner only, against this target; A5 active with one owned Warrant/,
  );
  assert.equal(at(chaos, normal.time_us).state.native.inspection[0].damage_bonus, '0/1');
  const twoMarks = run(
    `chaos char lvl=80/80 awakening=[2,5] talent=8;
    target hp=1000000000 def=1080 resist%=0.2 boss=true;`,
    'active chaos; chaos skill; chaos attack;',
  );
  const twoNormal = twoMarks.report.hit_receipts.find((hit) => hit.command_index === 1);
  assert.ok(twoNormal);
  for (const slot of [0, 1]) {
    const marked = effect(twoMarks, twoNormal.time_us, /Chaos Warrant/, slot, true);
    assert.match(marked.bonuses, /DMG Bonus 30% · DEF ignore 20%/);
    assert.doesNotMatch(marked.bonuses, /A5 active/);
  }

  const zankou = run(
    `zankou char lvl=80/80 awakening=[] talent=8;
    zankou add cartridge=crimsontwinbutterflies count=4;`,
    'active zankou; zankou attack[hold=200ms]; zankou attack:5;',
  );
  const sixth = zankou.report.trace.filter((e) => e.event_kind === 'crimson_atk_stack')[5];
  const crimson = at(zankou, sixth.time_us).active.filter((e) => e.label.includes('Crimson ATK'));
  assert.equal(crimson.length, 6);
  const earliest = countdownSeconds(Math.min(...crimson.map((e) => e.remainingUs)));
  const collapsed = panel(zankou, sixth.time_us);
  assert.equal(collapsed.match(/Crimson ATK/g).length, 1);
  assert.ok(collapsed.includes('Zankou · Crimson ATK ×6Base ATK 36% (6 × 6%)*' + earliest));

  function rows(active, expanded = new Set()) {
    return renderToStaticMarkup(createElement(ActiveEffects, { active, expansion: { expanded } }));
  }
  const copies = [3, 1, 2].map((seconds, i) => ({ ...crimson[i], remainingUs: seconds * 1e6 }));
  const other = { ...words[0], remainingUs: 1_500_000 };
  const pair = rows([copies[0], other, copies[1]]);
  assert.doesNotMatch(pair, /<button/);
  assert.match(pair, /1\.00s.*1\.50s.*3\.00s/);
  const expanded = rows([...copies, other], new Set([copies[0].groupKey]));
  assert.match(expanded, /aria-expanded="true".*1\.00s<\/time><\/button>.*2\.00s.*3\.00s.*1\.50s/);
  assert.doesNotMatch(expanded, /×3|Earliest expiration|\*/);
  assert.equal(expanded.match(/Crimson ATK/g).length, 3);
  assert.equal(expanded.match(/Base ATK 6%/g).length, 2, 'one bonus per group and standalone row');
  const tied = rows(copies.map((e) => ({ ...e, remainingUs: 10_100_000 })));
  assert.match(tied, /aria-expanded="false".*Crimson ATK ×3.*Earliest expiration.*\*10\.10s/);
  assert.match(tied.replace(/<[^>]*>/g, ''), /Base ATK 18% \(3 × 6%\)/);

  const fireflies = run(
    `nanally char lvl=80/80 awakening=[] talent=8;
    nanally add cartridge=firefliesandtheforest count=4;`,
    'active nanally; nanally skill; nanally attack:5; nanally attack:5;',
  );
  const seventh = fireflies.report.trace.filter((e) => e.event_kind === 'fireflies_crit_stack')[6];
  assert.match(
    panel(fireflies, seventh.time_us),
    /Fireflies CRIT Damage ×7CRIT DMG 56% \(7 × 8%\)/,
  );

  const { compiled } = engine.compileSource(getPresetSource('zankou-break'));
  const { request, report } = engine.runSourceSample({ compiled, seed: 42 });
  const adler = createReplay(request, report);
  const resistance = report.state_timeline.find((frame) =>
    frame.buff_diff?.upsert?.some(
      (ref) => report.buff_catalog[ref.buff_def_id].id === 'adler.temperance_resistance',
    ),
  );
  assert.ok(resistance);
  assert.equal(
    effect(adler, resistance.time_us, /Temperance Resistance/, 0, true).bonuses,
    'All RES reduction 10%',
  );
  const def = report.buff_catalog.find((entry) => entry.id === 'adler.temperance_resistance');
  const original = { ...def.stat_modifiers };
  delete def.stat_modifiers['resistance_reduction:PHYSICAL'];
  assert.doesNotMatch(
    effect(adler, resistance.time_us, /Temperance Resistance/, 0, true).bonuses,
    /All RES reduction/,
  );
  def.stat_modifiers = { ...original, 'resistance_reduction:PHYSICAL': '1/5' };
  assert.doesNotMatch(
    effect(adler, resistance.time_us, /Temperance Resistance/, 0, true).bonuses,
    /All RES reduction/,
  );
  def.stat_modifiers = original;
}
