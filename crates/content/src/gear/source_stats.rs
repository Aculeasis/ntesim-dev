//! Packet-independent live stat contributions shared by damage, healing and shields.
use super::GearProcConfig;
use crate::formula::Ratio;
use crate::simulation::state::ActorRuntime;
use crate::simulation::{ExactFraction, GameActorConfig, GameScenarioRequest};
use crate::weapons::forgotten;
use ntesim_core::buffs::dispatch::BuffManager;

pub(crate) fn team_has_three_elements(request: &GameScenarioRequest) -> Result<bool, String> {
    has_three_elements(
        request
            .actors
            .iter()
            .map(|actor| actor.character_id.as_str()),
    )
}

pub(crate) fn has_three_elements<'a>(ids: impl Iterator<Item = &'a str>) -> Result<bool, String> {
    let mut first = None;
    let mut second = None;
    let mut three = false;
    for id in ids {
        let element = ntesim_data::character::definition(id)?.element;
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

/// General damage and critical damage, excluding packet and target conditions.
pub(crate) fn inspection_modifiers(
    config: &GameActorConfig,
    state: &crate::simulation::state::GameSimulatorState,
    slot: usize,
    mut value: crate::runtime_api::HitModifiers,
) -> Result<crate::runtime_api::HitModifiers, String> {
    for proc in &config.gear_procs {
        value = match proc {
            GearProcConfig::DevilsBloodDamage { damage_bonus, .. } => {
                value.add_damage(ExactFraction::from_ratio(*damage_bonus)?)?
            }
            GearProcConfig::DottedHorizon {
                crit_damage_bonus, ..
            } => value.add_crit_damage(ExactFraction::from_ratio(*crit_damage_bonus)?)?,
            GearProcConfig::RoseThorn {
                crit_damage_per_stack,
                ..
            } => value.add_crit_damage(crate::weapons::rose::thorn_crit_damage(
                &state.buffs,
                slot,
                state.mode_clock.relative_us(),
                *crit_damage_per_stack,
            )?)?,
            _ => continue,
        };
    }
    Ok(value)
}

fn observe_target_damage(
    ctx: &mut crate::runtime_api::inspection::EffectInspection<'_>,
    proc: &GearProcConfig,
) -> Result<(), String> {
    use crate::runtime_api::inspection::buff_deadline;
    use crate::simulation::GameTargetReason as Reason;
    for (index, target) in ctx.state.targets.iter().enumerate() {
        if target.hp_current == 0 {
            continue;
        }
        let (reason, bonus, deadline) = match proc {
            GearProcConfig::JiaojuanBreak {
                broken_damage_bonus,
                ..
            }
            | GearProcConfig::WhaleAtk {
                broken_damage_bonus,
                ..
            } => {
                let Some(broken) = ctx.state.buffs.target_instances(index).find(|buff| {
                    buff.semantic_tags
                        .contains(crate::weapons::whale::BROKEN_STATUS_TAG)
                }) else {
                    continue;
                };
                (Reason::Broken, broken_damage_bonus, buff_deadline(broken))
            }
            GearProcConfig::BoxingCandyDamage {
                damage_bonus,
                low_hp_damage_bonus,
            } => {
                if crate::weapons::boxing_candy::below_half(target) {
                    (Reason::BelowHalfHp, low_hp_damage_bonus, None)
                } else {
                    (Reason::AtLeastHalfHp, damage_bonus, None)
                }
            }
            GearProcConfig::PoliceRatBoss {
                boss_damage_bonus, ..
            } if target.is_boss => (Reason::Boss, boss_damage_bonus, None),
            _ => continue,
        };
        ctx.against(
            &ctx.config.weapon_id,
            index,
            reason,
            ("damage_bonus", ExactFraction::from_ratio(*bonus)?),
            deadline,
            None,
        )?;
    }
    Ok(())
}

pub(crate) fn observe_effects(
    ctx: &mut crate::runtime_api::inspection::EffectInspection<'_>,
    weapon_element_bonus: Option<ExactFraction>,
) -> Result<(), String> {
    use ntesim_core::buffs::dispatch::BuffRecipient::SelfActor;
    use ntesim_core::kernel::timing::ClockDomain;
    let config = ctx.config;
    // Arc damage is driven by the link itself, independently of the Break passive.
    let arc = &ctx.actor.equipment.black_book;
    if let Some(index) = arc.designated_target
        && ctx.state.current_time_us < arc.arc_active_until_us
        && ctx
            .state
            .targets
            .get(index)
            .is_some_and(|target| target.hp_current > 0)
    {
        ctx.against(
            &config.weapon_id,
            index,
            crate::simulation::GameTargetReason::Linked,
            (
                "damage_bonus:CHAOS",
                ExactFraction::from_ratio(arc.chaos_damage_bonus)?,
            ),
            Some(ctx.clock_deadline(ClockDomain::ObjectLifetime, arc.arc_active_until_us)?),
            None,
        )?;
    }
    if config.gear_procs.is_empty() {
        return Ok(());
    }
    let three_elements = ctx.state.team_has_three_elements()?;
    let atk = atk_percent(
        config,
        ctx.actor,
        &ctx.state.buffs,
        ctx.slot,
        ctx.state.current_time_us,
        three_elements,
    )?;
    let defense = def_percent(config, three_elements)?.add(forgotten::def_percent(
        &config.gear_procs,
        ctx.actor,
        &ctx.state.buffs,
        ctx.slot,
    )?)?;
    let mut crit_damage = ExactFraction::default();
    let mut element = weapon_element_bonus.unwrap_or_default();
    let mut deadline = None;
    for proc in &config.gear_procs {
        match proc {
            GearProcConfig::TigerTallyAtk { .. } => {
                crate::weapons::tiger_tally::observe_effects(ctx)?
            }
            GearProcConfig::KiteAtk { lakshana_bonus, .. } => {
                crate::weapons::kite::observe_effects(ctx, *lakshana_bonus)?;
            }
            GearProcConfig::JiaojuanBreak { .. }
            | GearProcConfig::WhaleAtk { .. }
            | GearProcConfig::BoxingCandyDamage { .. }
            | GearProcConfig::PoliceRatBoss { .. } => {
                observe_target_damage(ctx, proc)?;
            }
            GearProcConfig::DottedHorizon {
                crit_damage_bonus, ..
            } => {
                crit_damage = ExactFraction::from_ratio(*crit_damage_bonus)?;
            }
            GearProcConfig::SnowmanShieldAtk { .. } => {
                deadline = ctx
                    .actor
                    .shields
                    .iter()
                    .filter(|shield| shield.remaining_hp > 0)
                    .map(|shield| shield.expires_at_us)
                    .max()
                    .map(|until| (ClockDomain::World, until));
            }
            GearProcConfig::DiabolosChaosIgnore {
                chaos_res_ignore, ..
            } => {
                // Retain the base value so Replay can restore it when the managed
                // replacement expires between recorded frames.
                ctx.add(
                    "diabolos.4_piece",
                    SelfActor,
                    &[(
                        crate::sets::diabolos::CHAOS_RES_IGNORE,
                        ExactFraction::from_ratio(*chaos_res_ignore)?,
                    )],
                    None,
                )?;
            }
            GearProcConfig::StreetBoxerCrit {
                baseline_in_stats: false,
                crit_rate_bonus,
                ..
            } => {
                ctx.add(
                    "street_boxer",
                    SelfActor,
                    &[(
                        "crit_rate_bonus",
                        ExactFraction::from_ratio(*crit_rate_bonus)?,
                    )],
                    None,
                )?;
            }
            GearProcConfig::DevilsBloodDamage {
                damage_bonus,
                affected_bonus,
            } => {
                ctx.add(
                    "devils_blood_curse.4_piece",
                    SelfActor,
                    &[("damage_bonus", ExactFraction::from_ratio(*damage_bonus)?)],
                    None,
                )?;
                crate::sets::devils_blood::observe_effects(ctx, *affected_bonus)?;
            }
            GearProcConfig::RoseThorn {
                crit_damage_per_stack,
                ..
            } => {
                crate::weapons::rose::observe_effects(ctx, *crit_damage_per_stack)?;
            }
            // These elemental bonuses already have individual rows for their stacks.
            GearProcConfig::FarSideMoon { .. } => element = ExactFraction::default(),
            GearProcConfig::BitGame {
                on_field_psyche_base,
                on_field_psyche_per_stack,
                ..
            } => {
                element = ExactFraction::default();
                crate::weapons::bit_game::observe_effects(
                    ctx,
                    *on_field_psyche_base,
                    *on_field_psyche_per_stack,
                )?;
            }
            _ => {}
        }
    }
    use ntesim_data::character::Element;
    let channel = match ctx.actor.element {
        Ok(Element::Cosmos) => "damage_bonus:COSMOS",
        Ok(Element::Nature) => "damage_bonus:NATURE",
        Ok(Element::Lakshana) => "damage_bonus:LAKSHANA",
        Ok(Element::Psyche) => "damage_bonus:PSYCHE",
        Ok(Element::Chaos) => "damage_bonus:CHAOS",
        Ok(Element::Incantation) => "damage_bonus:INCANTATION",
        Err(_) => "damage_bonus",
    };
    ctx.add(
        &config.weapon_id,
        SelfActor,
        &[
            ("atk_percent", atk),
            ("def_percent", defense),
            (
                "crit_rate_bonus",
                super::dispatch::weapon_crit_rate_bonus(config)?,
            ),
            ("crit_damage_bonus", crit_damage),
            (channel, element),
        ],
        deadline,
    )
}

/// Weapon bonuses shared by every packet of the wearer's own element.
/// Target checks and bonuses restricted to specific attack types stay on hits.
pub(crate) fn inspection_element_bonus(
    config: &GameActorConfig,
    state: &crate::simulation::state::GameSimulatorState,
    slot: usize,
    buffs: &impl crate::runtime_api::BuffStatsView,
) -> Result<Option<ExactFraction>, String> {
    use crate::weapons::{bit_game, far_side_moon, mamen};
    use GearProcConfig as Proc;
    use ntesim_data::character::Element;

    let Ok(element) = state.actors[slot].element else {
        return Ok(None);
    };
    for proc in &config.gear_procs {
        let bonus = match (element, proc) {
            (Element::Nature, Proc::ButterflyDamage { anima_bonus, .. }) => {
                ExactFraction::from_ratio(*anima_bonus)?
            }
            (
                Element::Lakshana,
                Proc::GoldWool { lakshana_bonus, .. } | Proc::RagingFlames { lakshana_bonus, .. },
            ) => ExactFraction::from_ratio(*lakshana_bonus)?,
            (Element::Lakshana, Proc::FarSideMoon { .. }) => {
                let Some(rate) = buffs.get(far_side_moon::LAKSHANA_DAMAGE) else {
                    continue;
                };
                ExactFraction::from_ratio(*rate)?
            }
            (
                Element::Psyche,
                Proc::LonePawn { psyche_bonus, .. }
                | Proc::Moon { psyche_bonus, .. }
                | Proc::Twinbirds { psyche_bonus, .. },
            ) => ExactFraction::from_ratio(*psyche_bonus)?,
            (
                Element::Psyche,
                Proc::BitGame {
                    on_field_psyche_base,
                    on_field_psyche_per_stack,
                    ..
                },
            ) if bit_game::psyche_active(&state.actors[slot], state.active_actor_index == slot) => {
                bit_game::on_field_bonus(
                    &state.buffs,
                    slot,
                    *on_field_psyche_base,
                    *on_field_psyche_per_stack,
                )?
            }
            // An omitted Fons balance is diagnosed only when damage reaches the passive.
            (
                Element::Cosmos,
                Proc::MamenFons {
                    fons: Some(fons),
                    fons_per_stack,
                    max_stacks,
                    cosmos_bonus_per_stack,
                },
            ) => mamen::cosmos_bonus(*fons, *fons_per_stack, *max_stacks, *cosmos_bonus_per_stack)?,
            _ => continue,
        };
        return Ok((!bonus.is_zero()).then_some(bonus));
    }
    Ok(None)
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
        .prepared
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
            AtkContribution::AtLeastHalfHp(ratio) => (
                ratio,
                forgotten::compare_hp_to_half(actor, buffs, actor_index)?.is_ge(),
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
    AtLeastHalfHp(Ratio),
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
                Some(AtkContribution::AtLeastHalfHp(*atk_bonus))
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

impl crate::runtime_api::CallbackContext<'_> {
    pub(crate) fn live_shield_bonus(&self, source_actor: usize) -> Result<ExactFraction, String> {
        let living_sources = self
            .state
            .actors
            .iter()
            .enumerate()
            .filter_map(|(index, actor)| (actor.hp > 0).then_some(index))
            .collect::<std::collections::BTreeSet<_>>();
        let modifiers = self
            .state
            .buffs
            .get_stat_modifiers_for_actor_with_living_sources(
                source_actor,
                self.state.active_actor_index,
                self.state.mode_clock.relative_us(),
                &living_sources,
            )
            .map_err(|error| format!("shield modifier query failed: {error:?}"))?;
        let bonus = modifiers
            .get("shield_bonus")
            .copied()
            .map(ExactFraction::from_ratio)
            .transpose()?;
        Ok(bonus.unwrap_or(ExactFraction {
            numerator: 0,
            denominator: 1,
        }))
    }

    pub(crate) fn outgoing_shield_bonus(
        &self,
        source_actor: usize,
        recipient_actor: usize,
    ) -> Result<ExactFraction, String> {
        let source = self
            .state
            .actors
            .get(source_actor)
            .ok_or("shield granter actor is out of bounds")?;
        let max_hp = crate::simulation::state::effective_hp_max(
            &self.state.buffs,
            source.hp_max_base,
            &source.hp_max_static_bonus,
            source_actor,
            source.hp_max,
        )?;
        let gear_bonus = crate::weapons::yuren::grant_time_shield_bonus(
            self.request
                .actors
                .get(source_actor)
                .ok_or("shield granter config is out of bounds")?,
            source.hp,
            max_hp,
            source_actor,
            recipient_actor,
        )?;
        let static_bonus =
            ExactFraction::from_ratio(self.request.actors[source_actor].static_stats.shield_bonus)?;
        static_bonus
            .add(self.live_shield_bonus(source_actor)?)?
            .add(gear_bonus)
    }
}

pub(crate) fn reaction_reduction(
    base: ExactFraction,
    element: &str,
    config: &GameActorConfig,
    modifier: impl FnOnce(&str) -> Result<ExactFraction, String>,
) -> Result<ExactFraction, String> {
    if element == "CHAOS" {
        base.add(crate::sets::diabolos::chaos_resistance_ignore(
            config, modifier,
        )?)
    } else {
        Ok(base)
    }
}
