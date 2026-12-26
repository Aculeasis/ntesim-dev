use crate::runtime_api::CastContext;

#[derive(Clone, Debug, Default)]
pub(crate) struct State {
    pub(crate) normal_stage: usize,
    pub(crate) normal_started_us: Option<u64>,
    pub(crate) riposte_until_world_us: u64,
    pub(crate) airborne: bool,
    pub(crate) entry_normal_pending: bool,
    pub(crate) a1_guard_until_us: Option<u64>,
    pub(crate) clock: Option<Box<super::clock::Clock>>,
}

pub(super) fn skill_display(ctx: &mut CastContext<'_>) -> Result<(), String> {
    let awakenings = &ctx.config.awakening;
    let parameters = &super::parameters::PARAMETERS;
    if awakenings.has_effect(5) {
        ctx.refresh_buff(
            "mint.a5_crit_damage",
            ntesim_core::buffs::dispatch::BuffRecipient::SelfActor,
            parameters.skill_crit_duration_us,
            std::collections::BTreeMap::from([(
                "crit_damage_bonus".into(),
                parameters.skill_crit_damage,
            )]),
        )?;
    }
    if awakenings.has_resonance_6() {
        ctx.actor
            .cycle_ledger
            .grant_direct(&mut ctx.actor.cycle, parameters.resonance_cycle)?;
    }
    Ok(())
}

pub(crate) fn on_hit(ctx: &mut crate::runtime_api::ActorHitContext<'_>) -> Result<(), String> {
    if ctx.config.character_id != "character:1019" {
        return Ok(());
    }
    if ctx.damage_effect_id == super::riposte::PACKET
        && ctx.applied_hp_loss > 0
        && ctx.config.awakening.has_effect(1)
    {
        let state = ctx.actor.character.mint_mut()?;
        let guarded = state
            .a1_guard_until_us
            .is_some_and(|until| ctx.time_us < until);
        if !guarded
            && let Some(until) = ctx.actor.ability_cooldowns.get("GA_Mint019_Skill").copied()
            && until > ctx.time_us
        {
            ctx.actor.ability_cooldowns.remove("GA_Mint019_Skill");
            let state = ctx.actor.character.mint_mut()?;
            state.a1_guard_until_us =
                Some(ctx.time_us + super::parameters::PARAMETERS.a1_guard_duration_us);
            ctx.trace.detail(|| crate::simulation::GameEventReceipt {
                time_us: ctx.time_us,
                phase: "HitSettlement".into(),
                event_kind: "mint_a1_skill_cooldown_reset".into(),
                active_actor: ctx.active_actor_index,
                hit_index: None,
                from_actor: Some(ctx.actor_index),
                to_actor: Some(ctx.actor_index),
                energy_change: None,
                energy_fanout: None,
                data: Some(crate::simulation::GameEventPayload {
                    ability_id: Some("GA_Mint019_Skill".into()),
                    cooldown_until_us: state.a1_guard_until_us,
                    ..Default::default()
                }),
            });
        }
    }
    Ok(())
}

pub(crate) fn on_field_entry(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    actor_index: usize,
) -> Result<(), String> {
    let actor_config = &ctx.request.actors[actor_index];
    if actor_config.character_id != "character:1019" {
        return Ok(());
    }
    let breakthrough = ntesim_data::skill_levels::breakthrough(
        &actor_config.character_id,
        actor_config.character_level,
        actor_config.character_max_level,
    )
    .unwrap_or(0);

    if breakthrough >= 4 {
        let ratio = ntesim_core::formula::Ratio {
            numerator: u64::try_from(super::parameters::PARAMETERS.entry_def_bonus.numerator)
                .map_err(|_| "overflow")?,
            denominator: u64::try_from(super::parameters::PARAMETERS.entry_def_bonus.denominator)
                .map_err(|_| "overflow")?,
        };
        ctx.state
            .buffs
            .apply_buff(
                ntesim_core::buffs::dispatch::BuffDefinition {
                    stacking_scope: ntesim_core::buffs::dispatch::BuffStackingScope::PerSource,
                    semantic_tags: Default::default(),
                    source_lifetime: ntesim_core::buffs::dispatch::BuffSourceLifetime::WhileAlive,
                    id: "mint.passive2_def".into(),
                    source: "mint.passive2".into(),
                    recipient: ntesim_core::buffs::dispatch::BuffRecipient::SelfActor,
                    duration_us: None,
                    refresh_policy: ntesim_core::buffs::dispatch::RefreshPolicy::Reset,
                    max_stacks: 1,
                    decay_policy: ntesim_core::buffs::dispatch::DecayPolicy::AllAtOnce,
                    stat_modifiers: std::collections::BTreeMap::from([(
                        "def_percent".into(),
                        ratio,
                    )]),
                },
                actor_index,
                ctx.state.mode_clock.relative_us(),
            )
            .map_err(|e| format!("Mint passive 2 buff failed: {e:?}"))?;
        ctx.trace.detail(|| crate::simulation::GameEventReceipt {
            time_us: ctx.state.current_time_us,
            phase: "ActionAdmission".into(),
            event_kind: "mint_passive2_entry".into(),
            active_actor: ctx.state.active_actor_index,
            hit_index: None,
            from_actor: Some(actor_index),
            to_actor: Some(actor_index),
            energy_change: None,
            energy_fanout: None,
            data: Some(crate::simulation::GameEventPayload {
                buff_id: Some("mint.passive2_def".into()),
                def_percent: Some(super::parameters::PARAMETERS.entry_def_bonus),
                ..Default::default()
            }),
        });
    }
    Ok(())
}

pub(crate) fn on_field_exit(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    actor_index: usize,
) -> Result<(), String> {
    let actor = &mut ctx.state.actors[actor_index];
    if let crate::characters::RuntimeState::Mint(state) = &mut actor.character {
        state.riposte_until_world_us = 0;
    }
    ctx.state
        .buffs
        .remove_owned_buff("mint.passive2_def", "mint.passive2", actor_index);
    Ok(())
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
        self.riposte_until_world_us = 0;
        self.airborne = false;
        self.entry_normal_pending = false;
    }

    fn pause_owner_timers(
        &mut self,
        from: u64,
        delta: u64,
        world: bool,
        _object: bool,
    ) -> Result<(), String> {
        use crate::simulation::timer_state::future;

        if world && let Some(deadline) = &mut self.a1_guard_until_us {
            future(deadline, from, delta)?;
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
