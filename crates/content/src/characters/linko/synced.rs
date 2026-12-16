use super::skill::{BURST, FIELD_PULSE, FIELD_PULSE_A4, SYNC_TAG};
use crate::characters::packet_semantics::FOLLOW_UP_DAMAGE_TAG;
use crate::runtime_api::CallbackContext;
use crate::simulation::events::{GameEventData, ScheduledGameEvent};
use crate::simulation::hit_history::SettledHit;
use crate::simulation::metadata::{
    ActionCategory, ActionMetadata, ActionPacketBinding, ActionPacketBindingKind,
    ActionPacketMetadata, DamageElement, InputActionRole, PacketMetadata,
};
use crate::simulation::state::ActorRuntime;
use crate::simulation::{
    ExactFraction, GameActorConfig, GameAutonomousEventReceipt, GameCausalTrigger,
    GameScenarioRequest,
};
use ntesim_core::execution::CausalPriority;
use ntesim_core::formula::Ratio;
use std::collections::BTreeSet;
use std::sync::Arc;

pub(super) const STRIKE: &str = "GE_Player_Radio072_LTE_Damage";
pub(super) const XIAOZHEN_STRIKE: &str = "GE_Player_Radio072_LTE_Xiaozhen_Damage";
pub(super) const XIAOZHEN_HIT: &str = "GE_Player_Radio072_Skill1_ThrowXiaozhen_Damage";
pub(super) const XIAOZHEN_FINISH: &str = "GE_Player_Radio072_Skill1_ThrowXiaozhen_Damage2";
pub(super) const AMBUSH: &str = "GE_Xiaozhen_Skill1_Damage";

pub(crate) fn is_strike(effect: &str) -> bool {
    matches!(
        effect,
        STRIKE | XIAOZHEN_STRIKE | XIAOZHEN_HIT | XIAOZHEN_FINISH
    )
}

pub(crate) fn grants_cycle(effect: &str, group: Option<&str>) -> bool {
    // Only the Strike that detonates an Ambush mark receives a packet group.
    !is_strike(effect) || group.is_some()
}

fn box_targets(ctx: &CallbackContext<'_>, aim: usize) -> Vec<usize> {
    std::iter::once(aim)
        .chain((0..ctx.state.targets.len()).filter(|&i| i != aim))
        .filter(|&i| ctx.state.targets[i].hp_current > 0)
        .take(super::BOX_CAP)
        .collect()
}

pub(crate) fn ally_element(
    request: &GameScenarioRequest,
    ally: usize,
) -> Result<DamageElement, String> {
    use ntesim_data::character::Element;
    Ok(
        match ntesim_data::character::definition(&request.actors[ally].character_id)?.element {
            Element::Cosmos => DamageElement::Cosmos,
            Element::Nature => DamageElement::Nature,
            Element::Incantation => DamageElement::Incantation,
            Element::Chaos => DamageElement::Chaos,
            Element::Psyche => DamageElement::Psyche,
            Element::Lakshana => DamageElement::Lakshana,
        },
    )
}

pub(crate) fn skill_reaction(
    request: &GameScenarioRequest,
    ally: usize,
) -> Result<Option<ntesim_data::reaction_values::ReactionResult>, String> {
    use ntesim_data::character::Element;
    Ok(ntesim_data::reaction_values::pair_result(
        Element::Nature,
        ntesim_data::character::definition(&request.actors[ally].character_id)?.element,
    ))
}

pub(super) fn strike(
    ctx: &mut CallbackContext<'_>,
    owner: usize,
    command: usize,
    target: usize,
    element: DamageElement,
    xiaozhen: bool,
    delay: u64,
) -> Result<usize, String> {
    let coordinate = crate::simulation::qte_coordinate(&ctx.request.actors[owner])? as usize;
    let now = ctx.state.current_time_us;
    let effect = if xiaozhen { XIAOZHEN_HIT } else { STRIKE };
    let (_, native_ability) = crate::simulation::metadata::cached_packet_by_id(
        &ctx.request.content_id,
        ntesim_data::skill_levels::frozen::tables(),
        effect,
    )?;
    let cause = ctx.state.origins.register(
        ctx.request,
        GameAutonomousEventReceipt {
            actor_index: owner,
            active_actor_index: ctx.state.active_actor_index,
            ability_id: native_ability.ok_or("Linko Strike native ability missing")?,
            time_us: now,
            trigger: GameCausalTrigger::Action {
                command_index: command,
            },
            recipient_healing: None,
        },
    )?;
    if xiaozhen {
        let recipients = box_targets(ctx, target);
        for (effect, offset) in [
            (XIAOZHEN_HIT, 584_621),
            (XIAOZHEN_HIT, 738_523),
            (XIAOZHEN_HIT, 899_993),
            (XIAOZHEN_FINISH, 1_577_070),
        ] {
            for &recipient in &recipients {
                schedule(
                    ctx,
                    owner,
                    cause,
                    recipient,
                    effect,
                    coordinate,
                    Some(element.clone()),
                    now + offset,
                    None,
                )?;
            }
        }
    } else {
        schedule(
            ctx,
            owner,
            cause,
            target,
            STRIKE,
            coordinate,
            Some(element),
            now + delay,
            None,
        )?;
    }
    Ok(cause)
}

#[allow(clippy::too_many_arguments)]
fn schedule(
    ctx: &mut CallbackContext<'_>,
    owner: usize,
    command: usize,
    target: usize,
    effect: &str,
    coordinate: usize,
    strike_element: Option<DamageElement>,
    time: u64,
    energy_group: Option<String>,
) -> Result<(), String> {
    let tables = ntesim_data::skill_levels::frozen::tables();
    let (mut packet, ga_name) =
        crate::simulation::metadata::cached_packet_by_id(&ctx.request.content_id, tables, effect)?;
    let (_, row) = ntesim_data::native_damage::lookup(tables, effect)?;
    let rate = row["AtkRateBaseArray"]
        .get(coordinate)
        .ok_or("Linko native talent coordinate missing")?;
    let rate = ntesim_data::native::parse_native_scalar(rate)?;
    let atk_rate = Ratio {
        numerator: rate
            .numerator()
            .try_into()
            .map_err(|_| "Linko coefficient overflow")?,
        denominator: rate
            .denominator()
            .try_into()
            .map_err(|_| "Linko coefficient overflow")?,
    };
    let ability = ga_name
        .as_deref()
        .ok_or("Linko native ability missing")?
        .to_owned();
    let (category, role) = if let Some(element) = strike_element {
        packet.element = Some(element);
        packet
            .semantic_tags
            .extend([SYNC_TAG.into(), FOLLOW_UP_DAMAGE_TAG.into()]);
        packet.semantic_provenance = Some(packet.provenance.clone());
        (ActionCategory::Other, InputActionRole::Other)
    } else if effect == AMBUSH {
        packet.semantic_tags.insert("xiaozhen_pulse".into());
        packet.semantic_provenance = Some(packet.provenance.clone());
        (ActionCategory::Melee, InputActionRole::Normal)
    } else {
        (ActionCategory::UltraSkill, InputActionRole::Ultimate)
    };
    let metadata = Arc::new(ActionPacketMetadata {
        action: ActionMetadata {
            categories: BTreeSet::from([category]),
            gameplay_tags: Vec::new(),
            ability_id: ability.clone(),
            native_ability_index: None,
            input_role: Some(role),
            input_role_provenance: Some(packet.provenance.clone()),
            primary_slot: None,
            source_evidence: packet.source_evidence.clone(),
            identity_evidence: packet.source_evidence.clone(),
            provenance: packet.provenance.clone(),
        }
        .into(),
        packet: packet.into(),
        binding: ActionPacketBinding {
            retained_playback: false,
            energy_group_id: energy_group,
            kind: ActionPacketBindingKind::NativeDirect,
            initiating_ability_id: ability.clone(),
            packet_ga_name: ga_name,
            provenance: None,
        },
    });
    crate::runtime_api::increment_sequence(ctx.sequence)?;
    let delivery = ScheduledGameEvent {
        time_us: time,
        priority: CausalPriority::HitDelivery,
        seq: *ctx.sequence,
        data: GameEventData::HitDelivery {
            command_index: command,
            actor_index: owner,
            target_index: target,
            ability_id: ability,
            damage_effect_id: effect.into(),
            atk_rate,
            scaling_stat: crate::simulation::NativeScalingStat::Atk,
            metadata,
        },
    };
    // A Strike has its own receipt but advances on the casting animation's
    // clock. During playback the queue already supplies that virtual clock.
    if let Some(action) = ctx.state.origins.triggering_action(command)
        && !ctx.queue.cast_id(owner, action).playback
    {
        let clock = crate::simulation::timer_policy::action(owner, action, false);
        ctx.queue.push_on(clock, delivery);
    } else {
        ctx.queue.push(delivery);
    }
    Ok(())
}

pub(crate) fn initialize(ctx: &mut CallbackContext<'_>, owner: usize) -> Result<(), String> {
    if ctx.state.actors[owner].hp == 0 || ctx.state.active_actor_index == owner {
        return Ok(());
    }
    arm_ambush(ctx, owner)
}

pub(crate) fn on_party_entry(
    ctx: &mut CallbackContext<'_>,
    owner: usize,
    entering: usize,
    trigger: GameCausalTrigger,
) -> Result<(), String> {
    let living = ctx.state.actors[owner].hp > 0;
    let state = ctx.state.actors[owner].character.linko_mut()?;
    if entering == owner {
        state.pet_active = false;
        state.pulse_generation = state.pulse_generation.wrapping_add(1);
    } else if living && !state.pet_active {
        if let GameCausalTrigger::FieldEntry { command_index } = trigger {
            ctx.state.actors[owner].character.linko_mut()?.pulse_trigger = Some(command_index);
        }
        arm_ambush(ctx, owner)?;
    }
    Ok(())
}

fn arm_ambush(ctx: &mut CallbackContext<'_>, owner: usize) -> Result<(), String> {
    let state = ctx.state.actors[owner].character.linko_mut()?;
    state.pet_active = true;
    state.pulse_generation = state.pulse_generation.wrapping_add(1);
    queue_ambush(ctx, owner)
}

fn queue_ambush(ctx: &mut CallbackContext<'_>, owner: usize) -> Result<(), String> {
    let interval = if ctx.request.actors[owner].awakening.has_effect(1) {
        6_000_000
    } else {
        8_000_000
    };
    let generation = ctx.state.actors[owner].character.linko()?.pulse_generation;
    crate::runtime_api::increment_sequence(ctx.sequence)?;
    ctx.queue.push(ScheduledGameEvent {
        time_us: ctx.state.current_time_us + interval,
        priority: CausalPriority::BuffTickOrExpiry,
        seq: *ctx.sequence,
        data: GameEventData::Content(crate::callbacks::ContentEvent::LinkoXiaozhenPulse {
            actor_index: owner,
            generation,
        }),
    });
    Ok(())
}

pub(crate) fn on_pulse(
    ctx: &mut CallbackContext<'_>,
    owner: usize,
    generation: u64,
) -> Result<(), String> {
    let actor = &ctx.state.actors[owner];
    let state = actor.character.linko()?;
    if actor.hp == 0
        || !state.pet_active
        || state.pulse_generation != generation
        || ctx.state.active_actor_index == owner
    {
        return Ok(());
    }
    if let Some(target) = ctx
        .state
        .targets
        .iter()
        .position(|target| target.hp_current > 0)
    {
        let trigger = state
            .pulse_trigger
            .map_or(GameCausalTrigger::InitialState, |command_index| {
                GameCausalTrigger::FieldEntry { command_index }
            });
        let cause = ctx.state.origins.register(
            ctx.request,
            GameAutonomousEventReceipt {
                actor_index: owner,
                active_actor_index: ctx.state.active_actor_index,
                ability_id: "GA_Radio072_Melee".into(),
                time_us: ctx.state.current_time_us,
                trigger,
                recipient_healing: None,
            },
        )?;
        let coordinate = crate::simulation::inputs::normal_coordinate(
            &ctx.request.actors[owner],
            "GA_Radio072_Melee",
        )?;
        schedule(
            ctx,
            owner,
            cause,
            target,
            AMBUSH,
            coordinate,
            None,
            ctx.state.current_time_us,
            None,
        )?;
    }
    queue_ambush(ctx, owner)
}

fn from_hit(
    ctx: &mut CallbackContext<'_>,
    owner: usize,
    ability: &str,
    hit_index: usize,
    hits: &[SettledHit],
) -> Result<usize, String> {
    ctx.state.origins.register_from_hit(
        ctx.request,
        GameAutonomousEventReceipt {
            actor_index: owner,
            active_actor_index: ctx.state.active_actor_index,
            ability_id: ability.into(),
            time_us: ctx.state.current_time_us,
            trigger: GameCausalTrigger::SettledHit { hit_index },
            recipient_healing: None,
        },
        hits,
    )
}

pub(crate) fn observe_party_hit(
    ctx: &mut CallbackContext<'_>,
    owner: usize,
    hit_index: usize,
    hits: &[SettledHit],
) -> Result<(), String> {
    let hit = &hits[hit_index];
    let target = hit.target_index;
    let now = ctx.state.mode_clock.relative_us();
    if ctx.state.actors[owner].hp == 0 {
        return Ok(());
    }
    let target_alive = ctx.state.targets[target].hp_current > 0;
    let packet = ctx
        .state
        .hit_packet(hit.metadata_id)
        .ok_or("Linko hit metadata missing")?;
    let effect = packet.effect;
    if hit.actor_index == owner && effect == AMBUSH && target_alive {
        ctx.state.actors[owner].character.linko_mut()?.mark = Some((target, now + 10_000_000));
        return Ok(());
    }
    let own_sync = hit.actor_index == owner && is_strike(effect);
    let pulse_trigger = own_sync && effect != XIAOZHEN_HIT;
    let converted_support = hit.actor_index != owner && packet.tags.contains(SYNC_TAG);
    let own_strike = own_sync && effect == STRIKE;
    // Fadia's fixed HP transfer has Skill attribution without a new Redirect hit.
    let redirect = (packet.role == Some(InputActionRole::RedirectSkill)
        && effect != crate::characters::fadia::effects::PACKET)
        || effect == FIELD_PULSE_A4;
    let element = packet.element.cloned();
    let state = ctx.state.actors[owner].character.linko_mut()?;
    let baicang = if target_alive && own_strike {
        if let Some((cause, partner)) = state.charged_partner {
            let (_, event) = ctx.state.origins.identify(ctx.request, cause)?;
            (event == hit.autonomous_event_index
                && ctx.request.actors[partner].character_id == "character:1023")
                .then_some(partner)
        } else {
            None
        }
    } else {
        None
    };
    let field_active = super::skill::oversync_remaining_us(state, now) > 0;
    let applied_support = converted_support
        && field_active
        && state.last_field_support.insert(
            hit.actor_index,
            (hit.command_index, hit.autonomous_event_index),
        ) != Some((hit.command_index, hit.autonomous_event_index));
    if target_alive
        && redirect
        && state
            .mark
            .is_some_and(|(marked, deadline)| marked == target && now < deadline)
    {
        state.mark = None;
        state.gain_modulation(ExactFraction::new(34, 1)?)?;
        let xiaozhen = hit.actor_index == owner;
        let effect = if xiaozhen { XIAOZHEN_STRIKE } else { STRIKE };
        let cause = from_hit(
            ctx,
            owner,
            if xiaozhen {
                "GA_Radio072_QTE_FrontToLTE"
            } else {
                "GA_Radio072_QTE_BackToLTE"
            },
            hit_index,
            hits,
        )?;
        let coordinate = crate::simulation::qte_coordinate(&ctx.request.actors[owner])? as usize;
        let group = crate::runtime_api::next_packet_group(owner, &mut ctx.state.actors[owner])?;
        // FrontToLTE uses the event target. BackToLTE uses DamageRange_Female_QTE.
        let recipients = if xiaozhen {
            vec![target]
        } else {
            box_targets(ctx, target)
        };
        for recipient in recipients {
            schedule(
                ctx,
                owner,
                cause,
                recipient,
                effect,
                coordinate,
                Some(DamageElement::Nature),
                ctx.state.current_time_us,
                Some(group.clone()),
            )?;
        }
    }
    if !(own_sync || (converted_support && field_active)) {
        return Ok(());
    }
    if target_alive && let Some(element) = element {
        super::skill::tune(ctx, owner, target, &element)?;
    }
    if let Some(baicang) = baicang {
        let cause = from_hit(ctx, baicang, "GA_Cang_UltraSkill", hit_index, hits)?;
        crate::characters::baicang::words::on_linko_sync(ctx, baicang, cause, target)?;
    }
    if field_active && (pulse_trigger || applied_support) {
        let state = ctx.state.actors[owner].character.linko_mut()?;
        let time = ctx.state.current_time_us;
        if time < state.pulse_ready_us {
            return Ok(());
        }
        // GC_Linko_TriggerLTEAOE applies the base effect, then the cooldown
        // (State.Common.IgnoreTimePause), then checks the additional A4 effect.
        state.pulse_ready_us = time.saturating_add(600_000);
        let coordinate = state.field_talent;
        let extra = ctx.request.actors[owner].awakening.has_effect(4);
        for (ability, effect) in [
            ("GA_Radio072_UltraSkillLTE_AOE", FIELD_PULSE),
            (BURST, FIELD_PULSE_A4),
        ] {
            if effect == FIELD_PULSE_A4 && !extra {
                continue;
            }
            let cause = from_hit(ctx, owner, ability, hit_index, hits)?;
            for target in box_targets(ctx, target) {
                schedule(
                    ctx, owner, cause, target, effect, coordinate, None, time, None,
                )?;
            }
        }
    }
    Ok(())
}

pub(crate) fn classify_ally_support(
    owner: &ActorRuntime,
    world_time_us: u64,
    metadata: &mut Arc<ActionPacketMetadata>,
) {
    if !metadata.packet.semantic_tags.contains(SYNC_TAG)
        && owner
            .character
            .linko()
            .is_ok_and(|linko| super::skill::oversync_remaining_us(linko, world_time_us) > 0)
    {
        let packet = Arc::make_mut(metadata).packet_mut();
        packet
            .semantic_tags
            .extend([SYNC_TAG.into(), FOLLOW_UP_DAMAGE_TAG.into()]);
        packet.semantic_provenance = Some(packet.provenance.clone());
    }
}

pub(crate) fn reaction_for_hit(
    request: &GameScenarioRequest,
    actor: usize,
    runtime: &ActorRuntime,
    command: usize,
    effect: &str,
) -> Result<Option<(usize, ntesim_data::reaction_values::ReactionResult)>, String> {
    if effect != STRIKE || !request.actors[actor].awakening.has_effect(5) {
        return Ok(None);
    }
    let linko = runtime.character.linko()?;
    if linko.skill_sync_command == Some(command)
        && let Some(partner) = linko.skill_partner
    {
        return Ok(skill_reaction(request, partner)?.map(|reaction| (partner, reaction)));
    }
    Ok(None)
}

pub(crate) fn support_charge_actor(
    config: &GameActorConfig,
    actors: &[ActorRuntime],
    actor: usize,
    command: usize,
    packet: &PacketMetadata,
) -> Result<Option<usize>, String> {
    if !config.awakening.has_effect(6) || !packet.semantic_tags.contains(SYNC_TAG) {
        return Ok(None);
    }
    Ok(actors[actor]
        .character
        .linko()?
        .charged_partner
        .filter(|&(source, partner)| source == command && actors[partner].hp > 0)
        .map(|(_, partner)| partner))
}
