use super::{cadenza, timing};
use crate::HypothesisId;
use crate::callbacks::ContentEvent;
use crate::runtime_api::CastContext;
use crate::simulation::events::{GameEventData, ScheduledGameEvent};
use ntesim_core::execution::CausalPriority;

pub(crate) const CHAIN_HYPOTHESIS_ID: HypothesisId = HypothesisId::AureliaNormalChainV1;
pub(crate) const PACKETS_HYPOTHESIS_ID: HypothesisId = HypothesisId::AureliaSkillBurstPacketsV1;
pub(crate) const DIRECT_PACKET_INPUTS_HYPOTHESIS_ID: HypothesisId =
    HypothesisId::AureliaDirectPacketInputsV1;
pub(crate) const ALL_IN_RANGE_HYPOTHESIS_ID: HypothesisId =
    HypothesisId::AureliaAoeAllInRangeDummyV1;

const NORMAL_PACKETS: [&str; 4] = [
    "GE_Player_Mitsuki_Melee1_Damage",
    "GE_Player_Mitsuki_Melee2_Damage",
    "GE_Player_Mitsuki_Melee3_Damage",
    "GE_Player_Mitsuki_Melee4_Damage",
];
const POWERED_NORMAL: &str = "GE_Player_Mitsuki_Melee3_Power_Damage";
const SKILL_PACKET: &str = "GE_Player_Mitsuki_Skill_Damage";
const BURST_PACKET: &str = "GE_Player_Mitsuki_UltraSkill_Damage";
const BURST_FINAL: &str = "GE_Player_Mitsuki_UltraSkill_Damage2";

pub(crate) fn on_cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
    if ctx.ability_id == "GA_Mitsuki_Melee" {
        return handle_melee_chain(ctx);
    }
    let state = ctx.actor.character.aurelia_mut()?;
    state.normal_stage = 0;
    state.normal_started_us = None;
    state.riposte_ready = false;
    match ctx.ability_id {
        "GA_Mitsuki_Skill" => handle_skill(ctx),
        "GA_Mitsuki_UltraSkill" => handle_burst(ctx),
        "GA_Mitsuki_QTE" => cadenza::handle_a2_trigger(ctx),
        _ => Ok(()),
    }
}

fn handle_melee_chain(ctx: &mut CastContext<'_>) -> Result<(), String> {
    let packet_id = ctx
        .packet_metadata
        .map(|packet| packet.damage_effect_id.as_str());
    if matches!(
        packet_id,
        Some("GE_Player_Mitsuki_AirAttack_Damage" | "GE_Player_Mitsuki_EvadeBranch_Damage")
    ) {
        return ctx.record_hypothesis(DIRECT_PACKET_INPUTS_HYPOTHESIS_ID);
    }
    if packet_id != Some(NORMAL_PACKETS[0]) {
        return Err("Aurelia normal chain requires its first packet as the admitted input".into());
    }
    ctx.record_hypothesis(CHAIN_HYPOTHESIS_ID)?;
    let timed = timing::selected(ctx);
    let time_us = ctx.time_us;
    let (stage, cadenza_until) = {
        let state = ctx.actor.character.aurelia_mut()?;
        let stage = crate::characters::normal::after_gap(
            state.normal_stage,
            state.normal_started_us,
            time_us,
        );
        state.normal_stage = (stage + 1) % NORMAL_PACKETS.len();
        state.normal_started_us = Some(if timed {
            time_us
                .checked_add(timing::NORMAL_RECOVERY[stage])
                .ok_or("Aurelia Normal recovery overflow")?
        } else {
            time_us
        });
        (stage, state.cadenza_until_us)
    };
    let contacts = if !timed && stage == 2 {
        // Explicit research inputs retain their authored delivery time.
        &[151_628, 270_998, 421_645][..]
    } else {
        timing::NORMAL_CONTACTS[stage]
    };
    if timed {
        ctx.record_hypothesis(timing::MODEL)?;
        ctx.set_primary_timing(contacts[0], timing::NORMAL_RECOVERY[stage])?;
    }
    let can_power = stage == 2
        && ctx
            .request
            .model_assumptions
            .contains_key(HypothesisId::AureliaCadenzaPowerSelectV1.as_str());
    if can_power {
        ctx.record_hypothesis(HypothesisId::AureliaCadenzaPowerSelectV1)?;
    }
    for (index, &offset) in contacts.iter().enumerate() {
        let slot_us = timing::at(ctx, offset)?;
        let packet = if can_power && cadenza_until > slot_us {
            POWERED_NORMAL
        } else {
            NORMAL_PACKETS[stage]
        };
        let aoe = packet == POWERED_NORMAL || (timed && stage != 2);
        if index == 0 {
            if packet != NORMAL_PACKETS[0] {
                ctx.replace_native_primary_packet(packet)?;
            }
            if aoe {
                ctx.scope_primary_aoe(packet)?;
            }
        } else {
            let time = if timed { slot_us } else { ctx.hit_time_us };
            if aoe {
                ctx.schedule_native_aoe_packet(packet, time)?;
            } else {
                ctx.schedule_native_child_packet(packet, ctx.target_index, time)?;
            }
        }
    }
    Ok(())
}

fn handle_skill(ctx: &mut CastContext<'_>) -> Result<(), String> {
    if timing::selected(ctx) {
        ctx.record_hypothesis(timing::MODEL)?;
        ctx.set_primary_timing(timing::SKILL_CONTACT, timing::SKILL_RECOVERY)?;
        ctx.actor.switch_action_locked_until_us = timing::at(ctx, timing::SKILL_RECOVERY)?;
        schedule_skill_callback(
            ctx,
            timing::SKILL_CADENZA,
            ContentEvent::AureliaSkillCadenza {
                actor_index: ctx.actor_index,
                command_index: ctx.command_index,
            },
        )?;
    } else {
        ctx.actor.character.aurelia_mut()?.cadenza_until_us = cadenza::skill_deadline(ctx.time_us)?;
        cadenza::trigger_r6_if_eligible(ctx)?;
    }
    scope_aoe(ctx, SKILL_PACKET)?;
    schedule_skill_callback(
        ctx,
        timing::SKILL_RECOVERY,
        ContentEvent::AureliaSkillFinish {
            actor_index: ctx.actor_index,
            command_index: ctx.command_index,
        },
    )
}

fn schedule_skill_callback(
    ctx: &mut CastContext<'_>,
    offset: u64,
    event: ContentEvent,
) -> Result<(), String> {
    let time_us = timing::at(ctx, offset)?;
    crate::runtime_api::increment_sequence(ctx.sequence)?;
    ctx.queue.push(ScheduledGameEvent {
        time_us,
        priority: CausalPriority::ProcCallback,
        seq: *ctx.sequence,
        data: GameEventData::Content(event),
    });
    Ok(())
}

fn handle_burst(ctx: &mut CastContext<'_>) -> Result<(), String> {
    if ctx
        .packet_metadata
        .map(|packet| packet.damage_effect_id.as_str())
        != Some(BURST_PACKET)
    {
        return Err("Aurelia Burst requires its first packet as the admitted input".into());
    }
    ctx.record_hypothesis(PACKETS_HYPOTHESIS_ID)?;
    let timed = timing::selected(ctx);
    if timed {
        ctx.record_hypothesis(timing::MODEL)?;
        ctx.set_primary_timing(timing::BURST_CONTACTS[0], timing::BURST_RECOVERY)?;
        ctx.actor.switch_action_locked_until_us = timing::at(ctx, timing::BURST_SWAP)?;
    }
    scope_aoe(ctx, BURST_PACKET)?;
    for (index, &offset) in timing::BURST_CONTACTS.iter().enumerate().skip(1) {
        let packet = if index == timing::BURST_CONTACTS.len() - 1 {
            BURST_FINAL
        } else {
            BURST_PACKET
        };
        let time = if timed {
            timing::at(ctx, offset)?
        } else {
            ctx.hit_time_us
        };
        if ctx.targets.len() > 1 {
            ctx.schedule_native_aoe_packet(packet, time)?;
        } else {
            ctx.schedule_native_child_packet(packet, ctx.target_index, time)?;
        }
    }
    Ok(())
}

fn scope_aoe(ctx: &mut CastContext<'_>, packet: &str) -> Result<(), String> {
    if ctx.targets.len() > 1 {
        ctx.record_hypothesis(ALL_IN_RANGE_HYPOTHESIS_ID)?;
        ctx.scope_primary_aoe(packet)?;
    }
    Ok(())
}

pub(crate) fn handle_skill_finish(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    actor_index: usize,
) -> Result<(), String> {
    if ctx.state.actors[actor_index].hp == 0 {
        return Ok(());
    }
    let config = &ctx.request.actors[actor_index];
    let now_us = ctx.state.current_time_us;

    // A6: Crescendo cap 20 and +10 stacks at Skill REALFINISH
    if config.awakening.has_effect(6) {
        let character_id = config.character_id.clone();
        let state = ctx.state.actors[actor_index].character.aurelia_mut()?;
        super::crescendo::apply_a6_skill_finish(
            state,
            &mut ctx.state.buffs,
            actor_index,
            &character_id,
            now_us,
            ctx.state.mode_clock.relative_us(),
        )?;
    }

    crate::sets::shadow_creed::on_skill_finish(ctx, actor_index)
}
