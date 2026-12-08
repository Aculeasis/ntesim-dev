use super::parameters::PARAMETERS;
use crate::HypothesisId;
use crate::runtime_api::CastContext;

#[derive(Clone, Debug, Default)]
pub(crate) struct State {
    pub(crate) bat_evade_until_us: u64,
    pub(crate) baicang_tag_until_us: u64,
    pub(crate) melee: bool,
    pub(crate) normal_stage: usize,
    pub(crate) normal_started_us: Option<u64>,
    pub(crate) next_normal: Option<(u64, HypothesisId)>,
    pub(super) skill_followup_until_world_us: Option<u64>,
    pub(crate) gift: super::gift::State,
    pub(crate) nightmare: std::collections::BTreeMap<usize, super::dot::NightmareTargetState>,
    pub(crate) sleep_in: super::sleep_in::State,
    pub(crate) free_support_until_us: u64,
    pub(crate) free_support_cd_until_us: u64,
}

pub(crate) const FORM_HYPOTHESIS_ID: HypothesisId = HypothesisId::LacrimosaFormsV1;

pub(crate) const CHAIN_HYPOTHESIS_ID: HypothesisId = HypothesisId::LacrimosaRangedNormalChainV1;

pub(crate) const PACKETS_HYPOTHESIS_ID: HypothesisId = HypothesisId::LacrimosaSkillBurstPacketsV1;

pub(crate) const ALL_IN_RANGE_HYPOTHESIS_ID: HypothesisId =
    HypothesisId::LacrimosaAoeAllInRangeDummyV1;

// Lacrimosa_Skill_001's Skill.2 notify installs the Melee5 carrier for 1s.
const SKILL_FOLLOWUP_NOTIFY_US: u64 = 471_370;
const SKILL_FOLLOWUP_DURATION_US: u64 = 1_000_000;
// The Melee5 carrier is already active when Skill1 opens AnySkill.
const SKILL_NORMAL_CANCEL_US: u64 = 586_500;
const MORNING_SWAP_US: u64 = 548_533;

pub(crate) fn morning_swap_deadline(actor: &crate::simulation::state::ActorRuntime) -> Option<u64> {
    actor.locked_until_us.checked_sub(
        super::gift::MORNING_TIMING
            .0
            .saturating_sub(MORNING_SWAP_US),
    )
}

pub(crate) fn recovery_override(
    actor: &crate::simulation::state::ActorRuntime,
    ability: &str,
    now: u64,
) -> Option<(u64, HypothesisId)> {
    let crate::characters::RuntimeState::Lacrimosa(state) = &actor.character else {
        return None;
    };
    if let Some(gate) = super::support::followup(actor, ability) {
        return Some(gate);
    }
    match ability {
        "GA_Lacrimosa_Melee" => state.next_normal,
        // Both ordinary Evade montages admit Skill at frame zero. The
        // perfect-dodge handler clears the ordinary Evade carrier.
        "GA_Lacrimosa_Skill" if state.bat_evade_until_us > now => {
            Some((actor.last_action_start_us, FORM_HYPOTHESIS_ID))
        }
        _ => state
            .next_normal
            .map(|(_, model)| (actor.locked_until_us, model)),
    }
}

fn handle_form_switch(ctx: &mut CastContext<'_>, packet: Option<&str>) -> Result<bool, String> {
    if ctx.ability_id == "GA_Lacrimosa_Melee"
        && matches!(
            packet,
            Some("GE_Player_Lacrimosa_Pan_Damage" | "GE_Player_Lacrimosa_SwitchModB_Damage")
        )
    {
        ctx.record_hypothesis(FORM_HYPOTHESIS_ID)?;
        let melee = ctx.actor.character.lacrimosa_mut()?.melee;
        let expected = if melee {
            "GE_Player_Lacrimosa_Pan_Damage"
        } else {
            "GE_Player_Lacrimosa_SwitchModB_Damage"
        };
        if packet != Some(expected) {
            return Err("Lacrimosa special packet disagrees with current form".into());
        }
        ctx.scope_primary_aoe(expected)?;
        if melee {
            ctx.schedule_native_aoe_packet(expected, ctx.hit_time_us)?;
        }
        let state = ctx.actor.character.lacrimosa_mut()?;
        state.melee = !melee;
        state.normal_stage = 0;
        state.normal_started_us = None;
        return Ok(true);
    }
    Ok(false)
}

fn handle_melee(ctx: &mut CastContext<'_>) -> Result<(), String> {
    if ctx
        .packet_metadata
        .map(|packet| packet.damage_effect_id.as_str())
        != super::primary_packet("GA_Lacrimosa_Melee")
    {
        return Err(
            "Lacrimosa ranged normal chain requires the modeled first packet as its admitted input"
                .into(),
        );
    }
    super::sleep_in::on_normal(ctx)?;
    let state = ctx.actor.character.lacrimosa_mut()?;
    state.normal_stage = crate::characters::normal::after_gap(
        state.normal_stage,
        state.normal_started_us,
        ctx.time_us,
    );
    let stage = match state.skill_followup_until_world_us {
        Some(until) if ctx.world_time_us >= until - SKILL_FOLLOWUP_DURATION_US => {
            state.skill_followup_until_world_us = None;
            if ctx.world_time_us < until {
                4
            } else {
                state.normal_stage
            }
        }
        _ => state.normal_stage,
    };
    state.normal_stage = (stage + 1) % 5;
    state.normal_started_us = Some(ctx.time_us);
    if ctx.request.uses_source_timing() && stage < 4 {
        let offsets = if state.melee {
            [712_938, 366_429, 580_860, 549_141]
        } else {
            [266_225, 282_232, 635_313, 1_084_468]
        };
        let deadline = ctx
            .time_us
            .checked_add(offsets[stage])
            .ok_or("Lacrimosa Normal continuation overflow")?;
        state.next_normal = Some((deadline, CHAIN_HYPOTHESIS_ID));
    }
    if state.melee {
        ctx.record_hypothesis(FORM_HYPOTHESIS_ID)?;
        let packets: &[&str] = match stage {
            0 => &[
                "GE_Player_Lacrimosa_B_Melee1_Damage",
                "GE_Player_Lacrimosa_B_Melee2_Damage",
            ],
            1 => &[
                "GE_Player_Lacrimosa_B_Melee3_Damage",
                "GE_Player_Lacrimosa_B_Melee3_Damage",
            ],
            2 => &[
                "GE_Player_Lacrimosa_B_Melee4_Damage",
                "GE_Player_Lacrimosa_B_Melee3_1_Damage",
                "GE_Player_Lacrimosa_B_Melee3_1_Damage",
                "GE_Player_Lacrimosa_B_Melee3_1_Damage",
                "GE_Player_Lacrimosa_B_Melee3_Explode_Damage",
            ],
            3 => &[
                "GE_Player_Lacrimosa_B_Melee5_Damage",
                "GE_Player_Lacrimosa_B_Melee6_Damage",
            ],
            _ => &[
                "GE_Player_Lacrimosa_B_Melee7_Damage",
                "GE_Player_Lacrimosa_B_Melee7_Damage",
                "GE_Player_Lacrimosa_B_Melee7_Damage",
                "GE_Player_Lacrimosa_B_Melee8_Damage",
            ],
        };
        ctx.replace_native_primary_packet(packets[0])?;
        for packet in &packets[1..] {
            ctx.schedule_native_child_packet(packet, ctx.target_index, ctx.hit_time_us)?;
        }
        return Ok(());
    }
    ctx.record_hypothesis(CHAIN_HYPOTHESIS_ID)?;
    let packet = [
        "GE_Player_Lacrimosa_Melee1_Damage",
        "GE_Player_Lacrimosa_Melee2_Damage",
        "GE_Player_Lacrimosa_Melee3_Damage",
        "GE_Player_Lacrimosa_Melee4_Damage",
        "GE_Player_Lacrimosa_Melee5_Damage",
    ][stage];
    if stage != 0 {
        ctx.replace_native_primary_packet(packet)?;
    }
    for _ in 1..[1, 3, 1, 3, 1][stage] {
        ctx.schedule_native_child_packet(packet, ctx.target_index, ctx.hit_time_us)?;
    }
    if stage == 3 {
        ctx.schedule_native_child_packet(
            "GE_Player_Lacrimosa_Melee6_Damage",
            ctx.target_index,
            ctx.hit_time_us,
        )?;
    }
    Ok(())
}

pub(crate) fn on_cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
    let actor_config = ctx.config;
    let ability_id = ctx.ability_id;

    if actor_config.character_id != "character:1004" {
        return Ok(());
    }

    let state = ctx.actor.character.lacrimosa_mut()?;
    state.next_normal = None;
    state.bat_evade_until_us = 0;
    if ability_id != "GA_Lacrimosa_QTE" {
        ctx.actor.switch_action_locked_until_us = 0;
    }
    if ctx.request.uses_source_timing() && ability_id == "GA_Lacrimosa_UltraSkill" {
        // BP_CantChangePlayerNS ends later than the cinematic in melee form.
        let switch_lock_us = if state.melee { 4_678_198 } else { 3_957_158 };
        ctx.actor.switch_action_locked_until_us = ctx
            .time_us
            .checked_add(switch_lock_us)
            .ok_or("Lacrimosa Burst switch gate overflow")?;
    }

    let packet = ctx
        .packet_metadata
        .map(|packet| packet.damage_effect_id.as_str());
    if super::gift::on_cast(ctx)? {
        return Ok(());
    }
    if handle_form_switch(ctx, packet)? {
        return Ok(());
    }
    if matches!(ability_id, "GA_Lacrimosa_Skill" | "GA_Lacrimosa_UltraSkill") {
        super::dot::on_skill_or_burst(ctx)?;
    }
    if ability_id == "GA_Lacrimosa_Skill" {
        super::sleep_in::on_skill(ctx)?;
        super::support::arm(ctx)?;
        if super::dot::uses_contact_application(ctx.request) {
            let until = ctx
                .world_time_us
                .checked_add(SKILL_FOLLOWUP_NOTIFY_US + SKILL_FOLLOWUP_DURATION_US)
                .ok_or("Lacrimosa Morning Tomato follow-up deadline overflow")?;
            let state = ctx.actor.character.lacrimosa_mut()?;
            state.skill_followup_until_world_us = Some(until);
            if ctx.request.uses_source_timing() {
                let deadline = ctx
                    .time_us
                    .checked_add(SKILL_NORMAL_CANCEL_US)
                    .ok_or("Lacrimosa Morning Tomato input gate overflow")?;
                state.next_normal = Some((deadline, PACKETS_HYPOTHESIS_ID));
            }
            ctx.record_hypothesis(PACKETS_HYPOTHESIS_ID)?;
        }
    }
    if matches!(
        ability_id,
        "GA_Lacrimosa_ExtremEvadeAtk" | "GA_Lacrimosa_AirAttack"
    ) {
        ctx.record_hypothesis(HypothesisId::LacrimosaSecondaryTimingV1)?;
    }
    if ability_id == "GA_Lacrimosa_ExtremEvadeAtk" {
        ctx.scope_primary_aoe("GE_Player_Lacrimosa_PerfectEvadeAttack_Damage")?;
        // The second damage actor plays five pulses, starting 0.15s after
        // contact with a 0.08s interval in the native damage-trigger table.
        for pulse in 0..5 {
            let time = ctx
                .hit_time_us
                .checked_add(150_000 + pulse * 80_000)
                .ok_or("Lacrimosa Riposte pulse deadline overflow")?;
            ctx.schedule_native_aoe_packet(
                "GE_Player_Lacrimosa_PerfectEvadeAttack_1_Damage",
                time,
            )?;
        }
    }
    if ability_id == "GA_Lacrimosa_AirAttack" {
        ctx.scope_primary_aoe("GE_Player_Lacrimosa_AirAttack_Damage")?;
    }
    if ability_id == "GA_Lacrimosa_Melee" {
        handle_melee(ctx)?;
    } else {
        let state = ctx.actor.character.lacrimosa_mut()?;
        state.normal_stage = 0;
        state.normal_started_us = None;
    }

    if ability_id == "GA_Lacrimosa_UltraSkill" && ctx.actor.character.lacrimosa_mut()?.melee {
        ctx.record_hypothesis(FORM_HYPOTHESIS_ID)?;
        ctx.replace_native_primary_packet("GE_Player_Lacrimosa_UltraSkillModB_Damage")?;
        for (packet, count) in [
            ("GE_Player_Lacrimosa_UltraSkillModB_Damage", 1),
            ("GE_Player_Lacrimosa_UltraSkillModB2_Damage", 5),
            ("GE_Player_Lacrimosa_UltraSkillModB3_Damage", 3),
        ] {
            for _ in 0..count {
                ctx.schedule_native_child_packet(packet, ctx.target_index, ctx.hit_time_us)?;
            }
        }
        if ctx.request.targets.len() > 1 {
            ctx.record_hypothesis(ALL_IN_RANGE_HYPOTHESIS_ID)?;
            for target_index in 0..ctx.request.targets.len() {
                if target_index == ctx.target_index {
                    continue;
                }
                for (packet, count) in [
                    ("GE_Player_Lacrimosa_UltraSkillModB_Damage", 2),
                    ("GE_Player_Lacrimosa_UltraSkillModB2_Damage", 5),
                    ("GE_Player_Lacrimosa_UltraSkillModB3_Damage", 3),
                ] {
                    for _ in 0..count {
                        ctx.schedule_native_child_packet(packet, target_index, ctx.hit_time_us)?;
                    }
                }
            }
        }
        return Ok(());
    }

    let children: &[&str] = match ctx.ability_id {
        "GA_Lacrimosa_UltraSkill" => &[
            "GE_Player_Lacrimosa_UltraSkill1_Damage",
            "GE_Player_Lacrimosa_UltraSkill1_Damage",
            "GE_Player_Lacrimosa_UltraSkill1_Damage",
            "GE_Player_Lacrimosa_UltraSkill2_Damage",
        ],
        _ => &[],
    };
    if !children.is_empty() {
        if ctx
            .packet_metadata
            .map(|packet| packet.damage_effect_id.as_str())
            != super::primary_packet(ctx.ability_id)
        {
            return Err(
                "Lacrimosa packet train requires the modeled first packet as its admitted primary"
                    .into(),
            );
        }
        ctx.record_hypothesis(PACKETS_HYPOTHESIS_ID)?;
        for child in children {
            ctx.schedule_native_child_packet(child, ctx.target_index, ctx.hit_time_us)?;
        }
    }

    if ctx.request.targets.len() > 1 && ability_id == "GA_Lacrimosa_UltraSkill" {
        ctx.record_hypothesis(ALL_IN_RANGE_HYPOTHESIS_ID)?;
        let extra_packets: &[&str] = &[
            "GE_Player_Lacrimosa_UltraSkill1_Damage",
            "GE_Player_Lacrimosa_UltraSkill1_Damage",
            "GE_Player_Lacrimosa_UltraSkill1_Damage",
            "GE_Player_Lacrimosa_UltraSkill1_Damage",
            "GE_Player_Lacrimosa_UltraSkill2_Damage",
        ];
        for target_index in 0..ctx.request.targets.len() {
            if target_index == ctx.target_index {
                continue;
            }
            for packet in extra_packets {
                ctx.schedule_native_child_packet(packet, target_index, ctx.hit_time_us)?;
            }
        }
    }

    // per 1004AwakenEffect.json / DT_LacrimosaEffectFigure.json Lacrimosa_lv2_Damup = 0.15, Lacrimosa_lv2_DamupDur = 15.0
    if ability_id == "GA_Lacrimosa_QTE" && actor_config.awakening.has_effect(2) {
        ctx.refresh_buff(
            "lacrimosa.a2_damage",
            ntesim_core::buffs::dispatch::BuffRecipient::SelfActor,
            PARAMETERS.a2_duration_us,
            std::collections::BTreeMap::from([("damage_bonus".into(), PARAMETERS.a2_damage_bonus)]),
        )?;
    }

    Ok(())
}

fn schedule_an_hun_zhou_two(
    content_id: &str,
    model_assumptions: &std::collections::BTreeMap<String, String>,
    sequence: &mut u64,
    queue: &mut crate::simulation::timer_queue::EventQueue,
    command_index: usize,
    actor_index: usize,
    target_index: usize,
    time_us: u64,
    parent_hit_index: Option<usize>,
) -> Result<(), String> {
    let (packet, ga_name) = crate::simulation::metadata::cached_packet_by_id(
        content_id,
        ntesim_data::skill_levels::frozen::tables(),
        "GE_Player_Lacrimosa_AnHunZhouTwo_Damage",
        model_assumptions,
    )?;
    let provenance = packet.provenance.clone();
    let action_meta = crate::simulation::metadata::ActionMetadata {
        categories: std::collections::BTreeSet::from([
            crate::simulation::metadata::ActionCategory::Other,
        ]),
        gameplay_tags: Vec::new(),
        ability_id: "GA_lacrimosa_Passive_1".into(),
        native_ability_index: None,
        input_role: None,
        input_role_provenance: None,
        primary_slot: None,
        source_evidence: packet.source_evidence.clone(),
        identity_evidence: None,
        provenance,
    };
    let metadata = std::sync::Arc::new(crate::simulation::metadata::ActionPacketMetadata {
        action: action_meta.into(),
        packet: packet.into(),
        binding: crate::simulation::metadata::ActionPacketBinding {
            energy_group_id: None,
            kind: crate::simulation::metadata::ActionPacketBindingKind::NativeDirect,
            initiating_ability_id: "GA_lacrimosa_Passive_1".into(),
            packet_ga_name: ga_name,
            provenance: None,
        },
    });
    let packet = crate::simulation::events::HitPacket {
        command_index,
        actor_index,
        target_index,
        ability_id: "GA_lacrimosa_Passive_1".into(),
        damage_effect_id: "GE_Player_Lacrimosa_AnHunZhouTwo_Damage".into(),
        atk_rate: ntesim_core::formula::Ratio {
            numerator: 4,
            denominator: 1,
        },
        scaling_stat: crate::simulation::NativeScalingStat::Atk,
        resource_multiplier: 1,
        metadata,
    };
    let data = match parent_hit_index {
        Some(parent_hit_index) => crate::simulation::events::GameEventData::FollowupHit {
            parent_hit_index,
            packet: Box::new(packet),
        },
        None => crate::simulation::events::GameEventData::HitDelivery {
            command_index: packet.command_index,
            actor_index: packet.actor_index,
            target_index: packet.target_index,
            ability_id: packet.ability_id,
            damage_effect_id: packet.damage_effect_id,
            atk_rate: packet.atk_rate,
            scaling_stat: packet.scaling_stat,
            metadata: packet.metadata,
        },
    };
    crate::runtime_api::increment_sequence(sequence)?;
    queue.push(crate::simulation::events::ScheduledGameEvent {
        time_us,
        priority: ntesim_core::execution::CausalPriority::HitDelivery,
        seq: *sequence,
        data,
    });
    Ok(())
}

pub(crate) fn on_discord(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    target_index: usize,
    source_command_key: usize,
) -> Result<(), String> {
    // Sample Broken before Discord can enter it through gauge loss or cap reduction.
    if ctx.state.targets[target_index]
        .break_state
        .as_ref()
        .and_then(|state| state.broken_until_us)
        .is_none_or(|until| until <= ctx.state.current_time_us)
    {
        return Ok(());
    }
    let lacrimosa_actor = ctx.request.actors.iter().enumerate().find(|(idx, actor)| {
        actor.character_id == "character:1004" && ctx.state.actors[*idx].hp > 0
    });
    let Some((actor_index, config)) = lacrimosa_actor else {
        return Ok(());
    };
    if !super::parameters::passive_unlocked(config, super::parameters::TOMATO_BANQUET_BREAKTHROUGH)?
    {
        return Ok(());
    }

    let (command_index, autonomous_event_index) = ctx
        .state
        .origins
        .identify(ctx.request, source_command_key)?;
    let trigger = match (command_index, autonomous_event_index) {
        (Some(command_index), None) => {
            crate::simulation::GameCausalTrigger::Action { command_index }
        }
        (None, Some(autonomous_event_index)) => {
            crate::simulation::GameCausalTrigger::OwnerDeadline {
                autonomous_event_index,
            }
        }
        _ => return Err("Discord has no unique causal source".into()),
    };
    let command_key = ctx.state.origins.register(
        ctx.request,
        crate::simulation::GameAutonomousEventReceipt {
            actor_index,
            active_actor_index: ctx.state.active_actor_index,
            ability_id: "GA_lacrimosa_Passive_1".into(),
            time_us: ctx.state.current_time_us,
            trigger,
            recipient_healing: None,
        },
    )?;
    schedule_an_hun_zhou_two(
        &ctx.request.content_id,
        &ctx.request.model_assumptions,
        ctx.sequence,
        ctx.queue,
        command_key,
        actor_index,
        target_index,
        ctx.state.current_time_us,
        None,
    )
}

impl State {
    pub(crate) fn pause_owner_timers(
        &mut self,
        from: u64,
        delta: u64,
        world: bool,
        _object: bool,
    ) -> Result<(), String> {
        use crate::simulation::timer_state::{anchor, future};

        if world {
            self.sleep_in.pause_world(from, delta)?;
        }
        if world {
            future(&mut self.bat_evade_until_us, from, delta)?;
        }
        if world {
            future(&mut self.baicang_tag_until_us, from, delta)?;
        }
        if world {
            for carrier in self.nightmare.values_mut() {
                anchor(&mut carrier.deadline_us, delta)?;
                anchor(&mut carrier.grid_origin_us, delta)?;
            }
        }
        Ok(())
    }

    pub(crate) fn pause_owner_action(
        &mut self,
        _owner: usize,
        start: u64,
        duration: u64,
    ) -> Result<(), String> {
        use crate::simulation::timer_state::future;

        self.gift.pause_action(start, duration)?;
        if let Some((deadline, _)) = &mut self.next_normal {
            future(deadline, start, duration)?;
        }
        Ok(())
    }
}
