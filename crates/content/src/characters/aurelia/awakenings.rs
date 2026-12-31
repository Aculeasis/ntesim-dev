use super::parameters::PARAMETERS;
use crate::runtime_api::DamageContext;
use crate::simulation::ExactFraction;

#[derive(Clone, Debug, Default)]
pub(crate) struct State {
    pub(crate) cadenza_until_us: u64,
    pub(crate) normal_stage: usize,
    pub(crate) normal_started_us: Option<u64>,
    pub(crate) riposte_ready: bool,
    pub(crate) riposte_normal_window: Option<std::ops::Range<u64>>,
    pub(crate) crescendo_stacks: u32,
    pub(crate) crescendo_expires_at_us: u64,
    pub(crate) crescendo_extended_once: bool,
    pub(crate) staccato_command: Option<usize>,
    pub(crate) staccato_entered_us: u64,
}

impl State {
    pub(crate) fn legato_stage(&self, now_us: u64) -> usize {
        if self
            .riposte_normal_window
            .as_ref()
            .is_some_and(|window| window.contains(&now_us))
        {
            return 2;
        }
        crate::characters::normal::after_gap(self.normal_stage, self.normal_started_us, now_us)
    }

    pub(crate) fn is_in_staccato(&self, time_us: u64) -> bool {
        self.staccato_command.is_some()
            && time_us < self.staccato_entered_us.saturating_add(2_000_000)
    }
}

pub(crate) fn damage_bonus(
    ctx: &DamageContext<'_>,
    mut dmg_bonus: crate::runtime_api::HitModifiers,
) -> Result<crate::runtime_api::HitModifiers, String> {
    let actor_config = ctx.config;

    if actor_config.character_id != "character:1070" {
        return Ok(dmg_bonus);
    }

    let has_cadenza = matches!(
        &ctx.actor.character,
        crate::characters::RuntimeState::Aurelia(state) if state.cadenza_until_us > ctx.time_us
    );

    let is_ultra = ctx
        .action_metadata
        .categories
        .contains(&crate::simulation::metadata::ActionCategory::UltraSkill);

    // per 1070AwakenEffect.json / DT_MitsukiEffectFigure.json Mitsuki_Star3_DmgUp = 0.20
    if actor_config.awakening.has_effect(3) && has_cadenza && is_ultra {
        dmg_bonus = dmg_bonus.add_damage(PARAMETERS.a3_burst_damage_bonus)?;
    }

    Ok(dmg_bonus)
}

/// per 1070AwakenEffect.json / DT_MitsukiEffectFigure.json Mitsuki_Star1_CritUp = 0.15, Mitsuki_Star5_CritUp = 0.15.
pub(crate) fn crit_rate_bonus(
    ctx: &crate::runtime_api::CriticalContext<'_>,
) -> Result<ExactFraction, String> {
    if ctx.config.character_id != "character:1070" {
        return ExactFraction::new(0, 1);
    }

    let mut bonus = ExactFraction::new(0, 1)?;

    let has_cadenza = matches!(
        &ctx.actor.character,
        crate::characters::RuntimeState::Aurelia(state) if state.cadenza_until_us > ctx.time_us
    );

    if ctx.config.awakening.has_effect(1) && has_cadenza {
        bonus = bonus.add(PARAMETERS.awakening_crit_rate_bonus)?;
    }

    let is_ultra = ctx.packet.is_some_and(|packet| {
        packet
            .action_metadata
            .categories
            .contains(&crate::simulation::metadata::ActionCategory::UltraSkill)
    });
    if ctx.config.awakening.has_effect(5) && is_ultra {
        bonus = bonus.add(PARAMETERS.awakening_crit_rate_bonus)?;
    }

    Ok(bonus)
}

pub(crate) fn observe_effects(
    ctx: &mut crate::runtime_api::inspection::EffectInspection<'_>,
) -> Result<(), String> {
    let state = ctx.actor.character.aurelia()?;
    ctx.add(
        "aurelia.a1_cadenza",
        ntesim_core::buffs::dispatch::BuffRecipient::SelfActor,
        &[("crit_rate_bonus", crit_rate_bonus(&ctx.critical())?)],
        Some((
            ntesim_core::kernel::timing::ClockDomain::World,
            state.cadenza_until_us,
        )),
    )
}

impl crate::characters::OwnerState for State {
    fn reset_chain_effects(&mut self) {
        self.riposte_ready = false;
        self.riposte_normal_window = None;
    }
    fn normal_stage(&self, now: u64) -> Option<usize> {
        Some(self.legato_stage(now))
    }

    fn advance_skill_marker(
        &mut self,
        skill: crate::characters::redirect_swap::ContinuingSkill<'_>,
    ) {
        skill.advance_marker("GA_Mitsuki_Skill", super::timing::COOLDOWN);
    }

    fn pause_owner_timers(
        &mut self,
        from: u64,
        delta: u64,
        world: bool,
        _object: bool,
    ) -> Result<(), String> {
        use crate::simulation::timer_state::future;

        if world {
            future(&mut self.cadenza_until_us, from, delta)?;
        }
        if world {
            future(&mut self.crescendo_expires_at_us, from, delta)?;
        }
        Ok(())
    }

    fn pause_owner_action(
        &mut self,
        _owner: usize,
        start: u64,
        duration: u64,
    ) -> Result<(), String> {
        use crate::simulation::timer_state::future;

        if let Some(window) = &mut self.riposte_normal_window {
            future(&mut window.start, start, duration)?;
            future(&mut window.end, start, duration)?;
        }
        Ok(())
    }
}
