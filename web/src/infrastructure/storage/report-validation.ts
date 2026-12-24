import { relaxedCritEnabled, validateCritSummary } from '../../domain/reports/crit-overcap';
import { RATE_METRICS, type ActorAggregate } from '../../domain/contracts/trials';
import type { StoredReport } from './files';
// Validate the current bundle contract before any UI state is replaced. This
// boundary does not infer successful observations or rebuild missing run data.
import { sameObservation } from '../../domain/reports/identity';
import type { RotationWarning, ScenarioReport } from '../../domain/contracts/report';
import { validateRotationWarnings } from '../../domain/reports/rotation-warnings';
import type { ScenarioRequest } from '../../domain/contracts/scenario';
import { validateObservations } from '../../domain/reports/validation';
import { CLOCK_CONTRACT, TIMER_POLICY } from '../../domain/contracts/clocks';

const invalid = () => new Error('Missing or invalid simulation report data.');
const record = (value: unknown): Record<string, unknown> => {
  if (!value || typeof value !== 'object' || Array.isArray(value)) throw invalid();
  return value as Record<string, unknown>;
};
const array = (value: unknown): unknown[] => {
  if (!Array.isArray(value)) throw invalid();
  return value;
};
const count = (value: unknown) => {
  if (typeof value !== 'number' || !Number.isSafeInteger(value) || value < 0) throw invalid();
  return value;
};

const MAX_SEED = (1n << 64n) - 1n;

function seed(value: unknown): bigint {
  if (typeof value === 'number' && Number.isSafeInteger(value) && value >= 0) return BigInt(value);
  if (typeof value === 'string' && /^(0|[1-9]\d{0,19})$/.test(value)) {
    const exact = BigInt(value);
    if (exact <= MAX_SEED) return exact;
  }
  throw invalid();
}

function validateExecution(
  compiled: Record<string, unknown>,
  request: Record<string, unknown>,
  report: Record<string, unknown>,
  mentalDamage?: bigint[],
) {
  const base = record(compiled.request);
  const binding = record(request.source_replay_binding);
  if (
    report.engine_version !== compiled.engine_version ||
    report.engine_source_sha256 !== compiled.engine_source_sha256 ||
    report.combat_setup_sha256 !== record(base.source_replay_binding).program_sha256 ||
    binding.program_sha256 !== report.combat_setup_sha256 ||
    binding.replay_seed !== request.seed ||
    report.seed !== request.seed ||
    !sameObservation(report.stochastic_crit, request.stochastic_crit) ||
    relaxedCritEnabled(base.relaxed_crit) !== relaxedCritEnabled(request.relaxed_crit) ||
    (report.rng != null && record(report.rng).seed !== request.seed) ||
    typeof report.success !== 'boolean' ||
    report.status !== (report.success ? 'ok' : 'failed')
  )
    throw invalid();

  // Live actions and sampled incoming damage can differ between trials.
  for (const key of [
    'schema_version',
    'content_id',
    'clock_contract',
    'timer_policy',
    'absolute_limit_us',
    'relative_duration_us',
    'stop',
    'active_actor_index',
    'actors',
    'targets',
    'combat_stamina',
    'stochastic_crit',
    'action_admission_order',
    'action_timing',
  ])
    if (!sameObservation(base[key], request[key])) throw invalid();
  return validateObservations(
    request as unknown as ScenarioRequest,
    report as unknown as ScenarioReport,
    undefined,
    undefined,
    mentalDamage,
  ).crit;
}

export function validateReportBundle(
  bundle: Record<string, unknown>,
): asserts bundle is Record<string, unknown> & StoredReport {
  if (bundle.schema_version !== 1 || typeof bundle.source !== 'string' || !bundle.source.trim())
    throw invalid();
  const aggregate = record(bundle.aggregate),
    report = record(bundle.report),
    request = record(bundle.request),
    compiled = record(bundle.compiled),
    party = record(bundle.party),
    samples = array(bundle.samples);
  const completed = count(aggregate.completed),
    requested = count(aggregate.requested),
    firstSeed = seed(request.seed),
    lastSeed = firstSeed + BigInt(requested) - 1n,
    partial = completed < requested;
  if (
    !completed ||
    completed > requested ||
    samples.length !== completed ||
    bundle.trials !== requested ||
    compiled.trials !== requested ||
    record(compiled.input).source !== bundle.source ||
    seed(record(compiled.request).seed) !== firstSeed ||
    lastSeed > MAX_SEED ||
    bundle.partial !== partial
  )
    throw invalid();
  if (
    typeof bundle.cancelled !== 'boolean' ||
    (bundle.cancelled && !partial) ||
    (bundle.failure !== null &&
      (typeof bundle.failure !== 'string' || !bundle.failure.trim() || bundle.cancelled))
  )
    throw invalid();
  for (const key of ['quality', 'game_dps_computed']) {
    if (
      typeof aggregate[key] !== (key === 'quality' ? 'string' : 'boolean') ||
      typeof report[key] !== (key === 'quality' ? 'string' : 'boolean')
    )
      throw invalid();
  }
  for (const key of ['actors', 'sources', 'energy_sources', 'targets', 'timeline'])
    array(aggregate[key]);
  const metrics = record(aggregate.metrics);
  if (request.clock_contract !== CLOCK_CONTRACT || request.timer_policy !== TIMER_POLICY)
    throw new Error('Unsupported combat clock contract or timer policy. Regenerate this report.');
  for (const key of [
    'damage',
    'duration',
    'absolute_duration',
    'hits',
    'events',
    'gross_healing',
    'healing',
    'excess_healing',
    'shield_absorbed',
  ]) {
    const stats = record(metrics[key]);
    for (const field of ['mean', 'min', 'max', 'std'])
      if (typeof stats[field] !== 'number' || !Number.isFinite(stats[field])) throw invalid();
  }
  const durations = validateSamples(samples, firstSeed, request);
  // Compare playback against the already validated first row, including both SHP rates.
  const firstSample = record(samples[0]);
  const firstSampleDps = record(firstSample.dps);
  const firstSampleShp = record(firstSample.shp);
  const reportShp = record(report.available_shield_hp);
  if (
    firstSample.relative_elapsed_us !== report.relative_elapsed_us ||
    firstSample.absolute_elapsed_us !== report.absolute_elapsed_us ||
    firstSample.damage !== report.total_damage_dealt ||
    firstSample.hits !== report.hits_settled ||
    firstSample.events !== report.total_events_processed ||
    (firstSampleDps.relative === null) !== !report.game_dps_computed ||
    firstSampleShp.relative !== reportShp.relative ||
    firstSampleShp.absolute !== reportShp.absolute
  )
    throw invalid();
  const extent = durations.absolute.max / 1e6;
  const timeline = array(aggregate.timeline);
  if (extent === 0 && timeline.length) throw invalid();
  if (extent > 0 && record(timeline.at(-1)).time !== extent) throw invalid();
  for (const key of [
    'hit_receipts',
    'healing_receipts',
    'state_timeline',
    'trace',
    'final_actor_states',
    'final_target_states',
  ])
    array(report[key]);
  record(report.final_buff_state);
  array(record(report.final_buff_state).instances);
  for (const hit of array(report.hit_receipts)) count(record(hit).metadata_id);
  const actors = array(request.actors);
  validateRotationWarnings(
    aggregate.rotation_warnings as RotationWarning[] | undefined,
    actors.length,
    completed,
  );
  const summaries = array(aggregate.actors);
  if (
    array(party.actors).length !== actors.length ||
    summaries.length !== actors.length ||
    !array(request.targets).length
  )
    throw invalid();
  for (const [slot, actor] of array(party.actors).entries()) {
    const row = record(actor);
    const config = record(actors[slot]);
    const summary = record(summaries[slot]);
    if (
      typeof row.character_id !== 'string' ||
      row.character_id !== config.character_id ||
      config.slot !== slot ||
      summary.slot !== slot ||
      summary.character_id !== row.character_id ||
      row.gender !== config.gender ||
      (row.gender !== undefined &&
        (row.character_id !== 'character:1046' ||
          (row.gender !== 'male' && row.gender !== 'female')))
    )
      throw invalid();
    record(config.static_stats);
    record(row.static_stats);
    record(row.build_decomposition);
    array(row.awakening);
    array(row.talent_levels);
    if (!Number.isSafeInteger(row.purchased_qte_level) || Number(row.purchased_qte_level) < 1)
      throw invalid();
  }
  for (const target of array(request.targets)) record(target);
  array(request.actions);
  for (const key of ['actionLocations', 'occurrences', 'warnings']) array(bundle[key]);
  if (
    compiled.schema_version !== 1 ||
    request.schema_version !== 1 ||
    typeof compiled.engine_version !== 'string' ||
    typeof compiled.engine_source_sha256 !== 'string' ||
    typeof report.combat_setup_sha256 !== 'string' ||
    !/^[0-9a-f]{64}$/.test(report.combat_setup_sha256) ||
    report.success !== true ||
    report.execution_completed !== true
  )
    throw invalid();
  const firstMental = Array<bigint>(actors.length).fill(0n);
  const firstCrit = validateExecution(compiled, request, report, firstMental);
  validateStatistics(aggregate, metrics, durations, firstMental);
  let actorHits = 0;
  for (const [slot, summary] of summaries.entries()) {
    const actor = summary as ActorAggregate;
    validateCritSummary(actor, completed, firstCrit?.[slot]);
    actorHits += Math.round(actor.hits.mean * completed);
  }
  if (
    firstCrit &&
    actorHits !== samples.reduce<number>((sum, row) => sum + count(record(row).hits), 0)
  )
    throw invalid();

  if (bundle.failed_trial !== null) {
    const failed = record(bundle.failed_trial),
      execution = record(failed.execution),
      failedRequest = record(execution.request),
      failedReport = record(execution.report),
      failedSeed = seed(failedRequest.seed);
    // A snapshot can omit unpublished successes before the failed trial.
    // Pending energy gates can have success=true with incomplete execution.
    if (
      !bundle.failure ||
      !partial ||
      !sameObservation(failed.compiled, compiled) ||
      execution.source !== bundle.source ||
      failedSeed < firstSeed + BigInt(completed) ||
      failedSeed > lastSeed ||
      failedReport.execution_completed !== false ||
      failedReport.game_dps_computed !== false
    )
      throw new Error('Invalid simulation report data: failed trial does not match the run.');
    array(execution.action_locations);
    array(execution.occurrences);
    array(failedRequest.actions);
    if (execution.diagnostic !== null) record(execution.diagnostic);
    if (execution.failure_context !== null) record(execution.failure_context);
    validateExecution(compiled, failedRequest, failedReport);
  }
}

function validateSamples(samples: unknown[], firstSeed: bigint, request: Record<string, unknown>) {
  const durations = {
    relative: { min: Infinity, max: 0 },
    absolute: { min: Infinity, max: 0 },
  };
  for (const [index, sample] of samples.entries()) {
    const row = record(sample);
    if (seed(row.seed) !== firstSeed + BigInt(index))
      throw new Error(
        'Invalid simulation report data: samples are outside the requested seed sequence.',
      );
    for (const key of ['damage', 'relative_elapsed_us', 'absolute_elapsed_us', 'hits', 'events'])
      if (typeof row[key] !== 'number' || !Number.isFinite(row[key])) throw invalid();
    const relative = count(row.relative_elapsed_us),
      absolute = count(row.absolute_elapsed_us);
    if (relative > absolute || absolute > count(request.absolute_limit_us)) throw invalid();
    durations.relative.min = Math.min(durations.relative.min, relative);
    durations.relative.max = Math.max(durations.relative.max, relative);
    durations.absolute.min = Math.min(durations.absolute.min, absolute);
    durations.absolute.max = Math.max(durations.absolute.max, absolute);

    for (const key of RATE_METRICS) {
      const pair = record(row[key]);
      for (const [clock, elapsed] of [
        ['relative', relative],
        ['absolute', absolute],
      ] as const) {
        const rate = pair[clock];
        if (
          elapsed === 0
            ? rate !== null
            : typeof rate !== 'number' || !Number.isFinite(rate) || rate < 0
        )
          throw invalid();
      }
    }
    const dpsPair = record(row.dps);
    if (relative > 0 && dpsPair.relative !== (row.damage as number) / (relative / 1e6))
      throw invalid();
    if (absolute > 0 && dpsPair.absolute !== (row.damage as number) / (absolute / 1e6))
      throw invalid();
  }
  return durations;
}

function validateStatistics(
  aggregate: Record<string, unknown>,
  metrics: Record<string, unknown>,
  durations: ReturnType<typeof validateSamples>,
  firstMental: bigint[],
) {
  const statistics = (value: unknown) => {
    const stats = record(value);
    for (const key of ['count', 'mean', 'min', 'max', 'std', 'p25', 'p50', 'p75'])
      if (typeof stats[key] !== 'number' || !Number.isFinite(stats[key])) throw invalid();
  };
  const rate = (value: unknown) => {
    const pair = record(value);
    for (const b of ['relative', 'absolute'] as const) {
      if (durations[b].min > 0) statistics(pair[b]);
      else if (pair[b] !== null) throw invalid();
    }
    return pair;
  };
  for (const key of RATE_METRICS) rate(metrics[key]);
  for (const [slot, row] of array(aggregate.actors).entries()) {
    const actor = record(row);
    if (actor.mental_dps === undefined || actor.mental_damage === undefined)
      throw new Error('Report is missing the Mental damage breakdown. Regenerate this report.');
    const totalDps = rate(actor.dps);
    const mentalDps = rate(actor.mental_dps);
    for (const key of ['damage', 'mental_damage', 'hits', 'energy', 'granted', 'effective'])
      statistics(actor[key]);
    const damage = record(actor.damage).mean as number;
    const stats = record(actor.mental_damage);
    const mental = stats.mean as number;
    const first = Number(firstMental[slot]);
    if (
      stats.count !== aggregate.completed ||
      mental < 0 ||
      mental > damage ||
      first < (stats.min as number) ||
      first > (stats.max as number) ||
      (aggregate.completed === 1 && mental !== first)
    )
      throw invalid();
    for (const basis of ['relative', 'absolute'] as const) {
      const { min, max } = durations[basis];
      if (min === 0) continue;
      const dps = record(mentalDps[basis]).mean as number;
      // The mean of per-trial rates is bounded by the longest and shortest trials.
      if (
        dps > (record(totalDps[basis]).mean as number) ||
        dps < (mental / (max / 1e6)) * (1 - 1e-12) ||
        dps > (mental / (min / 1e6)) * (1 + 1e-12)
      )
        throw invalid();
    }
    const field = record(actor.field);
    statistics(field.relative);
    statistics(field.absolute);
    for (const value of Object.values(record(actor.actions))) statistics(value);
    if (actor.action_damage === undefined)
      throw new Error('Report is missing the action damage breakdown. Regenerate this report.');
    let groupedDamage = 0;
    for (const value of Object.values(record(actor.action_damage))) {
      if (typeof value !== 'number' || !Number.isFinite(value) || value < 0) throw invalid();
      groupedDamage += value;
    }
    if (Math.abs(groupedDamage - damage) > damage * 1e-12) throw invalid();
  }
  for (const row of array(aggregate.sources)) {
    const entry = record(row);
    count(entry.actor_index);
    if (typeof entry.ability_id !== 'string' || typeof entry.effect_id !== 'string')
      throw invalid();
    rate(entry.dps);
    for (const key of ['damage', 'hits']) statistics(entry[key]);
  }
  for (const row of array(aggregate.energy_sources)) {
    const entry = record(row);
    count(entry.actor_index);
    if (typeof entry.source !== 'string') throw invalid();
    if (typeof entry.kind !== 'string') throw invalid();
    for (const key of ['energy', 'effective', 'overflow']) statistics(entry[key]);
  }
  for (const row of array(aggregate.targets)) {
    const entry = record(row);
    count(entry.target_index);
    statistics(entry.damage);
    rate(entry.dps);
  }
  for (const row of array(aggregate.timeline)) {
    const entry = record(row);
    if (typeof entry.time !== 'number' || !Number.isFinite(entry.time)) throw invalid();
    statistics(entry.dps);
    statistics(entry.cumulative);
  }
}
