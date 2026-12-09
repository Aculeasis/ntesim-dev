//! Documented earliest owner cancel gates, applied before full montage recovery.
use crate::simulation::{GameScenarioRequest, state::ActorRuntime};

fn family(ability: &str) -> Option<super::clock::Cancel> {
    match ability {
        "jump" => Some(super::clock::Cancel::Jump),
        crate::characters::redirect_swap::INPUT => Some(super::clock::Cancel::RedirectSwap),
        "dash" => Some(super::clock::Cancel::Movement),
        "GA_BlackBird_Skill" | "GA_BlackBird_Evolve_Skill" => Some(super::clock::Cancel::Skill),
        "GA_BlackBird_Melee" => Some(super::clock::Cancel::Normal(false)),
        "GA_BlackBird_Evolve_Melee" => Some(super::clock::Cancel::Normal(true)),
        _ => None,
    }
}

pub(crate) fn recovery_override(
    request: &GameScenarioRequest,
    actor: &ActorRuntime,
    ability: &str,
    now: u64,
) -> Result<Option<u64>, String> {
    if ability == "switch_actor" {
        return super::clock::burst_switch_gate(actor, now);
    }
    let Some(family) = family(ability) else {
        return Ok(None);
    };
    if matches!(family, super::clock::Cancel::Normal(_)) && !request.uses_source_timing() {
        return Ok(None);
    }
    super::clock::gate(actor, now, family)
}
