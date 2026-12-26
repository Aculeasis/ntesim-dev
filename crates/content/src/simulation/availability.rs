//! Read-only combat prerequisites. Field/recovery/switch admission remains
//! mandatory when the caller later submits an actual input.
use super::{GameScenarioRequest, state::GameSimulatorState};

pub(super) struct AbilityAvailability {
    pub(super) ready: bool,
    pub(super) cooldown_us: u64,
}

pub(super) fn arc(
    request: &GameScenarioRequest,
    state: &GameSimulatorState,
    actor_index: usize,
) -> Result<bool, String> {
    let config = &request.actors[actor_index];
    let actor = &state.actors[actor_index];
    if actor.hp == 0 || !crate::gear::arc::supports(&config.weapon_id) {
        return Ok(false);
    }
    let now = state.current_time_us;
    let arc = actor
        .equipment
        .projected_arc(config)?
        .for_admission(actor, now)?;
    Ok(actor
        .ability_cooldowns
        .get(arc.ability_id())
        .is_none_or(|&ready_at| ready_at <= now)
        && arc.check_admission(actor_index, actor, now).is_none()
        && crate::registry::validate_player_input_state(request, config, actor).is_ok())
}

pub(super) fn ability(
    request: &GameScenarioRequest,
    state: &GameSimulatorState,
    actor_index: usize,
    ability_id: &str,
    damage_effect_id: &str,
    energy_cost: u64,
) -> AbilityAvailability {
    let actor = &state.actors[actor_index];
    let config = &request.actors[actor_index];
    let utility =
        crate::registry::utility_invocation(config, actor, ability_id, state.current_time_us);
    let energy_cost = if utility.is_some() { 0 } else { energy_cost };
    let cooldown_us = utility
        .map(|action| action.ready_at_us)
        .or_else(|| crate::registry::cooldown_override(config, actor, ability_id, damage_effect_id))
        .unwrap_or_else(|| {
            actor
                .ability_cooldowns
                .get(ability_id)
                .copied()
                .unwrap_or(0)
        })
        // A pending finisher can block admission even while a depleted stock refills.
        .max(actor.tap_refill_deadline(ability_id).unwrap_or(0))
        .saturating_sub(state.current_time_us);
    let failure = crate::registry::resource_admission_failure(
        request,
        request.actions.len(),
        config,
        actor,
        ability_id,
        state.current_time_us,
        state.combat_stamina.as_ref(),
    );
    // Include timed locks that are reported only by resource admission.
    let cooldown_us = match failure.as_ref().map(|failure| &failure.reason) {
        Some(super::GameAdmissionReason::Cooldown { until_us }) => {
            cooldown_us.max(until_us.saturating_sub(state.current_time_us))
        }
        _ => cooldown_us,
    };
    let ready = actor.hp > 0
        && cooldown_us == 0
        && (actor.owner_energy().is_some() || actor.energy.current() >= energy_cost)
        && crate::registry::validate_ability_admission(
            request,
            config,
            actor,
            ability_id,
            state.current_time_us,
        )
        .is_ok()
        && crate::registry::validate_packet_admission(
            config,
            actor,
            ability_id,
            damage_effect_id,
            state.current_time_us,
        )
        .is_ok()
        && failure.is_none();
    AbilityAvailability { ready, cooldown_us }
}
