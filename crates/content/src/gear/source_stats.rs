//! Packet-independent live stat contributions shared by damage, healing and shields.
use super::GearProcConfig;
use crate::formula::Ratio;
use crate::simulation::state::ActorRuntime;
use crate::simulation::{ExactFraction, GameActorConfig, GameScenarioRequest};
use crate::weapons::forgotten;
use ntesim_core::buffs::dispatch::BuffManager;

pub(crate) fn team_has_three_elements(request: &GameScenarioRequest) -> Result<bool, String> {
    let mut first = None;
    let mut second = None;
    let mut three = false;
    for actor in &request.actors {
        let element = crate::registry::character_descriptor_by_id(&actor.character_id)?
            .element
            .as_str();
        if first == Some(element) || second == Some(element) {
            continue;
        }
        if first.is_none() {
            first = Some(element);
        } else if second.is_none() {
            second = Some(element);
        } else {
            three = true;
        }
    }
    Ok(three)
}

pub(crate) fn def_percent(
    config: &GameActorConfig,
    three_elements: bool,
) -> Result<ExactFraction, String> {
    let mut total = ExactFraction::new(0, 1)?;
    if three_elements {
        for proc in &config.gear_procs {
            if let GearProcConfig::KoinoboriStats { def_bonus, .. } = proc {
                total = total.add(ExactFraction::from_ratio(*def_bonus)?)?;
            }
        }
    }
    Ok(total)
}

pub(crate) fn atk_percent(
    config: &GameActorConfig,
    actor: &ActorRuntime,
    buffs: &BuffManager,
    actor_index: usize,
    time_us: u64,
    three_elements: bool,
) -> Result<ExactFraction, String> {
    if config.gear_procs.is_empty() {
        return ExactFraction::new(0, 1);
    }
    let projected = actor
        .equipment
        .atk_percent_projection
        .get_or_init(|| AtkPercent::prepare(config, three_elements));
    let bonuses = match projected {
        AtkPercent::Fixed(total) => return total.clone(),
        AtkPercent::Conditional(bonuses) => bonuses,
    };
    let mut total = ExactFraction::new(0, 1)?;
    for bonus in bonuses.iter().copied() {
        let (ratio, applies) = match bonus {
            AtkContribution::Fixed(ratio) => (ratio, true),
            AtkContribution::AboveHalfHp(ratio) => (
                ratio,
                forgotten::compare_hp_to_half(actor, buffs, actor_index)?.is_gt(),
            ),
            AtkContribution::Shielded(ratio) => (
                ratio,
                actor.hp > 0
                    && actor
                        .shields
                        .iter()
                        .any(|shield| shield.remaining_hp > 0 && shield.expires_at_us > time_us),
            ),
        };
        if applies {
            total = total.add(ExactFraction::from_ratio(ratio)?)?;
        }
    }
    Ok(total)
}

#[derive(Clone, Debug)]
pub(super) enum AtkPercent {
    Fixed(Result<ExactFraction, String>),
    Conditional(std::sync::Arc<[AtkContribution]>),
}

#[derive(Clone, Copy, Debug)]
pub(super) enum AtkContribution {
    Fixed(Ratio),
    AboveHalfHp(Ratio),
    Shielded(Ratio),
}

impl AtkPercent {
    fn prepare(config: &GameActorConfig, three_elements: bool) -> Self {
        let mut bonuses = config.gear_procs.iter().filter_map(|proc| match proc {
            GearProcConfig::WrongGate { atk_bonus, .. }
            | GearProcConfig::GoldRecord { atk_bonus, .. }
            | GearProcConfig::LunarPhase { atk_bonus, .. }
            | GearProcConfig::MarchingBeyondTime { atk_bonus, .. }
            | GearProcConfig::PoliceRatBoss { atk_bonus, .. }
            | GearProcConfig::RoseThorn { atk_bonus, .. }
            | GearProcConfig::RishiAtk { atk_bonus, .. }
            | GearProcConfig::TigerTallyAtk { atk_bonus, .. }
            | GearProcConfig::WhaleAtk { atk_bonus, .. }
            | GearProcConfig::EchoesOnHold { atk_bonus, .. }
            | GearProcConfig::DottedHorizon { atk_bonus, .. } => {
                Some(AtkContribution::Fixed(*atk_bonus))
            }
            GearProcConfig::ForgottenHpStats { atk_bonus, .. } => {
                Some(AtkContribution::AboveHalfHp(*atk_bonus))
            }
            GearProcConfig::KoinoboriStats { atk_bonus, .. } if three_elements => {
                Some(AtkContribution::Fixed(*atk_bonus))
            }
            GearProcConfig::SnowmanShieldAtk { atk_bonus } => {
                Some(AtkContribution::Shielded(*atk_bonus))
            }
            _ => None,
        });
        if bonuses
            .clone()
            .any(|bonus| !matches!(bonus, AtkContribution::Fixed(_)))
        {
            return Self::Conditional(bonuses.collect());
        }
        Self::Fixed(ExactFraction::new(0, 1).and_then(|zero| {
            bonuses.try_fold(zero, |total, bonus| {
                let AtkContribution::Fixed(ratio) = bonus else {
                    unreachable!("conditional bonuses were retained above");
                };
                total.add(ExactFraction::from_ratio(ratio)?)
            })
        }))
    }
}
