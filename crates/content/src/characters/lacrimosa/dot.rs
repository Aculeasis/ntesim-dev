use crate::HypothesisId;
use crate::runtime_api::CastContext;
use crate::simulation::ExactFraction;
use crate::simulation::events::{GameEventData, ScheduledGameEvent};
use crate::simulation::timer_queue::EventQueue as BinaryHeap;
use ntesim_core::execution::CausalPriority;
use std::collections::BTreeMap;

pub(crate) const BLOOD_DAMAGE_PACKET: &str = "GE_Player_Lacrimosa_Blood_Damage";
pub(crate) const A1_BLOOD_DAMAGE_PACKET: &str = "GE_Player_Lacrimosa_Blood_Damage_LV6";
pub(crate) const BLOOD_STACKS_PER_CAST: u32 = 5;
pub(crate) const BLOOD_STACK_CAP: u32 = 10;
const BLOOD_COEFFICIENT_CLAMP: u32 = 20;
pub(crate) const BLOOD_TICK_PERIOD_US: u64 = 1_000_000;
pub(crate) const BLOOD_BASE_DURATION_US: u64 = 3_000_000;
pub(crate) const BLOOD_A4_DURATION_US: u64 = 6_000_000;

pub(crate) const DOT_SCHEDULING_HYPOTHESIS_ID: HypothesisId =
    HypothesisId::LacrimosaNightmareDotSchedulingV1;
pub(crate) const ALL_TARGETS_HYPOTHESIS_ID: HypothesisId =
    HypothesisId::LacrimosaNightmareAllTargetsV1;

/// Per-target Nightmare aggregate state, keyed by target index in `skill::State`.
#[derive(Clone, Debug)]
pub(crate) struct NightmareTargetState {
    carrier: Option<Box<NightmareApplication>>,
    pub stacks: u32,
    pub deadline_us: u64,
    pub duration_us: u64,
    pub grid_origin_us: u64,
    pub per_stack_ratio: ntesim_core::formula::Ratio,
    pub pending_tick_seqs: Vec<u64>,
}

/// Probe-table additional coefficient: `clamp(count - 1, 0, 20)`, bypassed
/// (zero) when the expansion term is positive.
pub(crate) fn additional_coefficient(stack_count: u32, expand_positive: bool) -> u32 {
    if expand_positive || stack_count == 0 {
        return 0;
    }
    (stack_count - 1).min(BLOOD_COEFFICIENT_CLAMP)
}

/// Lazy `RemoveSingleStackAndRefreshDuration`: collapse every aggregate expiry
/// at or before `time_us`, removing one stack per elapsed duration. Expiry is
/// processed before a tick on coinciding timestamps.
pub(crate) fn effective_stacks(entry: &NightmareTargetState, time_us: u64) -> u32 {
    if entry.stacks == 0 || entry.duration_us == 0 || time_us < entry.grid_origin_us {
        return 0;
    }
    let mut stacks = entry.stacks;
    let mut deadline = entry.deadline_us;
    while stacks > 0 && deadline <= time_us {
        stacks -= 1;
        match deadline.checked_add(entry.duration_us) {
            Some(next) => deadline = next,
            None => break,
        }
    }
    stacks
}

/// Coefficient-addition term for a Blood tick settling at `time_us`:
/// `per_stack_ratio * clamp(live_count - 1, 0, 20)`. Zero when the target
/// holds no live stacks, so unmodeled packets are unaffected.
pub(crate) fn stack_ratio_add(
    nightmare: &BTreeMap<usize, NightmareTargetState>,
    target_index: usize,
    time_us: u64,
) -> Result<ExactFraction, String> {
    let Some(entry) = nightmare.get(&target_index) else {
        return ExactFraction::new(0, 1);
    };
    let additional = additional_coefficient(effective_stacks(entry, time_us), false);
    if additional == 0 {
        return ExactFraction::new(0, 1);
    }
    ExactFraction::from_ratio(entry.per_stack_ratio)?
        .mul(ExactFraction::new(u128::from(additional), 1)?)
}

fn accepted(request: &crate::simulation::GameScenarioRequest, id: HypothesisId) -> bool {
    request
        .model_assumptions
        .get(id.as_str())
        .map(String::as_str)
        == Some(id.description())
}

pub(super) fn uses_contact_application(request: &crate::simulation::GameScenarioRequest) -> bool {
    accepted(request, ALL_TARGETS_HYPOTHESIS_ID)
}

/// Raw research scenarios can select schedule-only application at the caller's
/// cast coordinate. Source scenarios apply Nightmare through packet contacts.
pub(crate) fn on_skill_or_burst(ctx: &mut CastContext<'_>) -> Result<(), String> {
    let all_targets = uses_contact_application(ctx.request);
    if !accepted(ctx.request, DOT_SCHEDULING_HYPOTHESIS_ID) {
        if all_targets {
            return Err("multi-target Nightmare requires its accepted DoT scheduling model".into());
        }
        return Ok(());
    }
    if all_targets {
        if ctx.ability_id == "GA_Lacrimosa_Skill" {
            ctx.scope_primary_aoe("GE_Player_Lacrimosa_Skill1_Damage")?;
        }
        return Ok(());
    }
    ctx.record_hypothesis(DOT_SCHEDULING_HYPOTHESIS_ID)?;
    let coordinate = ctx
        .native_array_index
        .ok_or("Lacrimosa Nightmare DoT requires an admitted native coordinate")?;
    let application = NightmareApplication::new(
        ctx.request,
        ctx.config,
        ctx.action_metadata,
        ctx.actor_index,
        ctx.command_index,
        coordinate,
    )?;
    application.apply_target(
        ctx.actor.character.lacrimosa_mut()?,
        ctx.queue,
        ctx.sequence,
        0,
        ctx.hit_time_us,
        BLOOD_STACKS_PER_CAST,
    )
}

pub(crate) fn on_hit(ctx: &mut crate::runtime_api::ActorHitContext<'_>) -> Result<(), String> {
    // Blood producer's hit-class map. The client describes one stack per
    // connected packet for the normal attacks with a default map entry.
    let stacks = match ctx.damage_effect_id.strip_prefix("GE_Player_Lacrimosa_") {
        Some("Skill1_Damage" | "UltraSkill2_Damage") => BLOOD_STACKS_PER_CAST,
        Some(
            "Melee1_Damage"
            | "Melee2_Damage"
            | "Melee3_Damage"
            | "Melee4_Damage"
            | "Melee5_Damage"
            | "Melee6_Damage"
            | "B_Melee1_Damage"
            | "B_Melee2_Damage"
            | "B_Melee3_Damage"
            | "B_Melee3_1_Damage"
            | "B_Melee3_Explode_Damage"
            | "B_Melee4_Damage"
            | "B_Melee5_Damage"
            | "B_Melee6_Damage"
            | "B_Melee7_Damage"
            | "B_Melee8_Damage"
            | "Pan_Damage"
            | "SwitchModB_Damage"
            | "AirAttack_Damage"
            | "PerfectEvadeAttack_Damage"
            | "PerfectEvadeAttack_1_Damage"
            | "UltraSkillModB2_Damage",
        ) => ctx.resource_multiplier,
        _ => return Ok(()),
    };
    if !ctx.target_alive || ctx.actor.hp == 0 || !uses_contact_application(ctx.request) {
        return Ok(());
    }
    if !accepted(ctx.request, DOT_SCHEDULING_HYPOTHESIS_ID) {
        return Err("multi-target Nightmare requires its accepted DoT scheduling model".into());
    }
    for model in [DOT_SCHEDULING_HYPOTHESIS_ID, ALL_TARGETS_HYPOTHESIS_ID] {
        crate::runtime_api::record_hypothesis_id(ctx.request, ctx.execution_assumptions, model)?;
    }
    let coordinate = normal_coordinate(ctx.config)?;
    let application = NightmareApplication::new(
        ctx.request,
        ctx.config,
        ctx.action_metadata,
        ctx.actor_index,
        ctx.command_index,
        coordinate,
    )?;
    crate::runtime_api::increment_sequence(ctx.sequence)?;
    ctx.queue.push(ScheduledGameEvent {
        time_us: ctx.time_us,
        priority: CausalPriority::ProcCallback,
        seq: *ctx.sequence,
        data: GameEventData::Content(crate::callbacks::ContentEvent::LacrimosaNightmareApply {
            application,
            target_index: ctx.target_index,
            stacks,
        }),
    });
    Ok(())
}

fn normal_coordinate(config: &crate::simulation::GameActorConfig) -> Result<usize, String> {
    let (breakthrough, _) = ntesim_data::skill_levels::breakthrough_stage(
        &config.character_id,
        config.character_level,
        config.character_max_level,
    )?;
    let purchased = config
        .talent_levels
        .map_or(config.purchased_skill_level, |levels| levels[0]);
    let array_index = crate::build::preview_projection::effective_skill_array_index(
        ntesim_data::skill_levels::frozen::tables(),
        &config.character_id,
        "GA_Lacrimosa_Melee",
        purchased,
        breakthrough,
        &config.awakening,
    )?;
    usize::try_from(array_index).map_err(|_| "Nightmare Normal coordinate exceeds usize".into())
}

fn replace_target(
    character: &mut super::skill::State,
    target_index: usize,
    apply_us: u64,
    duration_us: u64,
    per_stack_ratio: ntesim_core::formula::Ratio,
    added_stacks: u32,
) -> Result<(Vec<u64>, Vec<u64>), String> {
    let previous = character.nightmare.remove(&target_index);
    let (stale, live, prev_grid_origin_us) = match previous {
        Some(entry) => {
            let live = effective_stacks(&entry, apply_us);
            (entry.pending_tick_seqs, live, Some(entry.grid_origin_us))
        }
        None => (Vec::new(), 0, None),
    };
    let stacks = live.saturating_add(added_stacks).min(BLOOD_STACK_CAP);
    let grid_origin_us = if live > 0 {
        prev_grid_origin_us.unwrap_or(apply_us)
    } else {
        apply_us
    };
    let entry_deadline_us = apply_us
        .checked_add(duration_us)
        .ok_or("Lacrimosa Nightmare DoT deadline overflow")?;
    let mut plan = Vec::with_capacity(
        usize::try_from(stacks).unwrap_or(0)
            * usize::try_from(duration_us / BLOOD_TICK_PERIOD_US + 1).unwrap_or(4),
    );
    if stacks > 0 && duration_us > 0 {
        let mut tick_us = if apply_us < grid_origin_us {
            grid_origin_us
                .checked_add(BLOOD_TICK_PERIOD_US)
                .ok_or("Lacrimosa Nightmare DoT first tick overflow")?
        } else {
            let steps = (apply_us - grid_origin_us) / BLOOD_TICK_PERIOD_US + 1;
            let offset = steps
                .checked_mul(BLOOD_TICK_PERIOD_US)
                .ok_or("Lacrimosa Nightmare DoT first tick overflow")?;
            grid_origin_us
                .checked_add(offset)
                .ok_or("Lacrimosa Nightmare DoT first tick overflow")?
        };
        let mut rem_stacks = stacks;
        let mut deadline = entry_deadline_us;
        loop {
            while rem_stacks > 0 && deadline <= tick_us {
                rem_stacks -= 1;
                match deadline.checked_add(duration_us) {
                    Some(next) => deadline = next,
                    None => break,
                }
            }
            if rem_stacks == 0 {
                break;
            }
            plan.push(tick_us);
            tick_us = match tick_us.checked_add(BLOOD_TICK_PERIOD_US) {
                Some(next) => next,
                None => break,
            };
        }
    }
    let entry = NightmareTargetState {
        carrier: None,
        stacks,
        deadline_us: entry_deadline_us,
        duration_us,
        grid_origin_us,
        per_stack_ratio,
        pending_tick_seqs: Vec::new(),
    };
    character.nightmare.insert(target_index, entry);
    Ok((stale, plan))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct NightmareApplication {
    pub(crate) actor_index: usize,
    pub(crate) command_index: usize,
    duration_us: u64,
    per_stack_ratio: ntesim_core::formula::Ratio,
    scaling_stat: crate::simulation::NativeScalingStat,
    metadata: std::sync::Arc<crate::simulation::metadata::ActionPacketMetadata>,
}

impl NightmareApplication {
    fn new(
        request: &crate::simulation::GameScenarioRequest,
        config: &crate::simulation::GameActorConfig,
        action: &crate::simulation::metadata::ActionMetadata,
        actor_index: usize,
        command_index: usize,
        coordinate: usize,
    ) -> Result<Self, String> {
        use crate::simulation::metadata::{
            ActionPacketBinding, ActionPacketBindingKind, ActionPacketMetadata, MetadataProvenance,
        };
        let effect = if config.awakening.has_effect(1) {
            A1_BLOOD_DAMAGE_PACKET
        } else {
            BLOOD_DAMAGE_PACKET
        };
        let duration_us = if config.awakening.has_effect(4) {
            BLOOD_A4_DURATION_US
        } else {
            BLOOD_BASE_DURATION_US
        };
        let tables = ntesim_data::skill_levels::frozen::tables();
        let coefficient = crate::build::resolve_native_packet_coefficient(
            tables,
            &crate::build::PacketCoefficientRequest {
                content_id: &request.content_id,
                character_id: &config.character_id,
                ability_id: "GA_Lacrimosa_Melee",
                damage_effect_id: effect,
                array_index: coordinate
                    .try_into()
                    .map_err(|_| "Lacrimosa Nightmare DoT coordinate exceeds u32")?,
                research_metadata: None,
                model_assumptions: &request.model_assumptions,
            },
        )?;
        let (mut packet, ga_name) = crate::simulation::metadata::cached_packet_by_id(
            &request.content_id,
            tables,
            effect,
            &request.model_assumptions,
        )?;
        packet
            .semantic_tags
            .insert(crate::characters::packet_semantics::DOT_DAMAGE_TAG.to_owned());
        let provenance = Some(MetadataProvenance::AcceptedModelHypothesis {
            id: DOT_SCHEDULING_HYPOTHESIS_ID.as_str().into(),
            description: DOT_SCHEDULING_HYPOTHESIS_ID.description().into(),
        });
        packet.semantic_provenance = provenance.clone();
        Ok(Self {
            actor_index,
            command_index,
            duration_us,
            per_stack_ratio: coefficient.rate,
            scaling_stat: coefficient.scaling_stat,
            metadata: std::sync::Arc::new(ActionPacketMetadata {
                action: action.clone().into(),
                packet: packet.into(),
                binding: ActionPacketBinding {
                    energy_group_id: None,
                    kind: ActionPacketBindingKind::OwnerChild,
                    initiating_ability_id: action.ability_id.clone(),
                    packet_ga_name: ga_name,
                    provenance,
                },
            }),
        })
    }

    fn apply_target(
        &self,
        character: &mut super::skill::State,
        queue: &mut BinaryHeap,
        sequence: &mut u64,
        target_index: usize,
        apply_us: u64,
        added_stacks: u32,
    ) -> Result<(), String> {
        let (stale_seqs, tick_plan) = replace_target(
            character,
            target_index,
            apply_us,
            self.duration_us,
            self.per_stack_ratio,
            added_stacks,
        )?;
        if !stale_seqs.is_empty() {
            queue.retain_raw(|_, event| !stale_seqs.contains(&event.seq));
        }

        let mut pending_tick_seqs = Vec::with_capacity(tick_plan.len());
        for tick_us in tick_plan {
            crate::runtime_api::increment_sequence(sequence)?;
            queue.push(ScheduledGameEvent {
                time_us: tick_us,
                priority: CausalPriority::HitDelivery,
                seq: *sequence,
                data: GameEventData::HitDelivery {
                    command_index: self.command_index,
                    actor_index: self.actor_index,
                    target_index,
                    ability_id: self.metadata.action.ability_id.clone(),
                    damage_effect_id: self.metadata.packet.damage_effect_id.clone(),
                    atk_rate: self.per_stack_ratio,
                    scaling_stat: self.scaling_stat,
                    metadata: self.metadata.clone(),
                },
            });
            pending_tick_seqs.push(*sequence);
        }
        let target_state = character
            .nightmare
            .get_mut(&target_index)
            .ok_or("Lacrimosa Nightmare DoT state missing after apply")?;
        target_state.pending_tick_seqs = pending_tick_seqs;
        target_state.carrier = Some(Box::new(self.clone()));
        Ok(())
    }
}

pub(crate) fn apply(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    application: NightmareApplication,
    target_index: usize,
    stacks: u32,
) -> Result<(), String> {
    let owner = &mut ctx.state.actors[application.actor_index];
    if owner.hp == 0 || ctx.state.targets[target_index].hp_current == 0 {
        return Ok(());
    }
    application.apply_target(
        owner.character.lacrimosa_mut()?,
        ctx.queue,
        ctx.sequence,
        target_index,
        ctx.state.current_time_us,
        stacks,
    )
}

pub(crate) fn spread_carrier(
    actor: &crate::simulation::state::ActorRuntime,
    target: usize,
    now: u64,
) -> Option<(NightmareApplication, u32)> {
    let crate::characters::RuntimeState::Lacrimosa(state) = &actor.character else {
        return None;
    };
    if actor.hp == 0 {
        return None;
    }
    let entry = state.nightmare.get(&target)?;
    let stacks = effective_stacks(entry, now);
    if stacks == 0 {
        return None;
    }
    Some(((**entry.carrier.as_ref()?).clone(), stacks))
}
pub(crate) fn spread(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    application: NightmareApplication,
    stacks: u32,
) -> Result<(), String> {
    let now = ctx.state.current_time_us;
    for (target, actor) in ctx.state.targets.iter().enumerate() {
        if actor.hp_current == 0 {
            continue;
        }
        application.apply_target(
            ctx.state.actors[application.actor_index]
                .character
                .lacrimosa_mut()?,
            ctx.queue,
            ctx.sequence,
            target,
            now,
            stacks,
        )?;
    }
    Ok(())
}

pub(crate) fn attached_dot_stacks(
    actor: &crate::simulation::state::ActorRuntime,
    target: usize,
    now: u64,
) -> u32 {
    match &actor.character {
        crate::characters::RuntimeState::Lacrimosa(state) => state
            .nightmare
            .get(&target)
            .map(|entry| effective_stacks(entry, now))
            .unwrap_or(0),
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(
        stacks: u32,
        deadline_us: u64,
        duration_us: u64,
        grid_origin_us: u64,
    ) -> NightmareTargetState {
        NightmareTargetState {
            carrier: None,
            stacks,
            deadline_us,
            duration_us,
            grid_origin_us,
            per_stack_ratio: ntesim_core::formula::Ratio {
                numerator: 103,
                denominator: 1000,
            },
            pending_tick_seqs: Vec::new(),
        }
    }

    #[test]
    fn additional_coefficient_matches_probe_table() {
        // Cau_LacrimosaBloodDam probes: 0->0, 1->0, 3->2, 10->9, 30->20.
        for (count, expected) in [(0, 0), (1, 0), (3, 2), (10, 9), (30, 20), (21, 20)] {
            assert_eq!(
                additional_coefficient(count, false),
                expected,
                "count {count}"
            );
        }
        // Positive expansion bypasses the added coefficient.
        assert_eq!(additional_coefficient(10, true), 0);
    }

    #[test]
    fn effective_stacks_removes_one_per_duration_with_expiry_before_tick() {
        let state = entry(5, 3_000_000, 3_000_000, 0);
        // Before the first expiry the full 5 stacks are live.
        assert_eq!(effective_stacks(&state, 2_999_999), 5);
        // At the coinciding timestamp the expiry wins: 4 stacks at t=3.
        assert_eq!(effective_stacks(&state, 3_000_000), 4);
        assert_eq!(effective_stacks(&state, 5_999_999), 4);
        assert_eq!(effective_stacks(&state, 6_000_000), 3);
        assert_eq!(effective_stacks(&state, 12_000_000), 1);
        assert_eq!(effective_stacks(&state, 14_999_999), 1);
        // The last stack is removed at t=15; nothing ticks afterwards.
        assert_eq!(effective_stacks(&state, 15_000_000), 0);
        assert_eq!(effective_stacks(&state, 60_000_000), 0);
    }

    #[test]
    fn effective_stacks_collapses_expiries_before_reapply() {
        // 10 stacks applied at t=0 with deadline t=3; reapply lands at t=4.
        let state = entry(10, 3_000_000, 3_000_000, 0);
        assert_eq!(effective_stacks(&state, 4_000_000), 9);
    }
}
