import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { createReplay } from '../src/domain/replay/model.ts';
import { countdownSeconds, effects } from '../src/features/playback/inspection.ts';
import { ActiveEffects } from '../src/features/playback/ActiveEffects.tsx';
import { StatePanel } from '../src/features/playback/StatePanel.tsx';
import { ReplayStage } from '../src/features/playback/ReplayStage.tsx';
import { usePlayback } from '../src/features/playback/usePlayback.ts';
import { getPresetSource } from '../src/domain/presets.ts';

export function checkReplayEffects(engine) {
  function run(declarations, actions, duration = 25) {
    const source = `options duration=${duration} crit=fixed;
      ${declarations}
      target hp=1000000000 def=1080 resist%=0.2 boss=true;
      ${actions} wait(${duration * 2});`;
    return fromSource(source);
  }
  function fromSource(source) {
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

  function checkTargetBonuses() {
    const source = readFileSync(
      new URL('../../examples/kite-marked-cycles.nte', import.meta.url),
      'utf8',
    )
      .replace('skia char lvl=80/80 awakening=0', 'skia char lvl=80/80 awakening=[3]')
      .replace(
        'target hp=',
        'mint char lvl=80/80 awakening=[6] talent=1; target hp=21000 def=0 resist%=0; target hp=',
      );
    const paired = fromSource(source);
    const { request, report } = paired;
    function versus(time, slot, targetIndex) {
      const snapshot = paired.inspectedState(paired.stateAt(time));
      return effects(paired, snapshot, slot, false, targetIndex);
    }
    const sampleTime = 23_164_947;
    const first = versus(sampleTime, 1, 0);
    const second = versus(sampleTime, 1, 1);
    const benefits = (result) =>
      result.active.flatMap((e) => (e.targetBonus ? [e.targetBonus.benefit] : [])).sort();
    assert.deepEqual(benefits(first), ['+10% Lakshana DMG', '+4% DMG']);
    assert.deepEqual(benefits(second), ['+4% DMG']);
    assert.deepEqual(benefits(versus(sampleTime, 3, 0)), ['+15% DMG']);
    assert.deepEqual(benefits(versus(sampleTime, 3, 1)), []);
    assert.deepEqual(benefits(at(paired, sampleTime, 0, true)), []);
    assert.deepEqual(first.parts('damage_bonus'), []);
    const rendered = panel(paired, sampleTime);
    assert.match(rendered, /Full DMG Bonus0%/);
    assert.match(rendered, /Fang Thrust · 2 marked/);
    assert.equal(rendered.match(/Watch Your Heads!/g)?.length, 1);
    const weapon = first.active.find((e) => e.label === 'Watch Your Heads!');
    assert.ok(weapon.remainingUs > weapon.targetBonus.remainingUs);
    const expiry = sampleTime + weapon.targetBonus.remainingUs;
    assert.deepEqual(benefits(versus(expiry - 1, 1, 0)), benefits(first));
    assert.deepEqual(benefits(versus(expiry, 1, 0)), benefits(second));
    assert.deepEqual(benefits(versus(29_000_000, 1, 0)), []);
    assert.deepEqual(versus(sampleTime, 1, 0).active, first.active);
    const invalid = structuredClone(report);
    const scoped = invalid.state_timeline
      .flatMap((f) => f.inspection ?? [])
      .flatMap((i) => i.effects ?? [])
      .find((e) => e.condition?.against);
    scoped.condition.against.target_index = 2;
    assert.throws(() => createReplay(request, invalid), /inspection effect/);
    const linked = structuredClone(report);
    const kite = linked.state_timeline
      .flatMap((f) => f.inspection ?? [])
      .flatMap((i) => i.effects ?? [])
      .find((e) => e.condition?.against && e.buff_instance_id !== null);
    const instance = kite.buff_instance_id;
    kite.buff_instance_id = Number.MAX_SAFE_INTEGER;
    assert.throws(() => createReplay(request, linked), /inspection effect link/);
    kite.buff_instance_id = instance;
    kite.id = 'weapon:wrong_source';
    assert.throws(() => createReplay(request, linked), /inspection effect link/);
    const duplicate = structuredClone(report);
    const observed = duplicate.state_timeline
      .flatMap((f) => f.inspection ?? [])
      .find((i) => i.effects?.some((e) => e.condition?.against && e.buff_instance_id !== null));
    observed.effects.push(
      observed.effects.find((e) => e.condition?.against && e.buff_instance_id !== null),
    );
    assert.throws(() => createReplay(request, duplicate), /Duplicate combat inspection effect/);

    const boss = run(
      'haniel char lvl=80/80 awakening=0 talent=1; haniel add weapon=fork_policerat refine=1;',
      'active haniel; haniel attack;',
    );
    const keeper = effect(boss, 0, /Hethereau's Keeper/);
    assert.match(keeper.bonuses, /Base ATK 15%/);
    assert.deepEqual(keeper.targetBonus, {
      benefit: '+15% DMG',
      reason: 'Boss',
      remainingUs: null,
    });
    assert.doesNotMatch(panel(boss, 0), /Active effectsvs/);
    assert.match(panel(boss, 0), /\+15% DMG · Boss/);

    // Consecutive hits leave targets 2 and 3, then only the boss, then none.
    const deaths = fromSource(`options stop=victory crit=fixed;
      haniel char lvl=80/80 awakening=0 talent=1;
      haniel add weapon=fork_policerat refine=1;
      target hp=1 def=0 resist%=0 boss=false;
      target hp=700 def=0 resist%=0 boss=false;
      target hp=1400 def=0 resist%=0 boss=true;
      active haniel; haniel attack:5; wait(10);`);
    const [firstHit, secondHit] = [...new Set(deaths.report.hit_receipts.map((h) => h.time_us))];
    const receipt = deaths.events.find((e) => e.hit);
    const stage = renderToStaticMarkup(
      createElement(ReplayStage, {
        playback: { model: deaths, state: deaths.cursorAt(receipt.time, receipt.index + 1) },
      }),
    ).replace(/<[^>]*>/g, '');
    assert.match(stage, /Target 1HP 0 \/ 1/);
    assert.match(stage, /Target 2HP 700 \/ 700/);
    const wrongBoss = structuredClone(deaths.report);
    wrongBoss.state_timeline
      .flatMap((f) => f.inspection ?? [])
      .flatMap((i) => i.effects ?? [])
      .find((e) => e.condition?.against?.reason === 'boss').condition.against.target_index = 0;
    assert.throws(() => createReplay(deaths.request, wrongBoss), /inspection effect/);
    const two = panel(deaths, firstHit);
    assert.match(two, /Active effectsvs Target 2Target 3/);
    assert.doesNotMatch(two, /\+15% DMG · Boss/);
    const last = panel(deaths, secondHit);
    assert.doesNotMatch(last, /Active effectsvs/);
    assert.match(last, /\+15% DMG · Boss/);
    assert.doesNotMatch(panel(deaths, deaths.horizon), /Active effectsvs|\+15% DMG · Boss/);
    assert.equal(panel(deaths, firstHit), two);
  }
  checkTargetBonuses();

  function checkConditionalWindows() {
    function example(name) {
      return readFileSync(
        new URL('../../examples/' + name + '-cycles.nte', import.meta.url),
        'utf8',
      );
    }
    const sakiri = fromSource(example('sakiri-suppression').replace('awakening=0', 'awakening=6'));
    const suppression = effect(sakiri, 2_583_450, /Sakiri R6/);
    assert.deepEqual(suppression.targetBonus, {
      benefit: '+9% DMG',
      reason: '3 debuffs',
      remainingUs: 100_000,
    });
    assert.equal(effect(sakiri, 3_633_936, /Sakiri R6/).targetBonus.benefit, '+6% DMG');
    assert.equal(effect(sakiri, 9_699_239, /Sakiri R6/).targetBonus.benefit, '+3% DMG');
    assert.deepEqual(effect(sakiri, 2_583_450, /Sakiri R6/), suppression);
    const duplicate = structuredClone(sakiri.report);
    const entry = duplicate.state_timeline
      .flatMap((f) => f.inspection ?? [])
      .find((i) => i.effects?.some((e) => e.condition?.against?.reason.debuff === 3));
    entry.effects.push(entry.effects.find((e) => e.condition?.against?.reason.debuff === 3));
    assert.throws(() => createReplay(sakiri.request, duplicate), /inspection effect count/);
    const noBreak = fromSource(
      example('sakiri-suppression').replaceAll(
        'break_gauge=1/1000 max_break_gauge=30 broken_duration=0.1 ',
        '',
      ),
    );
    assert.match(panel(noBreak, 2_583_450), /DEF 1,400/);
    const daffodil = fromSource(example('daffodil-parry'));
    for (const slot of [0, 1])
      assert.match(effect(daffodil, 1_000_000, /Insight/, slot, true).label, / · Insight$/);

    const tiger = fromSource(
      example('tiger-tally').replace(
        'active hathor;',
        'target hp=100000000 def=0 resist%=0 boss=false; active hathor;',
      ),
    );
    const arc = 7_608_522;
    assert.deepEqual(effect(tiger, arc, /Ready-Ready/).targetBonus, {
      benefit: '+10% DMG',
      reason: 'Commander Tiger Talisman · Boss',
      remainingUs: 10_000_000,
    });
    const other = effects(tiger, tiger.inspectedState(tiger.stateAt(arc)), 0, false, 1);
    assert.equal(other.active.find((e) => e.label.includes('Ready-Ready')).bonuses, 'Base ATK 15%');
    assert.ok(other.active.every((e) => !e.targetBonus && !/Boss Damage/i.test(e.label)));
    assert.equal(
      other.active.find((e) => e.label.includes('Commander Tiger Talisman')).remainingUs,
      10_000_000,
    );
    assert.ok(at(tiger, arc).active.every((e) => !e.label.includes('Commander Tiger Talisman')));
    const managedOnly = structuredClone(tiger.report);
    for (const frame of managedOnly.state_timeline)
      for (const entry of frame.inspection ?? [])
        if (entry.effects)
          entry.effects = entry.effects.filter(
            (e) => e.condition?.against?.reason !== 'talisman_boss',
          );
    const managedArc = effect(
      createReplay(tiger.request, managedOnly),
      arc,
      /Commander Tiger Talisman/,
    );
    assert.equal(managedArc.targetBonus.benefit, '+10% DMG');
    assert.equal(managedArc.remainingUs, 10_000_000);
    assert.equal(effect(tiger, arc + 10_000_000, /Ready-Ready/).targetBonus, undefined);

    const nova = run(
      `lacrimosa char lvl=80/80 awakening=0 talent=1 start_cycle=100;
    lacrimosa add cartridge=devilsbloodcurse count=4;
    aurelia char lvl=80/80 awakening=0 talent=1 start_cycle=100;`,
      'active lacrimosa; aurelia swap; wait(3); lacrimosa swap;',
    );
    const stain = fromSource(
      example('kite-marked').replace(
        'target hp=',
        'skia add cartridge=devilsbloodcurse count=4; target hp=',
      ),
    );
    for (const [model, slot, reason] of [
      [nova, 0, 'Nova'],
      [stain, 1, 'Stain'],
    ]) {
      const set = effect(model, 2_000_000, /Devil's Blood/, slot);
      assert.equal(set.bonuses, 'DMG Bonus 18%');
      assert.equal(set.targetBonus.benefit, '+18% DMG');
      assert.equal(set.targetBonus.reason, reason);
      assert.equal(effect(model, model.horizon, /Devil's Blood/, slot).targetBonus, undefined);
    }

    const tome = fromSource(
      example('black-tome')
        .split('# Mint')[0]
        .replace(
          'sakiri char lvl=80/80 awakening=0 talent=1 start_energy=0',
          'sakiri char lvl=80/80 awakening=0 talent=1 start_energy=120',
        ) + 'wait_until(21); sakiri swap; sakiri burst; wait(.duration);',
    );
    const link = (time) => effect(tome, time, /Youthful Fantasy/).targetBonus;
    assert.equal(link(21_000_000).remainingUs, 15_300_000);
    assert.deepEqual(link(24_533_936), link(21_000_000));
    assert.equal(link(39_833_935).remainingUs, 1);
    assert.ok(at(tome, 39_833_936).active.every((e) => !e.targetBonus));

    const pactSource =
      example('jiuyuan-natural-pact')
        .split('# Existing')[0]
        .replace('mint char lvl=80/80 awakening=0', 'sakiri char lvl=80/80 awakening=6')
        .replace('talent=1;', 'talent=1 start_energy=100;')
        .replaceAll(
          'resist%=0;',
          'resist%=0 break_gauge=100 max_break_gauge=100 broken_duration=3;',
        ) +
      'jiuyuan add stats ce%=0.25; jiuyuan skill; wait_until(6); jiuyuan burst; wait(.duration);';
    const earlyPact = fromSource(pactSource.replace('awakening=0', 'awakening=[2,3,4,5]'));
    const noA5 = fromSource(pactSource.replace('awakening=0', 'awakening=[2,3,4]'));
    const hit = earlyPact.events.find((e) => e.hit);
    const first = earlyPact.inspectedState(earlyPact.stateAt(hit.time, hit.index + 1));
    const opening = (i) =>
      effects(earlyPact, first, 0, false, i).active.find((e) => /Jiuyuan A5/.test(e.label));
    assert.equal(opening(0).targetBonus.benefit, '+8% DMG');
    assert.equal(opening(1), undefined);
    const forced = fromSource(
      pactSource
        .replace('awakening=0', 'awakening=[2,3,4,5]')
        .replace('wait_until(6)', 'wait_until(2)'),
    );
    assert.equal(effect(forced, 2_999_810, /Jiuyuan A5/).targetBonus.remainingUs, 28_366_614);
    for (const time of [2_999_811, 4_000_000]) {
      assert.equal(effect(forced, time, /Rose Pact/, 0, true).remainingUs, 25_200_000);
      assert.equal(effect(forced, time, /Jiuyuan A5/).targetBonus.remainingUs, 25_200_000);
      assert.equal(effect(forced, time, /Sakiri R6/, 1).targetBonus.remainingUs, 25_200_000);
    }
    // Burst consumes Bud while the World clock is paused.
    for (const time of [11_283_316, 11_383_316, 11_599_441]) {
      assert.equal(effect(earlyPact, time, /Jiuyuan A5/).targetBonus.remainingUs, 200_000);
      for (const replay of [earlyPact, noA5]) {
        assert.equal(effect(replay, time, /Rose Pact/, 0, true).remainingUs, 200_000);
        assert.equal(effect(replay, time, /Sakiri R6/, 1).targetBonus.remainingUs, 200_000);
      }
    }
    assert.equal(effect(earlyPact, 11_799_440, /Jiuyuan A5/).targetBonus.remainingUs, 1);
    assert.ok(at(earlyPact, 11_799_441).active.every((e) => !/Jiuyuan A5/.test(e.label)));
    assert.ok(at(noA5, 11_799_441, 1).active.every((e) => !/Sakiri R6/.test(e.label)));
    assert.ok(at(noA5, 11_283_316).active.every((e) => !/Jiuyuan A5/.test(e.label)));
  }
  checkConditionalWindows();

  // Hotori's replay and a different aim leave two groups of marks with staggered expiry.
  for (const immune of [1, 0]) {
    const replay = fromSource(`options duration=50 crit=fixed;
      hotori char lvl=80/80 awakening=0 talent=1;
      skia char lvl=80/80 awakening=[3,4] talent=1;
      ${('target hp=1000000000 def=0 resist%=' + immune + ';\n').repeat(9)}
      target hp=1000000000 def=0 resist%=0; target hp=1000000000 def=0 resist%=0;
      active hotori; hotori skill; wait_until(2); skia swap; skia skill[target=t10];
      wait_until(7); hotori swap; wait_until(26); hotori burst; wait_until(42);
      skia swap; skia skill[target=t9]; wait(50);`);
    const bonus = (time, target) =>
      effects(replay, replay.inspectedState(replay.stateAt(time)), 1, false, target).active.find(
        (e) => e.targetBonus,
      )?.targetBonus;
    const before = bonus(52_183_332, 9);
    assert.equal(before.benefit, '+4% DMG');
    assert.equal(before.reason, immune ? 'Fang Thrust · 2 marked' : 'Fang Thrust · 11 marked');
    assert.equal(bonus(52_183_333, 10), undefined);
    const after = bonus(52_183_333, 9);
    assert.equal(after.benefit, immune ? '+8% DMG' : '+4% DMG');
    assert.equal(after.reason, immune ? 'Fang Thrust · 1 marked' : 'Fang Thrust · 10 marked');
    assert.deepEqual(bonus(52_183_332, 9), before);
  }
  for (const retained of [false, true]) {
    const replay = run(
      `linko char lvl=80/80 awakening=0 talent=8 start_cycle=100;
      zero char lvl=80/80 awakening=0 talent=8;
      exe char lvl=80/80 awakening=${retained ? '[1,2,3]' : '[2]'} talent=1;`,
      'active linko; zero swap;',
    );
    const rating = (t) => effect(replay, t, /Exe A2 Rating/, 2);
    assert.equal(rating(10_633_333).bonuses, 'Base ATK 12%');
    assert.equal(rating(10_633_333).remainingUs, retained ? null : 1);
    assert.equal(rating(10_633_334).bonuses, retained ? 'Base ATK 12%' : 'Base ATK 10%');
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

  const blessing = run(
    `adler char lvl=80/80 awakening=6 talent=8;
     sakiri char lvl=80/80 awakening=[] talent=8;
     mint char lvl=80/80 awakening=[] talent=8;`,
    'active adler; adler skill; wait(2); sakiri swap; sakiri attack; wait(2); mint swap;',
  );
  const [toSakiri, toMint] = blessing.report.trace
    .filter((e) => e.event_kind === 'switch_actor')
    .map((e) => e.time_us);
  assert.match(panel(blessing, toSakiri - 1), /Full DMG Bonus0% \+10%/);
  assert.match(panel(blessing, toSakiri), /Universal 0% \+ Incantation 10%/);
  assert.match(panel(blessing, toMint), /Universal 0% \+ Anima 0%/);
  const shared = effect(blessing, toSakiri, /Adler R6 Blessing/, 1);
  assert.equal(shared.bonuses, 'Incantation DMG Bonus 10%');
  const end = toSakiri + shared.remainingUs;
  assert.equal(effect(blessing, end - 1, /Adler R6 Blessing/, 1).remainingUs, 1);
  assert.ok(at(blessing, end, 1).active.every((e) => !/Adler R6/.test(e.label)));
  assert.deepEqual(effect(blessing, toSakiri, /Adler R6 Blessing/, 1), shared);

  const shinku = run(
    'shinku char lvl=80/80 awakening=6 talent=8;',
    'active shinku; shinku attack;',
  );
  assert.equal(effect(shinku, 0, /Shinku A1/).bonuses, 'DEF ignore 12%');
  assert.equal(effect(shinku, 0, /Shinku R6/).bonuses, 'CRIT Rate 10% · DEF ignore 15%');
  assert.match(panel(shinku, 0), /Full DMG Bonus0%/);
  assert.ok(at(shinku, 0, 0, true).active.every((e) => !/DEF ignore/.test(e.bonuses)));

  const diabolos = run(
    `lacrimosa char lvl=80/80 awakening=[] talent=1 start_cycle=100;
     lacrimosa add cartridge=diabolos count=4;
     blackbird char lvl=80/80 awakening=[] talent=1 start_cycle=100;`,
    'active lacrimosa; blackbird swap; wait(3); lacrimosa swap; lacrimosa attack;',
    40,
  );
  const refresh = diabolos.report.trace.findLast(
    (e) => e.event_kind === 'reaction_equipment_window',
  ).time_us;
  const ignore = (time) => effect(diabolos, time, /Diabolos/);
  assert.equal(ignore(0).bonuses, 'Chaos RES ignore 12%');
  const expiry = diabolos.clocks.absoluteAt(
    diabolos.clocks.relativeAt(refresh) + ignore(refresh).remainingUs,
  );
  assert.equal(ignore(expiry - 1).bonuses, 'Chaos RES ignore 24%');
  assert.ok(at(diabolos, expiry).state.native.time_us < expiry);
  assert.equal(ignore(expiry).bonuses, 'Chaos RES ignore 12%');
  assert.equal(ignore(expiry - 1).remainingUs, 1);
  assert.ok(at(diabolos, expiry, 1).active.every((e) => !/Diabolos/.test(e.label)));

  const pact = run(
    'jiuyuan char lvl=80/80 awakening=[1] talent=8;',
    'active jiuyuan; jiuyuan skill;',
    35,
  );
  assert.match(panel(pact, 2e6), /Rose PactBase ATK 5%While Rose Pact is active/);
  assert.doesNotMatch(panel(pact, 31e6), /A1 Rose Pact/);
  const forgotten = run(
    `haniel char lvl=80/80 awakening=[] talent=8 start_hp%=0.5;
     haniel add weapon=fork_wuhuakuang refine=1;`,
    'incoming haniel at=5 damage=1; active haniel; haniel attack;',
  );
  assert.match(panel(forgotten, 0), /The ForgottenBase ATK 20%HP ≥ 50%/);
  assert.match(panel(forgotten, 6e6), /The ForgottenBase DEF 20%HP &lt; 50%/);
  assert.match(panel(forgotten, 0), /The ForgottenBase ATK 20%HP ≥ 50%/);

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
  assert.deepEqual(effect(chaos, normal.time_us, /Chaos Warrant/).targetBonus, {
    benefit: '+50% DMG · 20% DEF ignore',
    reason: 'A5 · Single Warrant',
    remainingUs: warrant.remainingUs,
  });
  const twoMarks = run(
    `chaos char lvl=80/80 awakening=[2,5] talent=8;
    target hp=1000000000 def=1080 resist%=0.2 boss=true;`,
    'active chaos; chaos skill; chaos attack;',
  );
  const twoNormal = twoMarks.report.hit_receipts.find((hit) => hit.command_index === 1);
  assert.ok(twoNormal);
  assert.match(panel(twoMarks, twoNormal.time_us), /Active effectsvs Target 1Target 2/);
  for (const slot of [0, 1]) {
    const marked = effect(twoMarks, twoNormal.time_us, /Chaos Warrant/, slot, true);
    assert.match(marked.bonuses, /DMG Bonus 30% · DEF ignore 20%/);
    assert.doesNotMatch(marked.bonuses, /A5 active/);
    const state = twoMarks.inspectedState(twoMarks.stateAt(twoNormal.time_us));
    const owner = effects(twoMarks, state, 0, false, slot);
    assert.deepEqual(owner.active.find((e) => e.targetBonus)?.targetBonus, {
      benefit: '+30% DMG · 20% DEF ignore',
      reason: 'Marked target',
      remainingUs: marked.remainingUs,
    });
  }

  // A4 transfers the first target's Warrant to the third. The second mark
  // expires in an idle gap, activating A5 only for the remaining mark.
  const transferred = fromSource(`options duration=30 crit=fixed;
    chaos char lvl=80/80 awakening=[2,4,5] talent=8;
    target hp=6000 def=0 resist%=0;
    target hp=1000000000 def=0 resist%=0;
    target hp=1000000000 def=0 resist%=0;
    active chaos; chaos skill; wait(4); chaos attack:5; wait(.duration);`);
  function thirdTarget(time) {
    const state = transferred.inspectedState(transferred.stateAt(time));
    return effects(transferred, state, 0, false, 2).active.find((e) => e.targetBonus)?.targetBonus;
  }
  const before = thirdTarget(15_283_732);
  assert.equal(before.benefit, '+30% DMG · 20% DEF ignore');
  assert.equal(thirdTarget(15_283_733).benefit, '+50% DMG · 20% DEF ignore');
  assert.match(
    effect(transferred, 15_283_733, /Chaos Warrant/, 2, true).bonuses,
    /DMG Bonus 50%.*A5 active/,
  );
  assert.equal(thirdTarget(21_348_106), undefined);
  assert.deepEqual(thirdTarget(15_283_732), before);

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
