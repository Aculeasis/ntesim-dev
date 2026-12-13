//! Canonical authored actions follow the owner's current replacement form.
use crate::simulation::state::ActorRuntime;

pub(crate) fn select(
    actor: &ActorRuntime,
    command: &mut crate::runtime_api::SourceAbility<'_>,
) -> Result<(), String> {
    if !super::form::active(actor) {
        return Ok(());
    }
    let evolved = match command.ability_id {
        "GA_BlackBird_Melee" => "GA_BlackBird_Evolve_Melee",
        "GA_BlackBird_Skill" => "GA_BlackBird_Evolve_Skill",
        "GA_BlackBird_UltraSkill" => "GA_BlackBird_Evolve_UltraSkill",
        _ => return Ok(()),
    };
    let packet = if command.damage_effect_id == super::secondary::PLUNGE {
        super::secondary::EVOLVE_PLUNGE
    } else {
        super::primary_packet(evolved).ok_or("Blackbird evolved canonical packet is missing.")?
    };
    command.ability_id = evolved;
    command.damage_effect_id = packet;
    if evolved == "GA_BlackBird_Evolve_UltraSkill" {
        command.energy_cost = 0;
        command.cooldown_us = 0;
        command.recovery_us = 4_083_334;
    }
    Ok(())
}
