use crate::HypothesisId;
pub(crate) mod projection;
use crate::runtime_api::DamageContext;
use crate::simulation::{ExactFraction, GameScenarioRequest, GearProcConfig};
use ntesim_core::buffs::dispatch::{BuffManager, BuffRecipient, BuffStackingScope};
use std::borrow::Cow;
use std::collections::BTreeMap;

pub(crate) const HYPOTHESIS_ID: HypothesisId = HypothesisId::SetsStreetBoxerV2;
const POWERED_MODIFIER: &str = "street_boxer.crit_rate";

pub(crate) fn crit_rate_bonus(ctx: &DamageContext<'_>) -> Result<ExactFraction, String> {
    let mut total = ExactFraction::from_ratio(
        ctx.buff_stats
            .get(POWERED_MODIFIER)
            .copied()
            .unwrap_or_else(ntesim_core::formula::Ratio::zero),
    )?;
    for proc in &ctx.config.gear_procs {
        if let GearProcConfig::StreetBoxerCrit {
            crit_rate_bonus,
            baseline_in_stats: false,
            ..
        } = proc
        {
            total = total.add(ExactFraction::from_ratio(*crit_rate_bonus)?)?;
        }
    }
    Ok(total)
}

pub(crate) fn on_team_reaction(
    request: &GameScenarioRequest,
    actor_index: usize,
    time_us: u64,
    reaction: &ntesim_data::reaction_values::ReactionResult,
    buffs: &mut Cow<'_, BuffManager>,
    assumptions: &mut Cow<'_, BTreeMap<String, String>>,
) -> Result<bool, String> {
    use ntesim_data::reaction_values::ReactionResult;
    if !matches!(reaction, ReactionResult::Stain | ReactionResult::Remora) {
        return Ok(false);
    }
    let mut triggered = false;
    for proc in &request.actors[actor_index].gear_procs {
        let GearProcConfig::StreetBoxerCrit {
            powered_crit_rate_bonus,
            duration_us,
            ..
        } = proc
        else {
            continue;
        };
        crate::runtime_api::record_hypothesis_id(request, assumptions.to_mut(), HYPOTHESIS_ID)?;
        crate::simulation::state::apply_timed_buff(
            buffs.to_mut(),
            crate::simulation::state::TimedBuffDeclaration::reset(
                "street_boxer.reaction_window",
                "set:Suit5",
                BuffRecipient::SelfActor,
                *duration_us,
                BuffStackingScope::PerSource,
                BTreeMap::from([(
                    POWERED_MODIFIER.into(),
                    ExactFraction::from_ratio(*powered_crit_rate_bonus)?,
                )]),
            ),
            actor_index,
            time_us,
        )?;
        triggered = true;
    }
    Ok(triggered)
}

pub(crate) fn validate_config(
    proc: &GearProcConfig,
    ctx: &crate::gear::validation::ConfigContext<'_>,
) -> Result<crate::gear::validation::ProcValidation, String> {
    let GearProcConfig::StreetBoxerCrit {
        crit_rate_bonus,
        powered_crit_rate_bonus,
        duration_us,
        baseline_in_stats,
    } = proc
    else {
        return Err("Street Boxer validator received the wrong proc kind".into());
    };
    if ctx.actor.set_id.as_deref() != Some("set:Suit5") {
        return Err("Street Boxer requires equipped set:Suit5".into());
    }
    for ratio in [crit_rate_bonus, powered_crit_rate_bonus] {
        let value = ExactFraction::from_ratio(*ratio)?;
        if value.is_zero() || value.numerator > value.denominator {
            return Err("Street Boxer requires a positive fractional crit bonus <= 1".into());
        }
    }
    if *duration_us == 0 {
        return Err("Street Boxer requires positive reaction duration".into());
    }
    if *baseline_in_stats
        && ExactFraction::from_ratio(ctx.actor.static_stats.crit_rate)?
            .try_cmp(ExactFraction::from_ratio(*crit_rate_bonus)?)
            .map_err(String::from)?
            .is_lt()
    {
        return Err("Street Boxer compiled baseline requires sufficient static CR".into());
    }
    Ok(crate::gear::validation::ProcValidation {
        kind: "street_boxer",
        duration_us: *duration_us,
    })
}
