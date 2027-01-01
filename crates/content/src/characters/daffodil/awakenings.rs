use super::parameters::PARAMETERS;
use crate::runtime_api::{DamageContext, DamageSourceContext};
use crate::simulation::ExactFraction;

#[derive(Clone, Debug, Default)]
pub(crate) struct State {
    pub(crate) clock: Option<Box<super::clock::Clock>>,
    pub(crate) riposte_ready: bool,
    pub(crate) resonance_stacks: u8,
    pub(crate) skill_captures: std::collections::BTreeMap<usize, u8>,
    pub(crate) insight_until_us: u64,
    pub(crate) normal_stage: usize,
    pub(crate) normal_started_us: Option<u64>,
    pub(crate) phantom: super::phantom::State,
    pub(crate) discord_caps: std::collections::BTreeMap<usize, super::discord::CapState>,
    pub(crate) discord_generation: u64,
}

pub(crate) fn general_modifiers(
    actor: &crate::simulation::state::ActorRuntime,
    now: u64,
    mut value: crate::runtime_api::HitModifiers,
) -> Result<crate::runtime_api::HitModifiers, String> {
    // per DT_DaffodillEffectFigure.json Daffodill_UltraInsightDamUp = 0.1
    if matches!(&actor.character, crate::characters::RuntimeState::Daffodil(state) if state.insight_until_us > now)
    {
        value = value.add_damage(PARAMETERS.insight_damage_bonus)?;
    }

    Ok(value)
}

pub(crate) fn damage_bonus(
    ctx: &DamageContext<'_>,
    mut dmg_bonus: crate::runtime_api::HitModifiers,
) -> Result<crate::runtime_api::HitModifiers, String> {
    let actor_config = ctx.config;
    let ability_id = ctx.ability_id;

    if actor_config.character_id != "character:1054" {
        return Ok(dmg_bonus);
    }

    if ability_id == "GA_Daffodill_Skill"
        && let crate::characters::RuntimeState::Daffodil(owner) = &ctx.actor.character
    {
        let stacks = owner
            .skill_captures
            .get(&ctx.command_index)
            .copied()
            .unwrap_or(0);
        dmg_bonus = dmg_bonus.add_damage(
            (if actor_config.awakening.has_effect(1) {
                PARAMETERS.a1_skill_damage_per_resonance
            } else {
                PARAMETERS.skill_damage_per_resonance
            })
            .mul(ExactFraction::new(u128::from(stacks), 1)?)?,
        )?;
    }

    dmg_bonus = general_modifiers(ctx.actor, ctx.time_us, dmg_bonus)?;

    if super::phantom::is_step_hit(ctx)
        && ntesim_data::skill_levels::breakthrough(
            &actor_config.character_id,
            actor_config.character_level,
            actor_config.character_max_level,
        )? >= 4
    {
        dmg_bonus = dmg_bonus.add_damage(PARAMETERS.phantom_step_damage_bonus)?;
    }

    Ok(dmg_bonus)
}

/// per 1054AwakenEffect.json / DT_DaffodillEffectFigure.json Daffodill_DefIgnoreLv6 = 0.15.
pub(crate) fn defense_ignore(ctx: &DamageSourceContext<'_>) -> Result<ExactFraction, String> {
    Ok(passive_defense_ignore(ctx.config))
}

pub(crate) fn passive_defense_ignore(config: &crate::simulation::GameActorConfig) -> ExactFraction {
    if config.character_id == "character:1054" && config.awakening.has_effect(6) {
        PARAMETERS.defense_ignore
    } else {
        ExactFraction::default()
    }
}

impl crate::characters::OwnerState for State {
    fn cinematic_clock(&self) -> Option<&ntesim_core::kernel::timing::HitlagTracker> {
        Some(&self.clock.as_ref()?.lag)
    }
    fn normal_stage(&self, now: u64) -> Option<usize> {
        super::clock::riposte_normal(self.clock.as_deref()?)?
            .contains(&now)
            .then_some(2)
    }

    fn reset_chain_effects(&mut self) {
        self.riposte_ready = false;
    }
    fn resources(&self, out: &mut crate::characters::ResourceSummaries) {
        crate::characters::state::write_resources(
            out,
            [
                (
                    "daffodil.resonance",
                    ntesim_core::kernel::state::Pool::new(u64::from(self.resonance_stacks), 2)
                        .expect("Daffodil Resonance is capped at two"),
                ),
                (
                    "daffodil.phantom_step_charges",
                    ntesim_core::kernel::state::Pool::new(
                        u64::from(self.phantom.charges),
                        u64::from(super::phantom::CHARGE_CAP),
                    )
                    .expect("Daffodil Phantom Step charges are capped at two"),
                ),
            ],
        );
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
            if let Some(deadline) = &mut self.phantom.expires_at_us {
                future(deadline, from, delta)?;
            }
            for cap in self.discord_caps.values_mut() {
                future(&mut cap.expires_at_us, from, delta)?;
            }
        }
        if world {
            future(&mut self.insight_until_us, from, delta)?;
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
