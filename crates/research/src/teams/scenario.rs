use super::*;

pub fn compile_variant_scenario(variant: &PublishedVariant) -> Result<GameScenarioRequest, String> {
    compile_variant_scenario_with_overrides(variant, None)
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ActorOverride {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weapon_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weapon_tier: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub set_id: Option<String>,
    pub static_stats: GameActorStaticStats,
}

/// Construct a partial preview with optional caller actor overrides. Every
/// variant actor must have an override when a map is supplied; no fallback.
/// This function does not audit the supplied stats' source or build legality.
pub fn compile_variant_scenario_with_actor_overrides(
    variant: &PublishedVariant,
    actor_overrides: Option<&std::collections::BTreeMap<String, ActorOverride>>,
) -> Result<GameScenarioRequest, String> {
    let composition = variant.slots.join("+");
    let mut scenario = crate::profiling::build_pilot_scenario(
        &composition,
        crate::acceptance_spec::AcceptanceScenarioKind::SingleTargetReal120,
        Ratio {
            numerator: 1,
            denominator: 1,
        },
        42,
        actor_overrides,
    )?;
    // The preview uses caller-supplied stats and gear parameters.
    scenario.stochastic_crit = None;
    // Keep the same post-action preview window after any fixture entry offset.
    scenario.relative_duration_us =
        20_000_000 + crate::profiling::preview_entry_offset_us(&composition);
    if let Some(GameActionCommand::Wait {
        timestamp_us,
        duration_us,
    }) = scenario.actions.last_mut()
    {
        *duration_us = scenario
            .relative_duration_us
            .checked_sub(*timestamp_us)
            .ok_or("published preview inputs exceed their horizon")?;
    }
    if actor_overrides.is_none() {
        for actor in &mut scenario.actors {
            actor.static_stats.crit_rate = Ratio {
                numerator: 1,
                denominator: 20,
            };
            actor.static_stats.crit_damage_bonus = Ratio {
                numerator: 1,
                denominator: 2,
            };
        }
    }
    Ok(scenario)
}

/// Construct a partial preview with optional caller static overrides. Every
/// variant actor must have an override when a map is supplied; no fallback.
/// This function does not audit the supplied stats' source or build legality.
pub fn compile_variant_scenario_with_overrides(
    variant: &PublishedVariant,
    stat_overrides: Option<&std::collections::BTreeMap<String, GameActorStaticStats>>,
) -> Result<GameScenarioRequest, String> {
    let actor_overrides = stat_overrides.map(actor_overrides);
    compile_variant_scenario_with_actor_overrides(variant, actor_overrides.as_ref())
}

pub(super) fn actor_overrides(
    stats: &std::collections::BTreeMap<String, GameActorStaticStats>,
) -> std::collections::BTreeMap<String, ActorOverride> {
    stats
        .iter()
        .map(|(k, v)| {
            (
                k.clone(),
                ActorOverride {
                    weapon_id: None,
                    weapon_tier: None,
                    set_id: None,
                    static_stats: v.clone(),
                },
            )
        })
        .collect::<std::collections::BTreeMap<_, _>>()
}
