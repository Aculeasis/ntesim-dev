use super::parameters::PARAMETERS;
use crate::runtime_api::DamageContext;
use crate::simulation::ExactFraction;
use crate::simulation::timer_queue::CastId;

#[derive(Clone, Debug, Default)]
pub(crate) struct State {
    pub(super) gender: crate::simulation::ZeroGender,
    pub(crate) skill_extra_hits: std::collections::BTreeSet<CastId>,
    pub(crate) normal_stage: usize,
    pub(crate) normal_started_us: Option<u64>,
    pub(super) action: Option<super::timing::Action>,
    pub(crate) riposte_ready: bool,
    pub(crate) airborne: bool,
    pub(crate) secondary_pause_command: Option<usize>,
}

/// per the character-owned 1046AwakenEffect.json A3 description.
pub(crate) fn crit_rate_bonus(ctx: &DamageContext<'_>) -> Result<ExactFraction, String> {
    if ctx.config.character_id == "character:1046"
        && ctx.config.awakening.has_effect(3)
        && ctx.ability_id == "GA_Female046_UltraSkill"
        && super::profile::build(ctx.config)
            .burst
            .contains(&ctx.damage_effect_id)
    {
        Ok(PARAMETERS.burst_crit_rate)
    } else {
        ExactFraction::new(0, 1)
    }
}

pub(crate) fn damage_bonus(
    ctx: &DamageContext<'_>,
    mut dmg_bonus: crate::runtime_api::HitModifiers,
) -> Result<crate::runtime_api::HitModifiers, String> {
    if ctx.config.awakening.has_effect(1)
        && super::profile::build(ctx.config)
            .extra
            .contains(&ctx.damage_effect_id)
    {
        return dmg_bonus.add_defense_ignore(PARAMETERS.execution_defense_ignore);
    }
    if ctx.ability_id != "GA_Female046_UltraSkill"
        || !super::profile::build(ctx.config)
            .burst
            .contains(&ctx.damage_effect_id)
    {
        return Ok(dmg_bonus);
    }
    // Anomaly Perception and A4 both modify native DamageUpGeneralBase.
    if super::breakthrough(ctx.config)? >= 4 {
        dmg_bonus = dmg_bonus.add_damage(PARAMETERS.burst_passive_damage)?;
    }
    if ctx.config.awakening.has_effect(4) {
        let base_atk = ctx.config.static_stats.base_atk as u128;
        let add = ExactFraction::new(base_atk, 1)?.mul(PARAMETERS.burst_damage_per_base_atk)?;
        let cap = PARAMETERS.burst_damage_cap;
        let add = if add.numerator * cap.denominator >= cap.numerator * add.denominator {
            cap
        } else {
            add
        };
        dmg_bonus = dmg_bonus.add_damage(add)?;
    }
    Ok(dmg_bonus)
}

impl crate::characters::OwnerState for State {
    fn reset_chain_effects(&mut self) {
        self.riposte_ready = false;
        self.airborne = false;
    }
    fn normal_stage(&self, now: u64) -> Option<usize> {
        Some(super::timing::normal_stage(self, now))
    }
}
