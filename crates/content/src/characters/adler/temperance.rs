use crate::simulation::state::ActorRuntime;
use crate::{formula::Ratio, simulation::GameScenarioRequest};
use ntesim_core::buffs::dispatch::{BuffManager, BuffStackingScope, TargetEffect};
use std::collections::BTreeMap;

mod group;
pub(crate) use group::Group;

pub(crate) const RNG_STREAM: &str = "adler.temperance";
pub(crate) const RNG_SELECTOR: u64 = 58;
pub(crate) const DURATION_US: u64 = 15_000_000;
pub(crate) const REDUCTION: Ratio = Ratio {
    numerator: 1,
    denominator: 10,
};
const SOURCE: &str = "character:1033";
const OUTCOMES: [&str; 3] = [
    "adler.temperance_atk",
    "adler.temperance_resistance",
    "adler.temperance_break",
];

fn owner(request: &GameScenarioRequest, actors: &[ActorRuntime]) -> Result<Option<usize>, String> {
    let Some((owner, config)) = request
        .actors
        .iter()
        .enumerate()
        .find(|(index, config)| config.character_id == SOURCE && actors[*index].hp > 0)
    else {
        return Ok(None);
    };
    let breakthrough = ntesim_data::skill_levels::breakthrough(
        SOURCE,
        config.character_level,
        config.character_max_level,
    )?;
    Ok((breakthrough >= 2).then_some(owner))
}

pub(crate) struct Application {
    pub owner: usize,
    pub buff_id: &'static str,
    pub outcome: u64,
}

pub(crate) fn on_scorch(
    request: &GameScenarioRequest,
    actors: &[ActorRuntime],
    buffs: &mut BuffManager,
    target: usize,
    now_us: u64,
    draw: impl FnOnce(&'static str, u64) -> Result<u64, String>,
) -> Result<Option<Application>, String> {
    let Some(owner) = owner(request, actors)? else {
        return Ok(None);
    };
    let outcome = draw(RNG_STREAM, OUTCOMES.len() as u64)?;
    let buff_id = apply(buffs, owner, target, now_us, outcome)?;
    Ok(Some(Application {
        owner,
        buff_id,
        outcome,
    }))
}

fn apply(
    buffs: &mut BuffManager,
    owner: usize,
    target: usize,
    now_us: u64,
    outcome: u64,
) -> Result<&'static str, String> {
    // Refreshes can reuse all eight resistance channels without rebuilding
    // either the channel names or their modifier maps on each Scorch.
    static MODIFIERS: std::sync::LazyLock<[BTreeMap<String, Ratio>; 3]> =
        std::sync::LazyLock::new(|| {
            [
                BTreeMap::from([(
                    "atk_percent_reduction".into(),
                    Ratio {
                        numerator: 1,
                        denominator: 5,
                    },
                )]),
                [
                    "PHYSICAL",
                    "MENTAL",
                    "ECharacterElementType::CHARACTER_ELEMENT_TYPE_COSMOS",
                    "ECharacterElementType::CHARACTER_ELEMENT_TYPE_NATURE",
                    "ECharacterElementType::CHARACTER_ELEMENT_TYPE_INCANTATION",
                    "ECharacterElementType::CHARACTER_ELEMENT_TYPE_CHAOS",
                    "ECharacterElementType::CHARACTER_ELEMENT_TYPE_PSYCHE",
                    "ECharacterElementType::CHARACTER_ELEMENT_TYPE_LAKSHANA",
                ]
                .into_iter()
                .map(|channel| (format!("resistance_reduction:{channel}"), REDUCTION))
                .collect(),
                BTreeMap::from([("incoming_break_efficiency".into(), REDUCTION)]),
            ]
        });
    let outcome = usize::try_from(outcome).map_err(|_| "invalid Adler Temperance outcome")?;
    let id = *OUTCOMES
        .get(outcome)
        .ok_or("invalid Adler Temperance outcome")?;
    buffs
        .apply_target_effect(
            TargetEffect {
                id,
                source: SOURCE,
                stacking_scope: BuffStackingScope::PerSource,
                duration_us: DURATION_US,
                max_stacks: 1,
                semantic_tags: &Default::default(),
                stat_modifiers: &MODIFIERS[outcome],
            },
            target,
            owner,
            now_us,
            1,
        )
        .map_err(|error| format!("buff application failed: {error:?}"))?;
    Ok(id)
}

pub(crate) fn clear_target(buffs: &mut BuffManager, target: usize) {
    let target = target.to_string();
    for id in OUTCOMES {
        buffs.remove_target_buff(id, SOURCE, &target);
    }
}
