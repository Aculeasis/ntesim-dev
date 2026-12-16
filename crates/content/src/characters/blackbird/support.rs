//! Qualified entry owns QTE; its B4 cue is independent from damage connection.
use crate::runtime_api::{CastContext, SupportEntry};
use crate::simulation::{
    GameScenarioRequest,
    events::{GameEventData, ScheduledGameEvent},
    state::{ActorRuntime, GameSimulatorState},
};
pub(crate) const ABILITY: &str = "GA_BlackBird_QTE";
pub(crate) const PACKET: &str = "GE_Player_BlackBird_QTE_Damage";
pub(crate) const EVOLVED_ABILITY: &str = "GA_BlackBird_Evolve_QTE";
pub(crate) const EVOLVED_PACKET: &str = "GE_Player_BlackBird_Evolve_QTE_Damage";
pub(crate) const EVOLVED_EXTRA_PACKET: &str = "GE_Player_BlackBird_Evolve_QTE_Extra_Damage";
const MALICE_MARKER_US: u64 = 1_002_488;
pub(crate) const ENTRY: SupportEntry = SupportEntry {
    ability_id: ABILITY,
    damage_effect_id: PACKET,
    hit_delay_us: 1_000_222,
    recovery_us: 1_333_181,
    extra_damage_effects: &[],
};
pub(crate) const EVOLVED_ENTRY: SupportEntry = SupportEntry {
    ability_id: EVOLVED_ABILITY,
    damage_effect_id: EVOLVED_PACKET,
    hit_delay_us: 878_181,
    recovery_us: 1_167_929,
    extra_damage_effects: &[],
};
pub(crate) fn select(
    _request: &GameScenarioRequest,
    state: &GameSimulatorState,
    new: usize,
    qualified_support: bool,
) -> Result<Option<&'static SupportEntry>, String> {
    if !SupportEntry::available(&state.actors[new], state.current_time_us, qualified_support) {
        return Ok(None);
    }
    if super::form::active(&state.actors[new]) {
        return Ok(Some(&EVOLVED_ENTRY));
    }
    Ok(Some(&ENTRY))
}
pub(crate) fn on_cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
    let evolved = ctx.ability_id == EVOLVED_ABILITY;
    if ctx.ability_id != ABILITY && !evolved {
        return Ok(());
    }
    let packet = if evolved { EVOLVED_PACKET } else { PACKET };
    if !matches!(
        ctx.request.actions.get(ctx.command_index),
        Some(crate::simulation::GameActionCommand::SwitchActor { .. })
    ) {
        return Err(
            "Blackbird QTE is an engine-owned qualified entry, not an authored ability input"
                .into(),
        );
    }
    if evolved && !ctx.is_playback() && !super::form::active(ctx.actor) {
        return Err("Blackbird evolved QTE requires active transformation form".into());
    }
    ctx.scope_primary_aoe(packet)?;
    if evolved {
        return Ok(());
    }
    let breakthrough = ntesim_data::skill_levels::breakthrough(
        &ctx.config.character_id,
        ctx.config.character_level,
        ctx.config.character_max_level,
    )?;
    if breakthrough >= 4 {
        crate::runtime_api::increment_sequence(ctx.sequence)?;
        ctx.queue.push(ScheduledGameEvent {
            time_us: ctx
                .time_us
                .checked_add(MALICE_MARKER_US)
                .ok_or("Blackbird QTE marker overflow")?,
            priority: ntesim_core::execution::CausalPriority::BuffTickOrExpiry,
            seq: *ctx.sequence,
            data: GameEventData::Content(crate::callbacks::ContentEvent::Blackbird(
                super::events::Event::SupportMalice {
                    actor_index: ctx.actor_index,
                    command_index: ctx.command_index,
                    progress_us: MALICE_MARKER_US,
                },
            )),
        });
    }
    Ok(())
}
pub(crate) fn switch_lock(
    _request: &GameScenarioRequest,
    actor: &ActorRuntime,
    ability: &str,
    now: u64,
) -> Option<u64> {
    if ability != "switch_actor" {
        return None;
    }
    let crate::characters::RuntimeState::Blackbird(state) = &actor.character else {
        return None;
    };
    (state.qte_switch_until_us > now)
        .then_some(actor.locked_until_us.max(state.qte_switch_until_us))
}
pub(crate) fn energy(
    ability: &str,
    packet: &str,
) -> Option<crate::runtime_api::DirectPacketEnergyPolicy> {
    if ability == ABILITY && packet == PACKET {
        return Some(crate::runtime_api::DirectPacketEnergyPolicy {
            trigger: crate::runtime_api::PacketEnergyTrigger::AppliedHpLoss,
            event_kind: "blackbird_support_energy_grant",
        });
    }
    (ability == EVOLVED_ABILITY && packet == EVOLVED_PACKET).then_some(
        crate::runtime_api::DirectPacketEnergyPolicy {
            trigger: crate::runtime_api::PacketEnergyTrigger::AppliedHpLoss,
            event_kind: "blackbird_evolved_support_energy_grant",
        },
    )
}
