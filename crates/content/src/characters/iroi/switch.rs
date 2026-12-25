use super::regression::LambType;
use crate::runtime_api::{CallbackContext, SwitchPlan, SwitchSubstitution};
use crate::simulation::{
    GameEventPayload, GameEventReceipt, GameScenarioRequest, rejection::AdmissionFailure,
    state::GameSimulatorState,
};
use ntesim_data::reaction_values::ReactionResult;

/// Resolve without writing state. A restoration is applied to a private candidate
/// by switch admission. A substitute never transfers field control.
pub(super) fn plan(
    request: &GameScenarioRequest,
    state: &GameSimulatorState,
    owner: usize,
    target_actor_index: usize,
) -> Result<SwitchPlan, String> {
    let now = state.current_time_us;
    let actor = &state.actors[owner];
    let Ok(iroi_state) = actor.character.iroi() else {
        return Ok(SwitchPlan::Ordinary);
    };
    let Some(lamb) = iroi_state.regressed_allies.get(&target_actor_index) else {
        return Ok(SwitchPlan::Ordinary);
    };
    if owner != state.active_actor_index || actor.hp == 0 {
        let message = "Only a living, active Iroi can select an ally in Regression.";
        return Ok(SwitchPlan::Rejected(AdmissionFailure {
            reason: crate::simulation::GameAdmissionReason::Other {
                message: message.into(),
            },
            message: message.into(),
        }));
    }
    if iroi_state.dream_active && iroi_state.dream_is_ivory && !iroi_state.revive_used_in_dream {
        return Ok(SwitchPlan::Restore(super::regression::revive_regression));
    }

    let until_us = state
        .player_recovery_deadline(actor, actor.switch_action_locked_until_us)
        .map_err(|error| error.message)?;
    if now < until_us {
        return Ok(SwitchPlan::Rejected(AdmissionFailure {
            reason: crate::simulation::GameAdmissionReason::Cooldown { until_us },
            message: format!("SWITCH_ON_COOLDOWN: switch on cooldown until {until_us}"),
        }));
    }
    if actor.cycle.current() < 100 {
        return Ok(SwitchPlan::Rejected(AdmissionFailure {
            reason: crate::simulation::GameAdmissionReason::RotationBlock {
                category: crate::simulation::RotationWarningKind::InsufficientResources,
                until_us: None,
                message: format!(
                    "INSUFFICIENT_CYCLE: Iroi requires 100 Cycle for sheep Support (available: {})",
                    actor.cycle.current()
                ),
            },
            message: "INSUFFICIENT_CYCLE: Iroi requires 100 Cycle for sheep Support".into(),
        }));
    }

    let qte_cd_until = iroi_state
        .lamb_cooldowns
        .get(&(target_actor_index, 0))
        .copied()
        .unwrap_or(0);
    if now < qte_cd_until {
        return Ok(SwitchPlan::Rejected(AdmissionFailure {
            reason: crate::simulation::GameAdmissionReason::Cooldown {
                until_us: qte_cd_until,
            },
            message: "COOLDOWN: lamb QTE is on cooldown".into(),
        }));
    }

    let ally_element = crate::registry::get_character_descriptor_by_id(
        &request.actors[target_actor_index].character_id,
    )?
    .element;
    let is_cosmos = matches!(ally_element.to_uppercase().as_str(), "COSMOS" | "ETHER");
    let is_incant = matches!(
        ally_element.to_uppercase().as_str(),
        "INCANTATION" | "CHAOS"
    );
    if !is_cosmos && !is_incant {
        return Ok(SwitchPlan::Rejected(AdmissionFailure {
            reason: crate::simulation::GameAdmissionReason::Other {
                message: "represented ally element must be Cosmos or Incantation for sheep Support"
                    .into(),
            },
            message:
                "NONADJACENT_ELEMENT: represented ally element cannot produce QTE Guang or Zhou"
                    .into(),
        }));
    }

    Ok(SwitchPlan::Substitute(Box::new(SheepSupport {
        lamb_type: lamb.kind,
        is_cosmos,
    })))
}

struct SheepSupport {
    lamb_type: LambType,
    is_cosmos: bool,
}
impl SwitchSubstitution for SheepSupport {
    fn commit(
        self: Box<Self>,
        ctx: &mut CallbackContext<'_>,
        command_index: usize,
        old_actor: usize,
        target_actor_index: usize,
    ) -> Result<(ReactionResult, crate::simulation::PendingEvent), String> {
        let Self {
            lamb_type,
            is_cosmos,
        } = *self;
        let request = ctx.request;
        let now = ctx.state.current_time_us;
        ctx.state.actors[old_actor]
            .cycle
            .spend(100)
            .map_err(|e| format!("Cycle spend failed: {e:?}"))?;
        ctx.state.actors[old_actor].cycle_ledger.spend(100)?;

        let cd_us = match lamb_type {
            LambType::Gun => 1_000_000,
            _ => 6_000_000,
        };
        ctx.state.actors[old_actor]
            .character
            .iroi_mut()?
            .lamb_cooldowns
            .insert((target_actor_index, 0), now.saturating_add(cd_us));

        let effect = sheep_qte_effect(lamb_type, is_cosmos);

        let mut metadata = crate::simulation::metadata::resolve_requested_action_packet(
            &request.content_id,
            ntesim_data::skill_levels::frozen::tables(),
            &request.actors[old_actor].character_id,
            "GA_Oneiroi_Skill",
            effect,
            None,
        )?;
        let index = crate::characters::resonance::skill_coordinate(
            &request.actors[old_actor],
            "GA_Oneiroi_Skill",
        )?;
        let (atk_rate, _) = crate::simulation::inputs::coefficient(
            request,
            &request.actors[old_actor],
            "GA_Oneiroi_Skill",
            effect,
            index,
        )?;
        metadata.binding.energy_group_id = Some(crate::runtime_api::next_packet_group(
            old_actor,
            &mut ctx.state.actors[old_actor],
        )?);
        let metadata = std::sync::Arc::new(metadata);

        for target_index in super::sheep_targets(ctx.state) {
            *ctx.sequence += 1;
            ctx.queue
                .push(crate::simulation::events::ScheduledGameEvent {
                    time_us: now,
                    priority: crate::execution::CausalPriority::HitDelivery,
                    seq: *ctx.sequence,
                    data: crate::simulation::events::GameEventData::HitDelivery {
                        command_index,
                        actor_index: old_actor,
                        target_index,
                        ability_id: "GA_Oneiroi_Skill".into(),
                        damage_effect_id: effect.into(),
                        atk_rate,
                        scaling_stat: crate::simulation::NativeScalingStat::BaseAtk,
                        metadata: std::sync::Arc::clone(&metadata),
                    },
                });
        }

        let reaction_result = if is_cosmos {
            ntesim_data::reaction_values::ReactionResult::Blossom
        } else {
            ntesim_data::reaction_values::ReactionResult::Hexed
        };

        Ok((
            reaction_result,
            GameEventReceipt {
                time_us: now,
                phase: "ActionAdmission".into(),
                event_kind: "iroi_sheep_support".into(),
                active_actor: old_actor,
                hit_index: None,
                from_actor: Some(old_actor),
                to_actor: Some(target_actor_index),
                energy_change: None,
                energy_fanout: None,
                data: Some(GameEventPayload {
                    lamb_type: Some(format!("{lamb_type:?}")),
                    ..Default::default()
                }),
            },
        ))
    }
}
fn sheep_qte_effect(lamb_type: LambType, is_cosmos: bool) -> &'static str {
    match (lamb_type, is_cosmos) {
        (LambType::Gun, true) => "GE_Player_Oneiroi_GunAI_QTE_Guang_Damage",
        (LambType::Gun, false) => "GE_Player_Oneiroi_GunAI_QTE_Zhou_Damage",
        (LambType::Syringe, true) => "GE_Player_Oneiroi_SyringeAI_QTE_Guang_Damage",
        (LambType::Syringe, false) => "GE_Player_Oneiroi_SyringeAI_QTE_Zhou_Damage",
        (LambType::Trumpet, true) => "GE_Player_Oneiroi_TrumpetAI_QTE_Guang_Damage",
        (LambType::Trumpet, false) => "GE_Player_Oneiroi_TrumpetAI_QTE_Zhou_Damage",
    }
}
