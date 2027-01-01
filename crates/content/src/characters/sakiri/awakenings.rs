use super::parameters::PARAMETERS;
use crate::runtime_api::DamageContext;
use crate::simulation::ExactFraction;
use crate::simulation::timer_queue::CastId;

#[derive(Clone, Debug, Default)]
pub(crate) struct State {
    pub(crate) normal_stage: usize,
    pub(crate) normal_started_us: Option<u64>,
    pub(crate) suppression_inputs: std::collections::BTreeSet<(usize, usize)>,
    pub(crate) a3_kill_bonus_deadlines: Vec<u64>,
    pub(crate) a5_reset_commands: std::collections::BTreeSet<CastId>,
    pub(crate) riposte_ready: bool,
    pub(super) source_riposte_timing: bool,
    pub(super) follow_up: Option<super::timing::Window>,
}

pub(crate) fn damage_bonus(
    ctx: &DamageContext<'_>,
    mut dmg_bonus: crate::runtime_api::HitModifiers,
) -> Result<crate::runtime_api::HitModifiers, String> {
    let actor_config = ctx.config;
    let ability_id = ctx.ability_id;
    if actor_config.character_id != "character:1003" {
        return Ok(dmg_bonus);
    }

    // per 1003AwakenEffect.json / DT_SagiriEffectFigure.json Sagiri_Lv3_DamUp (0.06)
    if actor_config.awakening.has_effect(3)
        && (ability_id == "GA_Sagiri_Skill" || ability_id == "GA_Sagiri_UltraSkill")
    {
        match &ctx.actor.character {
            crate::characters::RuntimeState::Sakiri(state)
                if state
                    .a3_kill_bonus_deadlines
                    .iter()
                    .any(|until| *until > ctx.time_us) =>
            {
                let stacks = state
                    .a3_kill_bonus_deadlines
                    .iter()
                    .filter(|until| **until > ctx.time_us)
                    .count()
                    .min(10);
                dmg_bonus = dmg_bonus.add_damage(
                    PARAMETERS
                        .defeat_damage_per_stack
                        .mul(ExactFraction::new(stacks as u128, 1)?)?,
                )?;
            }
            _ => {}
        }
    }

    // per 1003AwakenEffect.json / DT_SagiriEffectFigure.json Sagiri_lvExtra_Damup (0.03), Sagiri_lvExtra_DamupMax (0.12)
    if actor_config.awakening.has_resonance_6()
        && let count = ctx.debuff_count().min(PARAMETERS.debuff_limit) as u128
        && count > 0
    {
        let fog_bonus = PARAMETERS
            .damage_per_debuff
            .mul(ExactFraction::new(count, 1)?)?;
        dmg_bonus = dmg_bonus.add_damage(fog_bonus)?;
    }

    Ok(dmg_bonus)
}

pub(crate) fn observe_effects(
    ctx: &mut crate::runtime_api::inspection::EffectInspection<'_>,
) -> Result<(), String> {
    if !ctx.config.awakening.has_resonance_6() {
        return Ok(());
    }
    // At the cap, shorter statuses can expire without reducing the total.
    // Keep the longest contributions so each expires correctly even during an idle gap.
    let mut deadlines = Vec::new();
    for (index, target) in ctx.state.targets.iter().enumerate() {
        if target.hp_current == 0 || !ctx.state.buffs.may_have_target_index(index) {
            continue;
        }
        deadlines.clear();
        for status in ctx.state.buffs.target_instances(index) {
            deadlines.push(crate::characters::inspection::status_deadline(
                ctx, index, status,
            )?);
        }
        deadlines
            .sort_unstable_by_key(|end| std::cmp::Reverse(end.map_or(u64::MAX, |(_, time)| time)));
        let count = deadlines.len().min(PARAMETERS.debuff_limit);
        for &deadline in &deadlines[..count] {
            ctx.against(
                "sakiri.r6",
                index,
                crate::simulation::GameTargetReason::Debuff(count),
                ("damage_bonus", PARAMETERS.damage_per_debuff),
                deadline,
                None,
            )?;
        }
    }
    Ok(())
}

pub(crate) fn on_team_defeat(
    config: &crate::simulation::GameActorConfig,
    actor: &mut crate::simulation::state::ActorRuntime,
    time_us: u64,
) -> Result<(), String> {
    if config.awakening.has_effect(3) && actor.hp > 0 {
        let state = actor.character.sakiri_mut()?;
        state
            .a3_kill_bonus_deadlines
            .retain(|deadline| *deadline > time_us);
        if state.a3_kill_bonus_deadlines.len() < 10 {
            state.a3_kill_bonus_deadlines.push(
                time_us
                    .checked_add(PARAMETERS.defeat_duration_us)
                    .ok_or("Sakiri team defeat buff deadline overflow")?,
            );
        }
    }
    Ok(())
}

impl crate::characters::OwnerState for State {
    fn reset_chain_effects(&mut self) {
        self.riposte_ready = false;
    }
    fn normal_stage(&self, now: u64) -> Option<usize> {
        Some(super::timing::normal_stage(self, now))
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
            for deadline in &mut self.a3_kill_bonus_deadlines {
                future(deadline, from, delta)?;
            }
        }
        Ok(())
    }
}
