use super::parameters::PARAMETERS;
use super::timepiece::Timepiece;
use crate::runtime_api::{DamageContext, DamageSourceContext};
use crate::runtime_api::{HitModifiers, RecipientContext};
use crate::simulation::ExactFraction;

#[derive(Clone, Debug, Default)]
pub(crate) struct State {
    pub(crate) timepiece: Timepiece,
    pub(crate) normal_stage: usize,
    pub(crate) normal_started_us: Option<u64>,
    pub(crate) jump_gate: Option<super::timing::JumpGate>,
}

fn mode_records(actor: &crate::simulation::state::ActorRuntime, now_us: u64) -> Option<u32> {
    match &actor.character {
        crate::characters::RuntimeState::Hotori(state) => {
            let timepiece = &state.timepiece;
            if !timepiece.mode_active(now_us) {
                return None;
            }
            Some(timepiece.mode.as_ref().map_or(0, |mode| mode.records_n))
        }
        _ => None,
    }
}

pub(crate) fn general_modifiers(
    config: &crate::simulation::GameActorConfig,
    actor: &crate::simulation::state::ActorRuntime,
    now: u64,
    mut value: crate::runtime_api::HitModifiers,
) -> Result<crate::runtime_api::HitModifiers, String> {
    let Some(records_n) = mode_records(actor, now) else {
        return Ok(value);
    };

    // per 1052AwakenEffect.json / DT_JinEffectFigure.json Jin_lv1_Damup = 0.12
    if config.awakening.has_effect(1) && records_n > 0 {
        let a1_bonus = PARAMETERS
            .a1_damage_per_recorded_skill
            .mul(ExactFraction::new(records_n as u128, 1)?)?;
        value = value.add_damage(a1_bonus)?;
    }

    // per 1052AwakenEffect.json / DT_JinEffectFigure.json Jin_lv2_TimeDamUp = 0.20
    if config.awakening.has_effect(2) {
        value = value.add_damage(PARAMETERS.a2_time_stop_damage_bonus)?;
    }

    Ok(value)
}

pub(crate) fn damage_bonus(
    ctx: &DamageContext<'_>,
    dmg_bonus: crate::runtime_api::HitModifiers,
) -> Result<crate::runtime_api::HitModifiers, String> {
    let actor_config = ctx.config;

    if actor_config.character_id != "character:1052" {
        return Ok(dmg_bonus);
    }

    general_modifiers(ctx.config, ctx.actor, ctx.time_us, dmg_bonus)
}

/// per 1052AwakenEffect.json / DT_JinEffectFigure.json Jin_lv6_TimeDef = 0.30.
pub(crate) fn defense_ignore(ctx: &DamageSourceContext<'_>) -> Result<ExactFraction, String> {
    if ctx.config.character_id != "character:1052" {
        return ExactFraction::new(0, 1);
    }

    Ok(if mode_records(ctx.actor, ctx.time_us).is_some() {
        time_stop_defense_ignore(ctx.config)
    } else {
        ExactFraction::default()
    })
}

fn time_stop_defense_ignore(config: &crate::simulation::GameActorConfig) -> ExactFraction {
    if config.awakening.has_effect(6) {
        PARAMETERS.a6_time_stop_defense_ignore
    } else {
        ExactFraction::default()
    }
}

pub(crate) fn recipient_modifiers(
    ctx: &RecipientContext<'_>,
    value: &mut HitModifiers,
) -> Result<(), String> {
    // Individual node Effect5: DT_JinEffectFigure.json Jin_lv5_SingleDamUp = 0.15.
    if ctx.source_config.awakening.has_effect(5) && ctx.target_count == 1 {
        value.damage_bonus = value
            .damage_bonus
            .add(PARAMETERS.a5_single_target_damage_bonus)?;
    }
    // Milestone resonance_6 (Jin_lvExtra_AtkUp): activates at 6 total awakenings,
    // granting 0.30 of each recipient's own base ATK to the team.
    if ctx.source_config.awakening.has_resonance_6() {
        value.atk_percent = value
            .atk_percent
            .add(PARAMETERS.resonance_team_atk_percent)?;
    }
    Ok(())
}

pub(crate) fn observe_effects(
    ctx: &mut crate::runtime_api::inspection::EffectInspection<'_>,
) -> Result<(), String> {
    use ntesim_core::buffs::dispatch::BuffRecipient::TeamAll;
    if let crate::characters::RuntimeState::Hotori(state) = &ctx.actor.character
        && let Some(mode) = &state.timepiece.mode
        && state.timepiece.mode_active(ctx.state.current_time_us)
    {
        let value = general_modifiers(
            ctx.config,
            ctx.actor,
            ctx.state.current_time_us,
            HitModifiers::new(ExactFraction::default())?,
        )?;
        let ignore = time_stop_defense_ignore(ctx.config);
        ctx.add(
            "hotori.time_stop",
            ntesim_core::buffs::dispatch::BuffRecipient::SelfActor,
            &[
                ("damage_bonus", value.damage_bonus),
                ("defense_ignore", ignore),
            ],
            Some((
                ntesim_core::kernel::timing::ClockDomain::Absolute,
                mode.end_us,
            )),
        )?;
    }
    let value = ctx.team_modifiers()?;
    ctx.add(
        "hotori.a5_single_target",
        TeamAll,
        &[("damage_bonus", value.damage_bonus)],
        None,
    )?;
    ctx.add(
        "hotori.r6",
        TeamAll,
        &[("atk_percent", value.atk_percent)],
        None,
    )
}

impl crate::characters::OwnerState for State {
    fn normal_stage(&self, now: u64) -> Option<usize> {
        if self.timepiece.mode_active(now) {
            Some(super::katana::next_stage(self.timepiece.katana_count).unwrap_or(0))
        } else {
            None
        }
    }
    fn fractional_resources(
        &self,
        now_us: u64,
        out: &mut crate::characters::FractionalSummaries,
    ) -> Result<(), String> {
        crate::characters::state::write_exact_resource(
            out,
            "hotori.timepiece",
            self.timepiece.summary(now_us)?,
        );
        Ok(())
    }
    fn keeps_buds_running(&self, now: u64) -> bool {
        self.timepiece.breakthrough >= 2 && self.timepiece.mode_active(now)
    }

    fn energy(&self) -> Option<&dyn crate::runtime_api::OwnerEnergy> {
        Some(&self.timepiece)
    }
    fn suppresses_charge(&self, now: u64) -> bool {
        self.timepiece.mode_active(now)
    }

    fn pause_special_mode(
        &mut self,
        owner: usize,
        from: u64,
        end: u64,
        clock: &ntesim_core::kernel::timing::RuntimeModeClock,
    ) -> Result<(), String> {
        self.timepiece.pause_world(owner, from, end, clock)
    }
}
