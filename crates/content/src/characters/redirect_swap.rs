use crate::simulation::{
    GameActionCommand, GameActorConfig, GameScenarioRequest, state::ActorRuntime,
};

pub(crate) const MODEL: crate::HypothesisId = crate::HypothesisId::CombatRedirectSwapV1;
/// Internal owner recovery query for the independent E swap coordinate.
pub(crate) const INPUT: &str = "redirect_skill_swap";

pub(crate) fn deadline(
    request: &GameScenarioRequest,
    config: &GameActorConfig,
    actor: &ActorRuntime,
    now: u64,
    existing: Option<(u64, crate::HypothesisId)>,
    owner_opening: impl FnOnce() -> Result<Option<u64>, String>,
) -> Result<Option<u64>, String> {
    if !request.uses_source_timing() || actor.locked_until_us <= now {
        return Ok(None);
    }
    let Some(command) = actor.redirect_cast else {
        return Ok(None);
    };
    let Some(GameActionCommand::InvokeAbility {
        ability_id,
        timestamp_us,
        ..
    }) = request.actions.get(command)
    else {
        return Ok(None);
    };
    if *timestamp_us != actor.last_action_start_us {
        return Ok(None);
    }
    let owner = config.character_id.as_str();
    let held = request
        .hold_inputs
        .get(&command)
        .is_some_and(|hold| hold.duration_us > 0);
    // A distinct explicit switch window remains authoritative. Shinku's prior
    // Skill override is its Move fallback, not an independent switch binding.
    if owner != "character:1076" && existing.is_some_and(|(time, _)| time != actor.locked_until_us)
    {
        return Ok(None);
    }
    let deadline = match (owner, ability_id.as_str()) {
        ("character:1046", "GA_Female046_Skill") => super::zero::timing::skill_swap_deadline(actor),
        ("character:1072", _) => None,
        ("character:1073", _)
            if held || super::chiz::pressed::held::finish::is_buffered(actor, command) =>
        {
            None
        }
        ("character:1075", _) if held => None,
        ("character:1033", "GA_Adler_Skill") => super::adler::timing::skill_swap_deadline(actor),
        ("character:1003", "GA_Sagiri_Skill" | "GA_Sagiri_Skill2") => {
            super::sakiri::timing::skill_swap_deadline(actor)
        }
        ("character:1008", "GA_Skia_Skill") => super::skia::entry_state::skill_swap_deadline(actor),
        ("character:1076", _) => super::shinku::timing::skill_swap_deadline(actor),
        ("character:1004", "GA_Lacrimosa_Skill") => {
            super::lacrimosa::skill::morning_swap_deadline(actor)
        }
        ("character:1071" | "character:1055" | "character:1070", _) => None,
        ("character:1052", "GA_Jin_Skill") => super::hotori::skill::skill_swap_deadline(actor),
        _ => owner_opening()?,
    };
    Ok(deadline.filter(|&time| *timestamp_us <= time && time < actor.locked_until_us))
}
