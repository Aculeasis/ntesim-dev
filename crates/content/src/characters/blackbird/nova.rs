//! B2 pending-settlement value, captured base-ATK cap and bounded Nova lineage.
use crate::runtime_api::NovaEndEffect;
use crate::simulation::{
    ExactFraction, GameScenarioRequest, metadata::ActionPacketMetadata, state::GameSimulatorState,
};

pub(crate) const PACKET: &str = "GE_Reaction_4_new_1042_Damage";

#[derive(Clone, Debug)]
pub(crate) struct Accumulator {
    pub(crate) until_us: u64,
    pub(crate) triggering_support: Option<usize>,
    pub(crate) applied_hp: u128,
    companion_hp: Vec<u128>,
    pub(crate) cap: ExactFraction,
    pub(crate) reapply: bool,
}

pub(crate) fn validate(
    request: &GameScenarioRequest,
    state: &GameSimulatorState,
) -> Result<bool, String> {
    let mut enabled = false;
    for (owner, actor) in request.actors.iter().enumerate() {
        if eligible(actor, state.actors[owner].hp)? {
            enabled = true;
        }
    }
    Ok(enabled)
}

fn eligible(config: &crate::simulation::GameActorConfig, hp: u64) -> Result<bool, String> {
    if config.character_id != "character:1042" || hp == 0 {
        return Ok(false);
    }
    let breakthrough = ntesim_data::skill_levels::breakthrough(
        &config.character_id,
        config.character_level,
        config.character_max_level,
    )?;
    Ok(breakthrough >= 2)
}

pub(crate) fn create(
    request: &GameScenarioRequest,
    state: &mut GameSimulatorState,
    target: usize,
    generation: u64,
    command: usize,
    until_us: u64,
    reapply: bool,
) -> Result<(), String> {
    validate(request, state)?;
    for (owner, config) in request.actors.iter().enumerate() {
        if !eligible(config, state.actors[owner].hp)? {
            continue;
        }
        let ledger = &mut state.actors[owner].character.blackbird_mut()?.nova;
        ledger.insert(
            (target, generation),
            Accumulator {
                until_us,
                triggering_support: reapply.then_some(command),
                applied_hp: 0,
                companion_hp: Vec::new(),
                cap: ExactFraction::new(u128::from(config.static_stats.base_atk) * 1000, 1)?,
                reapply,
            },
        );
    }
    Ok(())
}

pub(crate) fn observe(
    request: &GameScenarioRequest,
    state: &mut GameSimulatorState,
    target: usize,
    original_support: Option<usize>,
    metadata: &ActionPacketMetadata,
    applied_hp: u64,
    companion_damage: &[u64],
) -> Result<(), String> {
    if applied_hp == 0
        || matches!(
            metadata.packet.damage_effect_id.as_str(),
            "ntesim.reaction.nova" | PACKET
        )
    {
        return Ok(());
    }
    let now = state.current_time_us;
    for (owner, config) in request.actors.iter().enumerate() {
        if config.character_id != "character:1042" || state.actors[owner].hp == 0 {
            continue;
        }
        for ((recipient, _), entry) in &mut state.actors[owner].character.blackbird_mut()?.nova {
            if *recipient == target
                && now < entry.until_us
                && original_support.is_none_or(|id| entry.triggering_support != Some(id))
            {
                // Only the original Support cast and its children are excluded.
                // Another action or a playback can share its script command.
                // Keep rounded, applied HP separate through the owner's cap.
                if !companion_damage.is_empty() {
                    entry.companion_hp.resize(companion_damage.len(), 0);
                    for (total, &amount) in entry.companion_hp.iter_mut().zip(companion_damage) {
                        *total = total
                            .checked_add(u128::from(amount))
                            .ok_or("Blackbird Nova HP accumulator overflow")?;
                    }
                }
                entry.applied_hp = entry
                    .applied_hp
                    .checked_add(u128::from(applied_hp))
                    .ok_or("Blackbird Nova HP accumulator overflow")?;
            }
        }
    }
    Ok(())
}

pub(crate) fn end(
    request: &GameScenarioRequest,
    state: &mut GameSimulatorState,
    owner: usize,
    target: usize,
    generation: u64,
    status_ended: bool,
) -> Result<Option<NovaEndEffect>, String> {
    let entry = state.actors[owner]
        .character
        .blackbird_mut()?
        .nova
        .remove(&(target, generation));
    let Some(entry) = entry else {
        return Ok(None);
    };
    if !status_ended || !eligible(&request.actors[owner], state.actors[owner].hp)? {
        return Ok(None);
    }
    let pending_damage = pending(entry.applied_hp, entry.cap)?;
    let companion_damage = entry
        .companion_hp
        .into_iter()
        .map(|amount| pending(amount, entry.cap)?.round_u64())
        .collect::<Result<_, String>>()?;
    Ok(Some(NovaEndEffect {
        owner_actor_index: owner,
        pending_damage,
        companion_damage,
        damage_effect_id: PACKET,
        ability_id: "GA_BlackBird_Passive_1",
        reapply: entry.reapply,
    }))
}

// DT_ReactionExtendDataTable1042 applies 20% and a 1000 * base ATK cap
// once, before fixed settlement. The captured cap is an integer.
fn pending(applied_hp: u128, cap: ExactFraction) -> Result<ExactFraction, String> {
    let uncapped = ExactFraction::new(applied_hp, 5)?;
    let threshold = cap
        .numerator
        .checked_mul(uncapped.denominator)
        .ok_or("Blackbird Nova cap comparison overflow")?;
    Ok(if uncapped.numerator > threshold {
        cap
    } else {
        uncapped
    })
}
