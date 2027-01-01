use super::parameters::PARAMETERS;
use crate::runtime_api::{DamageContext, DamageSourceContext};
use crate::simulation::ExactFraction;

#[derive(Clone, Debug, Default)]
pub(crate) struct State {
    pub(crate) out_of_combat: bool,
    pub(crate) battle_generation: u64,
    pub(crate) riposte_ready_us: Option<u64>,
    pub(crate) riposte_reward_until_us: u64,
    pub(crate) air: Option<super::air::State>,
    pub(crate) branch: Option<super::branch::State>,
    pub(crate) gaze: Option<Box<super::gaze::State>>,
    pub(crate) burst: Option<Box<super::burst::State>>,
    pub(crate) clock: Option<Box<super::clock::Clock>>,
    pub(crate) power: Option<Box<super::power::State>>,
    pub(crate) express_delivery_power: u32,
    pub(crate) emergency_delivery_until_us: u64,
    pub(crate) normal_stage: usize,
    pub(crate) normal_started_us: Option<u64>,
}

pub(crate) fn general_modifiers(
    config: &crate::simulation::GameActorConfig,
    actor: &crate::simulation::state::ActorRuntime,
    mut value: crate::runtime_api::HitModifiers,
) -> Result<crate::runtime_api::HitModifiers, String> {
    // per 1025AwakenEffect.json / DT_HathorEffectFigure.json Buff_Hathor_DmgUpLevel5 = 0.01
    if config.awakening.has_effect(5)
        && let crate::characters::RuntimeState::Hathor(state) = &actor.character
    {
        let stacks = state
            .power
            .as_ref()
            .map_or(state.express_delivery_power.min(15), |power| {
                u32::from(power.earned)
            });
        let a5_bonus = PARAMETERS
            .a5_damage_per_power
            .mul(ExactFraction::new(stacks as u128, 1)?)?;
        value = value.add_damage(a5_bonus)?;
    }

    Ok(value)
}

pub(crate) fn damage_bonus(
    ctx: &DamageContext<'_>,
    mut dmg_bonus: crate::runtime_api::HitModifiers,
) -> Result<crate::runtime_api::HitModifiers, String> {
    let actor_config = ctx.config;

    if actor_config.character_id != "character:1025" {
        return Ok(dmg_bonus);
    }

    let is_emergency_delivery = super::burst::active(ctx.actor, ctx.time_us);

    // per DT_HathorEffectFigure.json Buff_HathorAngerActive_AtkUp = 0.15
    if matches!(&ctx.actor.character,crate::characters::RuntimeState::Hathor(s) if s.burst.is_some())
    {
        dmg_bonus =
            dmg_bonus.add_atk_percent(super::burst::atk_percent(ctx.actor, ctx.time_us)?)?;
    } else if is_emergency_delivery {
        dmg_bonus = dmg_bonus.add_atk_percent(PARAMETERS.emergency_atk_percent)?;
    }

    // Lost Wings checks the damaged target with Con_TargetNotBoss.
    if actor_config.awakening.has_effect(3) && !ctx.target.is_boss {
        dmg_bonus = dmg_bonus.add_damage(PARAMETERS.a3_damage_bonus)?;
    }

    general_modifiers(ctx.config, ctx.actor, dmg_bonus)
}

/// per 1025AwakenEffect.json / DT_HathorEffectFigure.json Buff_HathorAngerActive_CritDmgUp = 0.30.
pub(crate) fn crit_bonus(
    ctx: &crate::runtime_api::CriticalContext<'_>,
) -> Result<ExactFraction, String> {
    if ctx.config.character_id != "character:1025" {
        return ExactFraction::new(0, 1);
    }

    let is_emergency_delivery = super::burst::active(ctx.actor, ctx.time_us);

    if ctx.config.awakening.has_effect(6) && is_emergency_delivery {
        Ok(PARAMETERS.a6_emergency_crit_damage)
    } else {
        ExactFraction::new(0, 1)
    }
}

/// per 1025AwakenEffect.json / DT_HathorEffectFigure.json Buff_HathorAngerActive_DefIgnore = 0.10.
pub(crate) fn defense_ignore(ctx: &DamageSourceContext<'_>) -> Result<ExactFraction, String> {
    if ctx.config.character_id != "character:1025" {
        return ExactFraction::new(0, 1);
    }

    let is_emergency_delivery = super::burst::active(ctx.actor, ctx.time_us);

    if ctx.config.awakening.has_resonance_6() && is_emergency_delivery {
        Ok(PARAMETERS.resonance_defense_ignore)
    } else {
        ExactFraction::new(0, 1)
    }
}

pub(crate) fn observe_effects(
    ctx: &mut crate::runtime_api::inspection::EffectInspection<'_>,
) -> Result<(), String> {
    if ctx.config.awakening.has_effect(3) {
        for (index, target) in ctx.state.targets.iter().enumerate() {
            if target.hp_current > 0 && !target.is_boss {
                ctx.against(
                    "hathor.a3",
                    index,
                    crate::simulation::GameTargetReason::NonBoss,
                    ("damage_bonus", PARAMETERS.a3_damage_bonus),
                    None,
                    None,
                )?;
            }
        }
    }
    super::burst::observe_effects(ctx)
}

impl crate::characters::OwnerState for State {
    fn cinematic_clock(&self) -> Option<&ntesim_core::kernel::timing::HitlagTracker> {
        Some(&self.clock.as_ref()?.lag)
    }
    fn normal_recheck(&self, now: u64, _: Option<u64>) -> Option<u64> {
        crate::characters::normal::queued_recheck(
            self.normal_stage,
            self.normal_started_us,
            super::clock::controls::normal_window(self)?,
            now,
        )
    }
    fn normal_stage(&self, now: u64) -> Option<usize> {
        if self.clock.is_some() {
            Some(super::clock::controls::normal_stage(self, now, true))
        } else {
            None
        }
    }
    fn resources(&self, out: &mut crate::characters::ResourceSummaries) {
        let Some(power) = &self.power else {
            out.clear();
            return;
        };
        crate::characters::state::write_resources(
            out,
            [
                (
                    "hathor.express_delivery_power",
                    ntesim_core::kernel::state::Pool::new(self.express_delivery_power.into(), 6)
                        .expect("Hathor Power bounded by six"),
                ),
                (
                    "hathor.a5_earned",
                    ntesim_core::kernel::state::Pool::new(power.earned.into(), 15)
                        .expect("Hathor A5 earned bounded by fifteen"),
                ),
            ],
        );
    }
    fn exact_resource(&self) -> Option<(&'static str, &ntesim_core::kernel::state::ExactPool)> {
        self.power
            .as_ref()
            .map(|power| &power.pool)
            .map(|pool| ("hathor.express_delivery_power", pool))
    }

    fn pause_owner_timers(
        &mut self,
        from: u64,
        delta: u64,
        world: bool,
        _object: bool,
    ) -> Result<(), String> {
        use crate::simulation::timer_state::future;

        if world && let Some(gaze) = &mut self.gaze {
            gaze.pause_world(from, delta)?;
        }
        if world && let Some(deadline) = &mut self.riposte_ready_us {
            future(deadline, from, delta)?;
        }
        if world {
            future(&mut self.riposte_reward_until_us, from, delta)?;
        }
        if world {
            future(&mut self.emergency_delivery_until_us, from, delta)?;
        }
        if world && let Some(burst) = &mut self.burst {
            burst.pause_world(from, delta)?;
        }
        Ok(())
    }

    fn pause_owner_action(
        &mut self,
        owner: usize,
        start: u64,
        duration: u64,
    ) -> Result<(), String> {
        if let Some(clock) = &mut self.clock {
            clock.global_freeze(owner, start, duration)?;
        }
        Ok(())
    }
}
