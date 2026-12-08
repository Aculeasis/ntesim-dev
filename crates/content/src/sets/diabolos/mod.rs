use crate::HypothesisId;
pub(crate) mod projection;
use crate::runtime_api::{DamageContext, HitModifiers};
use crate::simulation::metadata::{DamageElement, PacketMetadata};
use crate::simulation::{ExactFraction, GameScenarioRequest, GearProcConfig};
use ntesim_core::buffs::dispatch::{BuffManager, BuffRecipient, BuffStackingScope};
use std::borrow::Cow;
use std::collections::BTreeMap;

pub(crate) const HYPOTHESIS_ID: HypothesisId = HypothesisId::SetsDiabolosV2;
const POWERED_MODIFIER: &str = "diabolos.chaos_res_ignore";

fn eligible_reaction(reaction: &ntesim_data::reaction_values::ReactionResult) -> bool {
    matches!(
        reaction,
        ntesim_data::reaction_values::ReactionResult::Nova
            | ntesim_data::reaction_values::ReactionResult::Scorch
    )
}

pub(crate) fn on_reaction_participation(
    request: &GameScenarioRequest,
    actor_index: usize,
    time_us: u64,
    reaction: &ntesim_data::reaction_values::ReactionResult,
    buffs: &mut Cow<'_, BuffManager>,
    assumptions: &mut Cow<'_, BTreeMap<String, String>>,
) -> Result<bool, String> {
    if !eligible_reaction(reaction) {
        return Ok(false);
    }
    let mut triggered = false;
    for proc in &request.actors[actor_index].gear_procs {
        let GearProcConfig::DiabolosChaosIgnore {
            powered_chaos_res_ignore,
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
                "diabolos.reaction_window",
                "set:Suit1",
                BuffRecipient::SelfActor,
                *duration_us,
                BuffStackingScope::PerSource,
                BTreeMap::from([(
                    POWERED_MODIFIER.into(),
                    ExactFraction::from_ratio(*powered_chaos_res_ignore)?,
                )]),
            ),
            actor_index,
            time_us,
        )?;
        triggered = true;
    }
    Ok(triggered)
}

pub(crate) fn damage_bonus(
    ctx: &DamageContext<'_>,
    packet: &PacketMetadata,
    modifiers: HitModifiers,
) -> Result<HitModifiers, String> {
    if packet.element != Some(DamageElement::Chaos) {
        return Ok(modifiers);
    }
    let ignore = chaos_resistance_ignore(ctx.config, |key| {
        ExactFraction::from_ratio(
            ctx.buff_stats
                .get(key)
                .copied()
                .unwrap_or(crate::formula::Ratio::zero()),
        )
    })?;
    modifiers.add_resistance_reduction(ignore)
}

pub(crate) fn chaos_resistance_ignore(
    config: &crate::simulation::GameActorConfig,
    powered_ignore: impl FnOnce(&str) -> Result<ExactFraction, String>,
) -> Result<ExactFraction, String> {
    let Some(baseline) = config.gear_procs.iter().find_map(|proc| match proc {
        GearProcConfig::DiabolosChaosIgnore {
            chaos_res_ignore, ..
        } => Some(*chaos_res_ignore),
        _ => None,
    }) else {
        return ExactFraction::new(0, 1);
    };
    let powered = powered_ignore(POWERED_MODIFIER)?;
    if powered.is_zero() {
        ExactFraction::from_ratio(baseline)
    } else {
        Ok(powered)
    }
}

pub(crate) fn validate_config(
    proc: &GearProcConfig,
    ctx: &crate::gear::validation::ConfigContext<'_>,
) -> Result<crate::gear::validation::ProcValidation, String> {
    let GearProcConfig::DiabolosChaosIgnore {
        chaos_res_ignore,
        powered_chaos_res_ignore,
        duration_us,
    } = proc
    else {
        return Err("Diabolos validator received the wrong proc kind".into());
    };
    if ctx.actor.set_id.as_deref() != Some("set:Suit1") {
        return Err("Diabolos requires equipped set:Suit1".into());
    }
    for ratio in [chaos_res_ignore, powered_chaos_res_ignore] {
        let value = ExactFraction::from_ratio(*ratio)?;
        if value.is_zero() || value.numerator > value.denominator {
            return Err("Diabolos requires a positive fractional Chaos ignore <= 1".into());
        }
    }
    if *duration_us == 0 {
        return Err("Diabolos requires positive reaction duration".into());
    }
    Ok(crate::gear::validation::ProcValidation {
        kind: "diabolos",
        duration_us: *duration_us,
    })
}
