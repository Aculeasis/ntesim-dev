//! B2 source values and the selected generation-captured Stain policy.
use crate::runtime_api::StainEnhancement;
use crate::simulation::{GameScenarioRequest, state::GameSimulatorState};

pub(crate) fn policy(
    request: &GameScenarioRequest,
    state: &GameSimulatorState,
) -> Result<Option<StainEnhancement>, String> {
    for (index, actor) in request.actors.iter().enumerate() {
        if actor.character_id != "character:1042" || state.actors[index].hp == 0 {
            continue;
        }
        let breakthrough = ntesim_data::skill_levels::breakthrough(
            &actor.character_id,
            actor.character_level,
            actor.character_max_level,
        )?;
        if breakthrough < 2 {
            continue;
        }
        // DT_ReactionExtendDataTable1042 DamageUpRatio=.10; native cue's
        // eight-second time change extends the shared12-second generation once.
        return Ok(Some(StainEnhancement {
            duration_us: 20_000_000,
            base_bonus: crate::formula::Ratio {
                numerator: 1,
                denominator: 10,
            },
        }));
    }
    Ok(None)
}
