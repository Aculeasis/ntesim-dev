use super::parameters::PARAMETERS;
use crate::runtime_api::DamageContext;
use crate::simulation::ExactFraction;

#[derive(Clone, Debug, Default)]
pub(crate) struct State {
    pub(crate) clock: super::clock::Clock,
    pub(crate) riposte_ready: bool,
    pub(crate) authority_until_us: u64,
    pub(crate) authority_started_us: u64,
    pub(crate) authority_recast_unlock_us: u64,
    pub(crate) authority_command: Option<usize>,
    pub(crate) fair_duel_unlocked: bool,
    pub(crate) blossom_enhancement_unlocked: bool,
    pub(crate) out_of_combat: bool,
    pub(crate) fair_duel_ready_us: u64,
    pub(crate) underboss_until_us: u64,
    pub(crate) underboss_coordinate: Option<u32>,
    pub(crate) underboss_generation: u64,
    pub(crate) a1_ready_us: u64,
    pub(crate) a3_ready_us: u64,
    pub(crate) normal_stage: usize,
    pub(crate) normal_started_us: Option<u64>,
    pub(crate) heavy_resume: Option<usize>,
}

pub(crate) fn general_modifiers(
    config: &crate::simulation::GameActorConfig,
    mut value: crate::runtime_api::HitModifiers,
) -> Result<crate::runtime_api::HitModifiers, String> {
    // per 1010AwakenEffect.json / DT_NanallyEffectFigure.json Nanally_LvExtraFarTarget = 0.15
    if config.awakening.has_resonance_6() {
        value = value.add_damage(PARAMETERS.resonance_damage_bonus)?;
    }

    Ok(value)
}

pub(crate) fn damage_bonus(
    ctx: &DamageContext<'_>,
    mut dmg_bonus: crate::runtime_api::HitModifiers,
) -> Result<crate::runtime_api::HitModifiers, String> {
    let actor_config = ctx.config;

    if actor_config.character_id != "character:1010" {
        return Ok(dmg_bonus);
    }

    // Effect4 names Underboss, not the initiating Burst's direct Q packets.
    if actor_config.awakening.has_effect(4)
        && super::underboss::is_coordinated_packet(ctx.damage_effect_id)
    {
        dmg_bonus = dmg_bonus.add_damage(PARAMETERS.a4_underboss_damage_bonus)?;
    }

    general_modifiers(ctx.config, dmg_bonus)
}

/// per DT_NanallyEffectFigure.json Nanally_CritDamageUp = 0.30.
pub(crate) fn crit_bonus(
    ctx: &crate::runtime_api::CriticalContext<'_>,
) -> Result<ExactFraction, String> {
    if ctx.config.character_id != "character:1010" {
        return ExactFraction::new(0, 1);
    }

    if matches!(
        &ctx.actor.character,
        crate::characters::RuntimeState::Nanally(state) if state.authority_until_us > ctx.time_us
    ) {
        Ok(PARAMETERS.authority_crit_damage)
    } else {
        ExactFraction::new(0, 1)
    }
}

pub(crate) fn observe_effects(
    ctx: &mut crate::runtime_api::inspection::EffectInspection<'_>,
) -> Result<(), String> {
    use ntesim_core::{buffs::dispatch::BuffRecipient::SelfActor, kernel::timing::ClockDomain};
    let state = ctx.actor.character.nanally()?;
    ctx.add(
        "nanally.authority",
        SelfActor,
        &[("crit_damage_bonus", crit_bonus(&ctx.critical())?)],
        Some((ClockDomain::World, state.authority_until_us)),
    )?;
    let general = general_modifiers(
        ctx.config,
        crate::runtime_api::HitModifiers::new(ExactFraction::new(0, 1)?)?,
    )?;
    ctx.add(
        "nanally.r6",
        SelfActor,
        &[("damage_bonus", general.damage_bonus)],
        None,
    )
}

impl crate::characters::OwnerState for State {
    fn cinematic_clock(&self) -> Option<&ntesim_core::kernel::timing::HitlagTracker> {
        Some(&self.clock.lag)
    }
    fn normal_stage(&self, now: u64) -> Option<usize> {
        super::clock::riposte_normal(&self.clock)?
            .contains(&now)
            .then_some(2)
    }

    fn reset_chain_effects(&mut self) {
        self.riposte_ready = false;
    }
    fn deployment(&self, _now: u64) -> Option<(&'static str, u64)> {
        Some(("underboss", self.underboss_until_us))
    }

    fn pause_owner_timers(
        &mut self,
        from: u64,
        delta: u64,
        world: bool,
        object: bool,
    ) -> Result<(), String> {
        use crate::simulation::timer_state::future;

        if world {
            future(&mut self.authority_until_us, from, delta)?;
        }
        if world {
            future(&mut self.authority_recast_unlock_us, from, delta)?;
        }
        if world {
            future(&mut self.fair_duel_ready_us, from, delta)?;
        }
        if object {
            future(&mut self.underboss_until_us, from, delta)?;
        }
        if world {
            future(&mut self.a1_ready_us, from, delta)?;
        }
        if world {
            future(&mut self.a3_ready_us, from, delta)?;
        }
        Ok(())
    }

    fn pause_owner_action(
        &mut self,
        owner: usize,
        start: u64,
        duration: u64,
    ) -> Result<(), String> {
        self.clock.global_freeze(owner, start, duration)?;
        Ok(())
    }
}
