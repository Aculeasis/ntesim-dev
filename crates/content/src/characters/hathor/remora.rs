//! Delay Warning captures one enhanced shared Remora generation.
use crate::runtime_api::RemoraEnhancement;
use crate::simulation::{GameScenarioRequest, state::GameSimulatorState};

pub(crate) fn policy(
    request: &GameScenarioRequest,
    state: &GameSimulatorState,
) -> Result<Option<RemoraEnhancement>, String> {
    for (owner, config) in request.actors.iter().enumerate() {
        if config.character_id != "character:1025" || state.actors[owner].hp == 0 {
            continue;
        }
        let breakthrough = ntesim_data::skill_levels::breakthrough(
            &config.character_id,
            config.character_level,
            config.character_max_level,
        )?;
        if breakthrough < 2 {
            continue;
        }
        // Delay Warning's selected description:12s Remora and target CR+.10.
        return Ok(Some(RemoraEnhancement {
            duration_us: 12_000_000,
            crit_rate_bonus: crate::formula::Ratio {
                numerator: 1,
                denominator: 10,
            },
        }));
    }
    Ok(None)
}
