use super::model::{ACTOR_METRICS, CritObservation, Observation, SUPPORT_METRICS, Sample, Values};
use ntesim_content::simulation::analysis::{
    accumulate_shield_absorption, damage_bin_count, damage_bucket_us, energy_source_remainder,
};
use ntesim_content::simulation::{
    CompletedSourceTrial, CritOvercap, GameEnergySource, GameScenarioReport, GameScenarioRequest,
    PlayerInput,
    report_actions::{ActorDamage, admitted_action_kind, damage_action_kind, player_action_kind},
};
use ntesim_content::simulation::{
    PreparedSourceScenario, SourceScenarioReport, SourceTrialOutcome,
};
use ntesim_contracts::TimeBasisPair;
use std::collections::BTreeMap;
#[cfg(test)]
use {ntesim_content::simulation::GameActorShieldSummary, std::collections::BTreeSet};

// Compact observations move directly into the collector or a chunk response.
#[allow(clippy::large_enum_variant)]
pub enum ObservedTrial {
    Sample(Box<SourceScenarioReport>),
    Batch(Observation),
    Failed(Box<SourceScenarioReport>),
}

/// Only the first successful offset-zero trial carries a detailed sample.
pub fn execute_trials(
    program: &PreparedSourceScenario,
    offset: u64,
    count: u64,
) -> Result<impl Iterator<Item = Result<ObservedTrial, String>> + '_, String> {
    let seed = program.seed().checked_add(offset).ok_or("seed overflow")?;
    seed.checked_add(count.saturating_sub(1))
        .ok_or("seed overflow")?;
    let detail = u64::from(offset == 0 && count != 0);
    let sample = (0..detail).map(move |_| {
        let execution = Box::new(program.run_sample(seed)?);
        Ok(if crate::trials::source::completed(&execution) {
            ObservedTrial::Sample(execution)
        } else {
            ObservedTrial::Failed(execution)
        })
    });
    let batches = program
        .run_batches(seed.saturating_add(detail), count - detail)
        .map(|trial| {
            Ok(match trial? {
                SourceTrialOutcome::Completed(trial) => ObservedTrial::Batch(observe_batch(trial)),
                SourceTrialOutcome::Failed(execution) => ObservedTrial::Failed(execution),
            })
        });
    Ok(sample.chain(batches))
}

// The collector stores presentation metrics. Keep integer damage through
// settlement and binning, then project both evidence paths in the same units.
struct Measurements {
    seed: u64,
    damage: f64,
    hits: usize,
    events: usize,
    relative_elapsed_us: u64,
    absolute_elapsed_us: u64,
    shp: TimeBasisPair<f64>,
}

impl Measurements {
    fn sample(self, granted: f64, retained: f64, gross_healing: f64) -> Sample {
        let rates = |total: f64| TimeBasisPair {
            relative: (self.relative_elapsed_us > 0)
                .then(|| total / (self.relative_elapsed_us as f64 / 1e6)),
            absolute: (self.absolute_elapsed_us > 0)
                .then(|| total / (self.absolute_elapsed_us as f64 / 1e6)),
        };
        Sample {
            seed: self.seed,
            damage: self.damage,
            dps: rates(self.damage),
            eps: rates(retained),
            granted_eps: rates(granted),
            hps: rates(gross_healing),
            shp: self.shp,
            relative_elapsed_us: self.relative_elapsed_us,
            absolute_elapsed_us: self.absolute_elapsed_us,
            hits: self.hits as f64,
            events: self.events as f64,
        }
    }
}

fn actor_metrics(damage: ActorDamage, energy: u64, granted: f64, retained: f64) -> Values {
    values(ACTOR_METRICS.into_iter().zip([
        damage.total as f64,
        damage.mental as f64,
        damage.hits as f64,
        energy as f64,
        granted,
        retained,
    ]))
}

fn support_metrics([gross, applied, excess]: [f64; 3], absorbed: f64) -> Values {
    values(
        SUPPORT_METRICS
            .into_iter()
            .zip([gross, applied, excess, absorbed]),
    )
}

fn action_damage_metrics(rows: Vec<BTreeMap<&'static str, u128>>) -> Vec<Values> {
    rows.into_iter()
        .map(|damage| values(damage.into_iter().map(|(key, amount)| (key, amount as f64))))
        .collect()
}

fn crit_observations(stats: &[CritOvercap], damage: &[ActorDamage]) -> Vec<CritObservation> {
    stats
        .iter()
        .zip(damage)
        .map(|(&stats, actor)| CritObservation {
            actor_damage: actor.total,
            stats,
        })
        .collect()
}

pub fn observe_batch(trial: CompletedSourceTrial) -> Observation {
    let crit_overcap = crit_observations(&trial.crit_overcap, &trial.damage_by_actor);
    let mut actors = Vec::with_capacity(trial.final_energy.len());
    let mut granted = 0.;
    let mut retained = 0.;
    for (slot, (energy, damage)) in trial
        .final_energy
        .into_iter()
        .zip(trial.damage_by_actor)
        .enumerate()
    {
        let (gross, effective) = trial
            .energy
            .iter()
            .filter(|((actor, _, _), _)| *actor == slot)
            .fold((0., 0.), |totals, (_, energy)| {
                (totals.0 + energy.0, totals.1 + energy.1)
            });
        granted += gross;
        retained += effective;
        actors.push(actor_metrics(damage, energy, gross, effective));
    }
    Observation {
        crit_overcap,
        rotation_warnings: trial.rotation_warnings,
        quality: trial.quality,
        bucket_us: trial.bucket_us,
        sample: Measurements {
            seed: trial.seed,
            damage: trial.total_damage as f64,
            hits: trial.hits,
            events: trial.events,
            relative_elapsed_us: trial.relative_elapsed_us,
            absolute_elapsed_us: trial.absolute_elapsed_us,
            shp: trial.available_shield_hp,
        }
        .sample(granted, retained, trial.healing[0]),
        support: support_metrics(trial.healing, trial.absorbed),
        actors,
        actions: trial
            .actions
            .into_iter()
            .map(|counts| values(counts.into_iter().map(|(key, count)| (key, count as f64))))
            .collect(),
        action_damage: action_damage_metrics(trial.action_damage),
        sources: trial
            .damage_by_source
            .into_iter()
            .map(|(key, (damage, hits))| (key, (damage as f64, hits as f64)))
            .collect(),
        energy: trial.energy,
        targets: trial
            .damage_by_target
            .into_iter()
            .map(|damage| damage as f64)
            .collect(),
        bins: trial.bins,
        reactions: trial.reaction_counts,
        field_times: trial.field_times,
    }
}

fn values(values: impl IntoIterator<Item = (&'static str, f64)>) -> Values {
    // These small maps fit in a single node. Bulk collection stages a sorted Vec.
    let mut result = Values::new();
    for (key, value) in values {
        result.insert(key.into(), value);
    }
    result
}

fn count_actions(report: &GameScenarioReport, actions: &mut [Values]) -> Result<(), String> {
    // Grouped ledger rows describe categories. Only the spend stream gives
    // the number of invocations, including repetitions of the same key.
    let mut admissions = ntesim_core::FastHashMap::default();
    for entry in &report.action_metadata_ledger {
        let metadata = report
            .action_metadata(entry)
            .filter(|item| item.action.ability_id == entry.ability_id)
            .ok_or("invalid admitted ability metadata")?;
        let kind = admitted_action_kind(metadata);
        for &command in &entry.command_indices {
            let key = (command, entry.actor_index, entry.ability_id.as_str());
            if let Some(previous) = admissions.insert(key, kind)
                && previous != kind
            {
                return Err(format!("conflicting admission categories for {key:?}"));
            }
        }
    }
    let mut controls = ntesim_core::FastHashSet::default();
    for input in &report.player_input_receipts {
        let key = player_action_kind(input.input);
        *actions
            .get_mut(input.actor_index)
            .ok_or("invalid player input actor")?
            .entry(key.into())
            .or_default() += 1.;

        // Arc records its ability. A Special can bind one direct invocation
        // or just change mode. Movement never consumes a cast.
        let ability = if input.input == PlayerInput::Special {
            let mut candidates = admissions.keys().filter(|(command, actor, _)| {
                *command == input.command_index && *actor == input.actor_index
            });
            let ability = candidates.next().map(|key| key.2);
            if candidates.next().is_some() {
                return Err("ambiguous special input binding".into());
            }
            ability
        } else {
            input.ability_id.as_deref()
        };
        if let Some(ability) = ability {
            controls.insert((
                (input.command_index, input.actor_index, ability),
                input.time_us,
            ));
        }
    }
    for event in &report.trace {
        if let Some(spend) = event.energy_spend()
            && event.event_kind == "invoke_ability"
        {
            let identity = (
                spend.command_index,
                spend.recipient_actor_index,
                spend.ability_id.as_str(),
            );
            let kind = admissions
                .get(&identity)
                .ok_or_else(|| format!("missing admission metadata for {identity:?}"))?;
            if !controls.remove(&(identity, event.time_us)) {
                *actions
                    .get_mut(spend.recipient_actor_index)
                    .ok_or("invalid admitted actor")?
                    .entry((*kind).into())
                    .or_default() += 1.;
            }
        }
    }
    Ok(())
}

pub fn observe(
    request: &GameScenarioRequest,
    report: &GameScenarioReport,
    is_sample: bool,
) -> Result<Observation, String> {
    super::super::eligibility::validate_completed(report)?;
    report.validate_clocks()?;
    if is_sample {
        report.validate_state_timeline()?;
        report.damage_analysis()?;
    }
    if report.final_actor_states.len() != request.actors.len()
        || report.final_target_states.len() != request.targets.len()
        || report
            .final_target_states
            .iter()
            .enumerate()
            .any(|(i, target)| target.target_index != i)
    {
        return Err("missing or inconsistent actor/target states".into());
    }
    let bucket_us = damage_bucket_us(report.absolute_elapsed_us)?;
    let damage = accumulate_hits(request, report, bucket_us)?;
    let mut energy_acc: ntesim_core::FastHashMap<
        (usize, ntesim_content::simulation::GameEnergySource, &str),
        (f64, f64, f64),
    > = ntesim_core::FastHashMap::default();
    for event in &report.trace {
        for grant in event.iter_energy_grants() {
            let key = (
                grant.recipient_actor_index,
                grant.source,
                event.event_kind.as_str(),
            );
            let energy = energy_acc.entry(key).or_default();
            energy.0 += grant.gross as f64;
            energy.1 += grant.retained as f64;
            energy.2 += grant.overflow as f64;
        }
    }
    let mut energy = energy_acc
        .into_iter()
        .map(|((slot, source, kind), totals)| ((slot, source, kind.into()), totals))
        .collect();
    let mut actions = vec![Values::new(); request.actors.len()];
    count_actions(report, &mut actions)?;
    let crit_overcap = crit_observations(&report.crit_overcap, &damage.actors);
    let (actors, granted, retained) = settle_energy(&mut energy, request, report, damage.actors)?;
    // Autonomous healing has a second causal receipt, but settles through this canonical ledger.
    let (gross, applied, excess) =
        report
            .healing_receipts
            .iter()
            .fold((0., 0., 0.), |totals, healing| {
                (
                    totals.0 + healing.gross as f64,
                    totals.1 + healing.applied as f64,
                    totals.2 + healing.excess as f64,
                )
            });
    let absorbed = accumulate_shield_absorption(0., &report.incoming_damage_receipts);
    if report
        .available_shield_hp
        .relative
        .is_some_and(|shp| !shp.is_finite() || shp < 0.)
    {
        return Err("relative shield HP must be finite and nonnegative".into());
    }
    if report
        .available_shield_hp
        .absolute
        .is_some_and(|shp| !shp.is_finite() || shp < 0.)
    {
        return Err("absolute shield HP must be finite and nonnegative".into());
    }
    if report.relative_elapsed_us > 0 && report.available_shield_hp.relative.is_none() {
        return Err("missing relative shield HP for positive relative duration".into());
    }
    if report.absolute_elapsed_us > 0 && report.available_shield_hp.absolute.is_none() {
        return Err("missing absolute shield HP for positive absolute duration".into());
    }
    let mut sample = Measurements {
        seed: report.seed,
        damage: report.total_damage_dealt,
        hits: report.hits_settled,
        events: report.total_events_processed,
        relative_elapsed_us: report.relative_elapsed_us,
        absolute_elapsed_us: report.absolute_elapsed_us,
        shp: report.available_shield_hp,
    }
    .sample(granted, retained, gross);
    // Detailed imports can carry a completed report with an unassessed rate.
    if !report.game_dps_computed {
        sample.dps.relative = None;
        if report.dps_unavailable_reason
            != Some(ntesim_content::simulation::GameDpsUnavailableReason::ZeroRelativeDuration)
        {
            sample.dps.absolute = None;
        }
    }
    if !sample.damage.is_finite() {
        sample.dps.absolute = None;
    }
    Ok(Observation {
        crit_overcap,
        rotation_warnings: report.rotation_warnings.clone(),
        quality: report.quality.clone(),
        bucket_us,
        sample,
        support: support_metrics([gross, applied, excess], absorbed),
        actors,
        actions,
        energy,
        action_damage: action_damage_metrics(damage.actions),
        sources: damage.sources,
        targets: damage.targets,
        bins: damage.bins,
        reactions: report.reaction_counts.clone(),
        field_times: report.field_times.clone(),
    })
}

struct HitTotals {
    actors: Vec<ActorDamage>,
    actions: Vec<BTreeMap<&'static str, u128>>,
    sources: BTreeMap<super::model::SourceKey, (f64, f64)>,
    targets: Vec<f64>,
    bins: Vec<u128>,
}

fn accumulate_hits(
    request: &GameScenarioRequest,
    report: &GameScenarioReport,
    bucket_us: u64,
) -> Result<HitTotals, String> {
    let (policy, slots) = if request.relaxed_crit {
        let policy = request
            .stochastic_crit
            .as_ref()
            .ok_or("missing CRIT policy")?;
        (Some(policy), request.actors.len())
    } else {
        (None, 0)
    };
    if report.crit_overcap.len() != slots {
        return Err("CRIT statistics slot count mismatch".into());
    }
    let mut crit = vec![(CritOvercap::default(), 0_u64); slots];
    let mut sources: ntesim_core::FastHashMap<(usize, &str, &str), (u128, u128)> =
        ntesim_core::FastHashMap::default();
    let mut actors = vec![ActorDamage::default(); report.final_actor_states.len()];
    let mut action_damage = vec![BTreeMap::new(); report.final_actor_states.len()];
    let mut targets = vec![0_u128; report.final_target_states.len()];
    let mut bins = vec![0_u128; damage_bin_count(report.absolute_elapsed_us, bucket_us)];
    fn add(total: &mut u128, amount: u128) -> Result<(), String> {
        *total = total
            .checked_add(amount)
            .ok_or("rounded observation overflow")?;
        Ok(())
    }
    for hit in &report.hit_receipts {
        let amount = u128::from(hit.rounded_damage);
        let actor = actors
            .get_mut(hit.actor_index)
            .ok_or("invalid damage actor")?;
        let metadata = report
            .hit_metadata(hit)
            .ok_or("invalid damage source metadata")?;
        let packet = &metadata.packet;
        if let Some(policy) = policy
            && packet.fixed_crit_rate.is_none()
            && packet.damage_kind.uses_standard_modifiers()
            && policy.allows(
                &request.actors[hit.actor_index].character_id,
                &packet.damage_effect_id,
            )
        {
            let (stats, zero_rates) = &mut crit[hit.actor_index];
            if hit.crit_rate.numerator == 0 {
                // Owner-resolved noncritical packets also report a zero rate.
                *zero_rates += 1;
            } else {
                if hit.crit_rate.numerator >= hit.crit_rate.denominator && !hit.critical {
                    return Err("missing guaranteed critical hit".into());
                }
                stats.record(hit.crit_rate, hit.rounded_damage)?;
            }
        }
        actor.record(
            amount,
            1,
            metadata.packet.damage_kind == ntesim_core::combat::DamageKind::Mental,
        )?;
        let category = damage_action_kind(metadata);
        add(
            action_damage[hit.actor_index].entry(category).or_default(),
            amount,
        )?;
        add(
            targets
                .get_mut(hit.target_index)
                .ok_or("invalid damage target")?,
            amount,
        )?;
        let source = sources
            .entry((
                hit.actor_index,
                metadata.action.ability_id.as_str(),
                metadata.packet.damage_effect_id.as_str(),
            ))
            .or_default();
        add(&mut source.0, amount)?;
        add(&mut source.1, 1)?;
        let bin = (hit.time_us / bucket_us) as usize;
        add(
            bins.get_mut(bin).ok_or("hit outside the damage timeline")?,
            amount,
        )?;
    }
    for ((mut observed, zero_rates), declared) in crit.into_iter().zip(&report.crit_overcap) {
        let eligible = observed.eligible_hits..=observed.eligible_hits + zero_rates;
        observed.eligible_hits = declared.eligible_hits;
        if !eligible.contains(&declared.eligible_hits) || observed != *declared {
            return Err("CRIT statistics disagree with hit receipts".into());
        }
    }
    Ok(HitTotals {
        actors,
        actions: action_damage,
        targets: targets.into_iter().map(|v| v as f64).collect(),
        bins,
        sources: sources
            .into_iter()
            .map(|((actor, ability, effect), (damage, hits))| {
                (
                    (actor, ability.into(), effect.into()),
                    (damage as f64, hits as f64),
                )
            })
            .collect(),
    })
}

#[cfg(test)]
pub(super) fn calculate_available_shield_hp(
    request: &GameScenarioRequest,
    report: &GameScenarioReport,
) -> Result<ntesim_contracts::TimeBasisPair<f64>, String> {
    let initial_frame = report
        .state_timeline
        .first()
        .ok_or("missing initial state frame")?;
    if initial_frame.actors.len() != request.actors.len() {
        return Err("initial actor count differs from request".into());
    }
    let mut current_actors = initial_frame
        .actors
        .iter()
        .map(|a| a.into_summary())
        .collect::<Result<Vec<_>, _>>()?;
    for (i, actor) in current_actors.iter().enumerate() {
        if actor.slot != i {
            return Err("actor slot index mismatch in initial frame".into());
        }
        validate_shields(&actor.active_shields)?;
    }
    let mut active_actor = initial_frame.active_actor_index;
    if active_actor >= current_actors.len() {
        return Err("initial active actor index out of bounds".into());
    }
    let mut previous_time_us = initial_frame.time_us;
    let mut total_hp_us: u128 = 0;
    let mut total_relative_hp_us: u128 = 0;

    let pauses: Vec<[u64; 2]> = report
        .timer_pauses
        .as_deref()
        .unwrap_or(&[])
        .iter()
        .map(|p| [p.start_absolute_us, p.end_absolute_us])
        .collect();
    let merged_pauses = ntesim_core::kernel::timing::merge_intervals(pauses);

    for frame in &report.state_timeline[1..] {
        if frame.active_actor_index >= current_actors.len() {
            return Err("active actor index out of bounds in timeline frame".into());
        }
        if frame.time_us < previous_time_us || frame.time_us > report.absolute_elapsed_us {
            return Err("timeline frame time out of bounds".into());
        }
        if frame.time_us > previous_time_us {
            if current_actors[active_actor].hp > 0 {
                for shield in &current_actors[active_actor].active_shields {
                    let active_end = frame
                        .time_us
                        .min(shield.expires_at_us)
                        .min(report.absolute_elapsed_us);
                    if active_end > previous_time_us {
                        let dt = u128::from(active_end - previous_time_us);
                        let hp = u128::from(shield.remaining_hp);
                        let term = hp.checked_mul(dt).ok_or("shield HP*us product overflow")?;
                        total_hp_us = total_hp_us
                            .checked_add(term)
                            .ok_or("shield HP*us sum overflow")?;

                        let mut paused_us = 0_u64;
                        for &[p_start, p_end] in &merged_pauses {
                            let overlap_start = previous_time_us.max(p_start);
                            let overlap_end = active_end.min(p_end);
                            if overlap_end > overlap_start {
                                paused_us = paused_us
                                    .checked_add(overlap_end - overlap_start)
                                    .ok_or("paused overlap overflow")?;
                            }
                        }
                        let relative_dt =
                            u128::from((active_end - previous_time_us).saturating_sub(paused_us));
                        let rel_term = hp
                            .checked_mul(relative_dt)
                            .ok_or("relative shield HP*us product overflow")?;
                        total_relative_hp_us = total_relative_hp_us
                            .checked_add(rel_term)
                            .ok_or("relative shield HP*us sum overflow")?;
                    }
                }
            }
            previous_time_us = frame.time_us;
        }
        active_actor = frame.active_actor_index;
        let mut seen_slots = BTreeSet::new();
        for delta in &frame.actors {
            if delta.slot >= current_actors.len() {
                return Err("actor slot out of bounds in timeline frame".into());
            }
            if !seen_slots.insert(delta.slot) {
                return Err("duplicate actor slot in timeline frame".into());
            }
            delta.apply_to(&mut current_actors[delta.slot])?;
            validate_shields(&current_actors[delta.slot].active_shields)?;
        }
    }

    if previous_time_us < report.absolute_elapsed_us {
        return Err("timeline does not reach elapsed duration".into());
    }

    Ok(ntesim_contracts::TimeBasisPair {
        relative: if report.relative_elapsed_us > 0 {
            Some(total_relative_hp_us as f64 / report.relative_elapsed_us as f64)
        } else {
            None
        },
        absolute: (report.absolute_elapsed_us > 0)
            .then(|| total_hp_us as f64 / report.absolute_elapsed_us as f64),
    })
}

#[cfg(test)]
fn validate_shields(shields: &[GameActorShieldSummary]) -> Result<(), String> {
    let mut seen = BTreeSet::new();
    for shield in shields {
        if !seen.insert(&shield.id) {
            return Err(format!("duplicate shield id {}", shield.id));
        }
        if shield.remaining_hp > shield.max_hp {
            return Err(format!(
                "shield {} remaining HP {} exceeds max HP {}",
                shield.id, shield.remaining_hp, shield.max_hp
            ));
        }
    }
    Ok(())
}

fn settle_energy(
    energy: &mut super::model::EnergyTotals,
    request: &GameScenarioRequest,
    report: &GameScenarioReport,
    damage: Vec<ActorDamage>,
) -> Result<(Vec<Values>, f64, f64), String> {
    let mut actors = Vec::with_capacity(damage.len());
    let mut total_granted = 0.;
    let mut total_retained = 0.;
    for (slot, state) in report.final_actor_states.iter().enumerate() {
        if state.slot != slot || state.character_id != request.actors[slot].character_id {
            return Err("actor state identity differs from request".into());
        }
        let retained = state
            .granted_energy
            .checked_sub(state.overflow_energy)
            .ok_or("energy overflow exceeds granted energy")?;
        let timepiece = state.fractional_resources.contains_key("hotori.timepiece");
        if (!timepiece && state.initial_energy != request.actors[slot].initial_energy)
            || state.energy > state.energy_capacity
            || u128::from(state.initial_energy) + u128::from(state.granted_energy)
                != u128::from(state.spent_energy)
                    + u128::from(state.overflow_energy)
                    + u128::from(state.energy)
        {
            return Err("actor energy ledger does not conserve energy".into());
        }
        let sums = energy
            .iter()
            .filter(|((actor, _, _), _)| *actor == slot)
            .fold((0., 0., 0.), |s, (_, e)| (s.0 + e.0, s.1 + e.1, s.2 + e.2));
        if timepiece {
            let recovery =
                energy_source_remainder(state.granted_energy, state.overflow_energy, sums)?;
            if recovery.0 > 0. {
                energy.insert(
                    (
                        slot,
                        GameEnergySource::HotoriTimepiece,
                        "hotori_timepiece_recovery".into(),
                    ),
                    recovery,
                );
            }
        } else if sums.0 != state.granted_energy as f64
            || sums.2 != state.overflow_energy as f64
            || sums.1 != retained as f64
        {
            return Err(
                "Energy source trace does not reconcile with gross/retained/overflow ledger."
                    .into(),
            );
        }
        actors.push(actor_metrics(
            damage[slot],
            state.energy,
            state.granted_energy as f64,
            retained as f64,
        ));
        total_granted += state.granted_energy as f64;
        total_retained += retained as f64;
    }
    Ok((actors, total_granted, total_retained))
}
