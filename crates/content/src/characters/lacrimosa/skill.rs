use super::TARGET_CAP;
use super::parameters::PARAMETERS;
use crate::runtime_api::CastContext;

#[derive(Clone, Debug, Default)]
pub(crate) struct State {
    pub(crate) bat_evade_until_us: u64,
    pub(crate) baicang_tag_until_us: u64,
    pub(crate) melee: bool,
    pub(crate) normal_stage: usize,
    pub(crate) normal_started_us: Option<u64>,
    pub(crate) next_normal: Option<u64>,
    pub(super) producer_release: Option<u64>,
    pub(super) skill_followup_until_world_us: Option<u64>,
    pub(crate) gift: super::gift::State,
    pub(crate) nightmare: std::collections::BTreeMap<usize, super::dot::NightmareTargetState>,
    pub(super) a5: super::a5::Recovery,
    pub(crate) sleep_in: super::sleep_in::State,
    pub(crate) free_support_until_us: u64,
    pub(crate) free_support_cd_until_us: u64,
}

// Lacrimosa_Skill_001's Skill.2 notify installs the Melee5 carrier for 1s.
const SKILL_FOLLOWUP_NOTIFY_US: u64 = 471_370;
const SKILL_FOLLOWUP_DURATION_US: u64 = 1_000_000;
// The Melee5 carrier is already active when Skill1 opens AnySkill.
const SKILL_NORMAL_CANCEL_US: u64 = 586_500;

const RANGED_BURST_SPAWN: u64 = 2_283_333;

pub(crate) fn interrupt(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    owner: usize,
    event_index: usize,
) -> Result<crate::simulation::GameActorInterruptReceipt, String> {
    let actor = &ctx.state.actors[owner];
    let now = ctx.state.current_time_us;
    let issued = actor
        .character
        .lacrimosa()?
        .producer_release
        .is_some_and(|release| release <= now);
    let progress = now.saturating_sub(actor.last_action_start_us);
    let receipt =
        ctx.interrupt_source_cast(owner, event_index, "GA_Lacrimosa_Skill", |effect, _| {
            issued
                || (progress >= RANGED_BURST_SPAWN
                    && matches!(
                        effect,
                        "GE_Player_Lacrimosa_UltraSkill1_Damage"
                            | "GE_Player_Lacrimosa_UltraSkill2_Damage"
                    ))
        });
    if receipt.interrupted_command_index.is_some() {
        let state = ctx.state.actors[owner].character.lacrimosa_mut()?;
        state.normal_started_us = None;
        state.normal_stage = 0;
        state.next_normal = None;
        state.producer_release = None;
        state.gift = Default::default();
    }
    Ok(receipt)
}

// Skill.2 runs on the original or recorded cast. Only the resulting carrier
// uses World time, including when the marker fires during Time Stop.
pub(crate) fn arm_followup(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    owner: usize,
) -> Result<(), String> {
    let until = ctx
        .state
        .mode_clock
        .relative_us()
        .checked_add(SKILL_FOLLOWUP_DURATION_US)
        .ok_or("Lacrimosa Morning Tomato follow-up deadline overflow")?;
    ctx.state.actors[owner]
        .character
        .lacrimosa_mut()?
        .skill_followup_until_world_us = Some(until);
    Ok(())
}

impl State {
    pub(in crate::characters) fn next_normal_stage(&self, now: u64, world_us: u64) -> usize {
        if self
            .skill_followup_until_world_us
            .is_some_and(|until| world_us < until)
        {
            4
        } else {
            crate::characters::normal::after_gap(self.normal_stage, self.normal_started_us, now)
        }
    }
}

pub(crate) fn recovery_override(
    actor: &crate::simulation::state::ActorRuntime,
    ability: &str,
    now: u64,
) -> Option<u64> {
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
        "GA_Lacrimosa_Skill" if state.bat_evade_until_us > now => Some(actor.last_action_start_us),
        _ => state.next_normal.map(|_| actor.locked_until_us),
    }
}

fn handle_form_switch(ctx: &mut CastContext<'_>, packet: Option<&str>) -> Result<bool, String> {
    if ctx.ability_id == "GA_Lacrimosa_Melee"
        && matches!(
            packet,
            Some("GE_Player_Lacrimosa_Pan_Damage" | "GE_Player_Lacrimosa_SwitchModB_Damage")
        )
    {
        let melee = ctx.actor.character.lacrimosa_mut()?.melee;
        let expected = if melee {
            "GE_Player_Lacrimosa_Pan_Damage"
        } else {
            "GE_Player_Lacrimosa_SwitchModB_Damage"
        };
        if packet != Some(expected) {
            return Err("Lacrimosa special packet disagrees with current form".into());
        }
        ctx.set_source_contact(if melee { 347_137 } else { 589_911 })?;
        ctx.scope_primary_capped_aoe_group(expected, TARGET_CAP)?;
        if melee {
            ctx.schedule_native_capped_aoe_packet(
                expected,
                ctx.contact_time(704_425)?,
                TARGET_CAP,
            )?;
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
    let stage = state.next_normal_stage(ctx.time_us, ctx.world_time_us);
    state.skill_followup_until_world_us = None;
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
        state.next_normal = Some(deadline);
    }
    let melee = state.melee;
    let source = ctx.request.uses_source_timing();
    if source && !melee && matches!(stage, 2 | 3) {
        // A single montage event issues all actors, including delayed triggers.
        state.producer_release = Some(
            ctx.time_us
                .checked_add(if stage == 2 { 262_516 } else { 400_000 })
                .ok_or("Lacrimosa spawn deadline overflow")?,
        );
    }
    if source && stage == 4 {
        // Both fifth sections land after the shared 800 ms fallback.
        ctx.actor.locked_until_us = ctx
            .time_us
            .checked_add(if melee { 1_431_923 } else { 1_482_908 })
            .ok_or("Lacrimosa Normal recovery overflow")?;
    }
    let contacts: &[(&str, u64)] = match (melee, stage) {
        (false, 0) => &[("GE_Player_Lacrimosa_Melee1_Damage", 143_153)],
        // Three projectiles share one launch.
        (false, 1) => &[("GE_Player_Lacrimosa_Melee2_Damage", 141_302); 3],
        (false, 2) => &[("GE_Player_Lacrimosa_Melee3_Damage", 262_516 + 50_000)],
        (false, 3) => &[
            ("GE_Player_Lacrimosa_Melee4_Damage", 400_000),
            ("GE_Player_Lacrimosa_Melee4_Damage", 450_000),
            ("GE_Player_Lacrimosa_Melee4_Damage", 500_000),
            (
                "GE_Player_Lacrimosa_Melee6_Damage",
                400_000 + 500_000 + 50_000,
            ),
        ],
        (false, 4) => &[("GE_Player_Lacrimosa_Melee5_Damage", 1_141_319)],
        (true, 0) => &[
            ("GE_Player_Lacrimosa_B_Melee1_Damage", 239_416),
            ("GE_Player_Lacrimosa_B_Melee2_Damage", 434_499),
        ],
        (true, 1) if source => &[
            ("GE_Player_Lacrimosa_B_Melee3_Damage", 65_102),
            ("GE_Player_Lacrimosa_B_Melee3_Damage", 65_102),
            ("GE_Player_Lacrimosa_B_Melee3_1_Damage", 141_088),
            ("GE_Player_Lacrimosa_B_Melee3_1_Damage", 227_215),
            ("GE_Player_Lacrimosa_B_Melee3_1_Damage", 299_307),
        ],
        (true, 2) if source => &[
            ("GE_Player_Lacrimosa_B_Melee3_Explode_Damage", 246_911),
            ("GE_Player_Lacrimosa_B_Melee4_Damage", 247_539),
        ],
        // Caller-timed packets retain the talent display grouping.
        (true, 1) => &[("GE_Player_Lacrimosa_B_Melee3_Damage", 0); 2],
        (true, 2) => &[
            ("GE_Player_Lacrimosa_B_Melee4_Damage", 0),
            ("GE_Player_Lacrimosa_B_Melee3_1_Damage", 0),
            ("GE_Player_Lacrimosa_B_Melee3_1_Damage", 0),
            ("GE_Player_Lacrimosa_B_Melee3_1_Damage", 0),
            ("GE_Player_Lacrimosa_B_Melee3_Explode_Damage", 0),
        ],
        (true, 3) => &[
            ("GE_Player_Lacrimosa_B_Melee5_Damage", 208_216),
            ("GE_Player_Lacrimosa_B_Melee6_Damage", 400_813),
        ],
        (true, 4) => &[
            ("GE_Player_Lacrimosa_B_Melee7_Damage", 113_252),
            ("GE_Player_Lacrimosa_B_Melee7_Damage", 240_302),
            ("GE_Player_Lacrimosa_B_Melee7_Damage", 359_892),
            ("GE_Player_Lacrimosa_B_Melee8_Damage", 982_430),
        ],
        _ => unreachable!(),
    };
    if melee || stage != 0 {
        ctx.replace_native_primary_packet(contacts[0].0)?;
    }
    ctx.set_source_contact(contacts[0].1)?;
    ctx.scope_primary_capped_aoe_group(contacts[0].0, TARGET_CAP)?;
    for &(packet, offset) in &contacts[1..] {
        let time = ctx.contact_time(offset)?;
        if packet == "GE_Player_Lacrimosa_B_Melee3_Damage" {
            // The projectile overlap is aimed separately from Melee.3's box.
            ctx.schedule_native_child_packet(packet, ctx.target_index, time)?;
        } else {
            ctx.schedule_native_capped_aoe_packet(packet, time, TARGET_CAP)?;
        }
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
    state.producer_release = None;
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
    if ability_id == "GA_Lacrimosa_Skill" {
        ctx.scope_primary_capped_aoe_group("GE_Player_Lacrimosa_Skill1_Damage", TARGET_CAP)?;
        super::sleep_in::on_skill(ctx)?;
        let notify = ctx
            .time_us
            .checked_add(SKILL_FOLLOWUP_NOTIFY_US)
            .ok_or("Lacrimosa Morning Tomato notify overflow")?;
        ctx.enqueue_content(
            notify,
            crate::execution::CausalPriority::ProcCallback,
            crate::callbacks::ContentEvent::LacrimosaSkillFollowup {
                actor_index: ctx.actor_index,
                command_index: ctx.command_index,
            },
        )?;
        if ctx.request.uses_source_timing() && !ctx.is_playback() {
            let deadline = ctx
                .time_us
                .checked_add(SKILL_NORMAL_CANCEL_US)
                .ok_or("Lacrimosa Morning Tomato input gate overflow")?;
            ctx.actor.character.lacrimosa_mut()?.next_normal = Some(deadline);
        }
    }
    if ability_id == "GA_Lacrimosa_ExtremEvadeAtk" {
        ctx.scope_primary_capped_aoe_group(
            "GE_Player_Lacrimosa_PerfectEvadeAttack_Damage",
            TARGET_CAP,
        )?;
        // The second damage actor plays five pulses, starting 0.15s after
        // contact with a 0.08s interval in the native damage-trigger table.
        for pulse in 0..5 {
            let time = ctx
                .hit_time_us
                .checked_add(150_000 + pulse * 80_000)
                .ok_or("Lacrimosa Riposte pulse deadline overflow")?;
            ctx.schedule_native_capped_aoe_packet(
                "GE_Player_Lacrimosa_PerfectEvadeAttack_1_Damage",
                time,
                TARGET_CAP,
            )?;
        }
    }
    if ability_id == "GA_Lacrimosa_AirAttack" {
        ctx.scope_primary_capped_aoe_group("GE_Player_Lacrimosa_AirAttack_Damage", TARGET_CAP)?;
    }
    // The shared Support dispatcher already expands automatic switch entries.
    if ability_id == super::SUPPORT.entry.ability_id
        && matches!(
            ctx.request.actions.get(ctx.command_index),
            Some(crate::simulation::GameActionCommand::InvokeAbility { .. })
        )
    {
        ctx.scope_primary_capped_aoe_group(super::SUPPORT.entry.damage_effect_id, TARGET_CAP)?;
    }
    if ability_id == "GA_Lacrimosa_Melee" {
        handle_melee(ctx)?;
    } else {
        let state = ctx.actor.character.lacrimosa_mut()?;
        state.normal_stage = 0;
        state.normal_started_us = None;
    }

    if ability_id == "GA_Lacrimosa_UltraSkill" {
        let melee = ctx.actor.character.lacrimosa()?.melee;
        let contacts: &[(&str, u64)] = if melee {
            &[
                ("GE_Player_Lacrimosa_UltraSkillModB_Damage", 2_533_778),
                ("GE_Player_Lacrimosa_UltraSkillModB_Damage", 2_583_201),
                ("GE_Player_Lacrimosa_UltraSkillModB2_Damage", 2_748_324),
                ("GE_Player_Lacrimosa_UltraSkillModB2_Damage", 2_898_646),
                ("GE_Player_Lacrimosa_UltraSkillModB2_Damage", 3_035_079),
                ("GE_Player_Lacrimosa_UltraSkillModB2_Damage", 3_171_744),
                ("GE_Player_Lacrimosa_UltraSkillModB2_Damage", 3_301_403),
                ("GE_Player_Lacrimosa_UltraSkillModB3_Damage", 3_766_172),
                ("GE_Player_Lacrimosa_UltraSkillModB3_Damage", 3_768_075),
                ("GE_Player_Lacrimosa_UltraSkillModB3_Damage", 3_770_526),
            ]
        } else {
            if packet != super::primary_packet(ability_id) {
                return Err(
                    "Lacrimosa ranged Burst requires the modeled first packet as its admitted primary".into(),
                );
            }
            &[
                (
                    "GE_Player_Lacrimosa_UltraSkill1_Damage",
                    RANGED_BURST_SPAWN + 125_000,
                ),
                (
                    "GE_Player_Lacrimosa_UltraSkill1_Damage",
                    RANGED_BURST_SPAWN + 225_000,
                ),
                (
                    "GE_Player_Lacrimosa_UltraSkill1_Damage",
                    RANGED_BURST_SPAWN + 325_000,
                ),
                (
                    "GE_Player_Lacrimosa_UltraSkill1_Damage",
                    RANGED_BURST_SPAWN + 425_000,
                ),
                (
                    "GE_Player_Lacrimosa_UltraSkill2_Damage",
                    RANGED_BURST_SPAWN + 930_000,
                ),
            ]
        };
        if melee {
            ctx.replace_native_primary_packet(contacts[0].0)?;
        }
        ctx.schedule_aimed_train(contacts, TARGET_CAP)?;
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
            retained_playback: false,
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
        ctx.sequence,
        ctx.queue,
        command_key,
        actor_index,
        target_index,
        ctx.state.current_time_us,
        None,
    )
}

impl crate::characters::OwnerState for State {
    fn normal_recheck(&self, now: u64, advancing_world_us: Option<u64>) -> Option<u64> {
        let remaining = self
            .skill_followup_until_world_us?
            .checked_sub(advancing_world_us?)?;
        now.checked_add(remaining)
    }

    fn advance_skill_marker(
        &mut self,
        skill: crate::characters::redirect_swap::ContinuingSkill<'_>,
    ) {
        self.sleep_in.advance_skill_marker(skill);
    }

    fn pause_owner_timers(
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

    fn pause_owner_action(
        &mut self,
        _owner: usize,
        start: u64,
        duration: u64,
    ) -> Result<(), String> {
        use crate::simulation::timer_state::future;

        self.gift.pause_action(start, duration)?;
        if let Some(deadline) = &mut self.producer_release {
            future(deadline, start, duration)?;
        }
        if let Some(deadline) = &mut self.next_normal {
            future(deadline, start, duration)?;
        }
        Ok(())
    }
}
