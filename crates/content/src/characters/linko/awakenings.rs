use super::parameters::PARAMETERS;
use crate::runtime_api::{DamageContext, HexedModifiers, HitModifiers, RecipientContext};
use crate::simulation::ExactFraction;
use ntesim_core::kernel::state::ExactPool;
use std::collections::BTreeMap;

pub(crate) const WEAKNESS_RADAR: HexedModifiers = HexedModifiers {
    base_multiplier: ExactFraction {
        numerator: 13,
        denominator: 10,
    },
    followup_damage_bonus: ExactFraction {
        numerator: 1,
        denominator: 10,
    },
};

pub(super) fn passive_unlocked(config: &crate::simulation::GameActorConfig, stage: u32) -> bool {
    ntesim_data::skill_levels::breakthrough(
        &config.character_id,
        config.character_level,
        config.character_max_level,
    )
    .is_ok_and(|actual| actual >= stage)
}

#[derive(Clone, Debug)]
struct Modulation(ExactPool);

impl Default for Modulation {
    fn default() -> Self {
        let capacity = ExactFraction::new(100, 1).unwrap();
        let empty = ExactFraction::new(0, 1).unwrap();
        Self(ExactPool::new(capacity, empty).unwrap())
    }
}

#[derive(Clone, Debug, Default)]
pub(crate) struct State {
    pub(crate) normal_stage: usize,
    pub(crate) riposte_ready: bool,
    pub(crate) airborne: bool,
    pub(crate) normal_started_us: Option<u64>,
    pub(super) action: Option<super::timing::Action>,
    pub(crate) pet_active: bool,
    pub(crate) pulse_generation: u64,
    pub(crate) pulse_trigger: Option<usize>,
    pub(crate) mark: Option<(usize, u64)>,
    modulation: Modulation,
    pub(super) modulation_contact: Option<(usize, u64)>,
    pub(super) pulse_ready_us: u64,
    pub(crate) oversync_until_us: Option<u64>,
    pub(crate) field_talent: usize,
    pub(crate) skill_sync_command: Option<usize>,
    pub(crate) skill_partner: Option<usize>,
    pub(super) skill_sync_damage: Option<ExactFraction>,
    pub(crate) charged_partner: Option<(usize, usize)>,
    pub(crate) last_field_support: BTreeMap<usize, (Option<usize>, Option<usize>)>,
}

impl State {
    pub(crate) fn modulation(&self) -> ExactFraction {
        self.modulation.0.current()
    }

    pub(super) fn gain_modulation(&mut self, amount: ExactFraction) -> Result<(), String> {
        self.modulation.0.grant(amount)?;
        Ok(())
    }

    pub(super) fn spend_modulation(&mut self) -> Result<ExactFraction, String> {
        self.modulation.0.spend_up_to(ExactFraction::new(100, 1)?)
    }
}

pub(crate) fn general_modifiers(
    config: &crate::simulation::GameActorConfig,
    mut value: crate::runtime_api::HitModifiers,
) -> Result<crate::runtime_api::HitModifiers, String> {
    if config.awakening.has_resonance_3() {
        value = value.add_atk_percent(PARAMETERS.resonance_atk_percent)?;
    }
    Ok(value)
}

pub(crate) fn observe_effects(
    ctx: &mut crate::runtime_api::inspection::EffectInspection<'_>,
) -> Result<(), String> {
    let value = general_modifiers(ctx.config, HitModifiers::new(ExactFraction::new(0, 1)?)?)?;
    ctx.add(
        "linko.r3",
        ntesim_core::buffs::dispatch::BuffRecipient::SelfActor,
        &[("atk_percent", value.atk_percent)],
        None,
    )
}

pub(crate) fn damage_bonus(
    ctx: &DamageContext<'_>,
    mut value: HitModifiers,
) -> Result<HitModifiers, String> {
    let owner = ctx.actor.character.linko()?;
    if matches!(
        ctx.damage_effect_id,
        super::skill::FINISHER | super::skill::FINISHER_A2
    ) {
        value = value.add_damage(ExactFraction::new(
            4 * ctx.debuff_count().min(5) as u128,
            100,
        )?)?;
    }
    if super::synced::is_strike(ctx.damage_effect_id)
        && owner.skill_sync_command == Some(ctx.command_index)
    {
        value = value.add_damage(owner.skill_sync_damage.ok_or("Linko Skill bonus missing")?)?;
    }
    general_modifiers(ctx.config, value)
}

pub(crate) fn recipient_modifiers(
    ctx: &RecipientContext<'_>,
    value: &mut HitModifiers,
) -> Result<(), String> {
    if ctx.source_config.awakening.has_effect(6)
        && ctx
            .packet
            .is_some_and(|packet| packet.semantic_tags.contains(super::skill::SYNC_TAG))
    {
        value.crit_rate_bonus = value.crit_rate_bonus.add(PARAMETERS.a6_skill_crit_rate)?;
    }
    Ok(())
}

impl crate::characters::OwnerState for State {
    fn reset_chain_effects(&mut self) {
        self.airborne = false;
        self.riposte_ready = false;
    }
    fn exact_resource(&self) -> Option<(&'static str, &ntesim_core::kernel::state::ExactPool)> {
        Some(("linko.modulation", &self.modulation.0))
    }
}
