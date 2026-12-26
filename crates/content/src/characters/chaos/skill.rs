use super::parameters::PARAMETERS;
use crate::runtime_api::CastContext;

#[derive(Clone, Debug, Default)]
pub(crate) struct State {
    pub(crate) normal_stage: usize,
    pub(crate) normal_started_us: Option<u64>,
    pub(crate) crime: Option<ntesim_core::kernel::state::ExactPool>,
    pub(crate) crime_packets: std::collections::BTreeSet<String>,
    pub(crate) crime_a1_packets: std::collections::BTreeSet<String>,
    pub(crate) clock: Option<super::clock::Clock>,
    pub(crate) warrant_bonus: Option<crate::simulation::ExactFraction>,
    pub(crate) form: Option<super::form::Form>,
    pub(crate) form_generation: u64,
    pub(crate) burst_switch_until_us: u64,
    pub(crate) verdict: Option<super::verdict::Pending>,
    pub(crate) entry_normal_ready: bool,
    pub(crate) riposte_ready: bool,
    pub(crate) remoras: std::collections::BTreeMap<usize, u64>,
    pub(crate) remora_bonuses: std::collections::BTreeMap<usize, crate::simulation::ExactFraction>,
}

fn handle_melee(ctx: &mut CastContext<'_>, ability_id: &str) -> Result<(), String> {
    if ctx
        .packet_metadata
        .map(|packet| packet.damage_effect_id.as_str())
        == super::primary_packet(ability_id)
    {
        let state = ctx.actor.character.chaos_mut()?;
        state.normal_stage = crate::characters::normal::after_gap(
            state.normal_stage,
            state.normal_started_us,
            ctx.time_us,
        );
        let stage = state.normal_stage;
        state.normal_stage = (stage + 1) % 5;
        state.normal_started_us = Some(ctx.time_us);
        match stage {
            0 => {}
            1 => {
                ctx.replace_native_primary_packet("GE_Player_Chaos_Melee2_Damage")?;
                ctx.schedule_native_child_packet(
                    "GE_Player_Chaos_Melee2_1_Damage",
                    ctx.target_index,
                    ctx.hit_time_us,
                )?;
            }
            2 => {
                ctx.replace_native_primary_packet("GE_Player_Chaos_Melee3_Damage")?;
                ctx.schedule_native_child_packet(
                    "GE_Player_Chaos_Melee3_Damage",
                    ctx.target_index,
                    ctx.hit_time_us,
                )?;
            }
            3 => {
                ctx.replace_native_primary_packet("GE_Player_Chaos_Melee4_Damage")?;
                ctx.schedule_native_child_packet(
                    "GE_Player_Chaos_Melee4_1_Damage",
                    ctx.target_index,
                    ctx.hit_time_us,
                )?;
                ctx.schedule_native_child_packet(
                    "GE_Player_Chaos_Melee4_1_Damage",
                    ctx.target_index,
                    ctx.hit_time_us,
                )?;
                ctx.schedule_native_child_packet(
                    "GE_Player_Chaos_Melee4_2_Damage",
                    ctx.target_index,
                    ctx.hit_time_us,
                )?;
            }
            4 => {
                ctx.replace_native_primary_packet("GE_Player_Chaos_Melee5_Damage")?;
                ctx.schedule_native_child_packet(
                    "GE_Player_Chaos_Melee5_Damage",
                    ctx.target_index,
                    ctx.hit_time_us,
                )?;
                ctx.schedule_native_child_packet(
                    "GE_Player_Chaos_Melee5_1_Damage",
                    ctx.target_index,
                    ctx.hit_time_us,
                )?;
            }
            _ => unreachable!(),
        }
    } else {
        let state = ctx.actor.character.chaos_mut()?;
        state.normal_stage = 0;
        state.normal_started_us = None;
    }
    Ok(())
}

pub(crate) fn on_cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
    if ctx.config.character_id != "character:1071" {
        return Ok(());
    }
    let ability_id = ctx.ability_id;
    if let Some(kind) = super::secondary::on_cast(ctx)? {
        return super::clock::secondary::cast(ctx, kind);
    }
    ctx.actor.character.chaos_mut()?.riposte_ready = false;
    if super::support::on_cast(ctx)? {
        return super::clock::on_cast(ctx);
    }
    if super::verdict::on_cast(ctx)? {
        return Ok(());
    }
    if super::grouped::on_cast(ctx)? {
        awakening_buff(ctx)?;
        super::form::on_cast(ctx)?;
        super::warrant::on_cast(ctx)?;
        return super::clock::on_cast(ctx);
    }

    if ability_id == "GA_Chaos071_Melee" {
        handle_melee(ctx, ability_id)?;
    } else {
        let state = ctx.actor.character.chaos_mut()?;
        state.normal_stage = 0;
        state.normal_started_us = None;
    }

    if ability_id == "GA_Chaos071_Skill" {
        if ctx
            .packet_metadata
            .map(|packet| packet.damage_effect_id.as_str())
            != Some("GE_Player_Chaos_Skill1_Damage")
        {
            return Err(
                "Chaos Doubtmark requires the modeled first bite as its admitted primary packet"
                    .into(),
            );
        }
        ctx.schedule_native_child_packet(
            "GE_Player_Chaos_Skill2_Damage",
            ctx.target_index,
            ctx.hit_time_us,
        )?;
    }

    if ability_id == "GA_Chaos071_UltraSkill" {
        if ctx
            .packet_metadata
            .map(|packet| packet.damage_effect_id.as_str())
            != Some("GE_Player_Chaos_UltraSkill1_Damage")
        {
            return Err(
                "Chaos Retribution requires the modeled first Suppression packet as its admitted primary packet".into(),
            );
        }
        for _ in 0..3 {
            ctx.schedule_native_child_packet(
                "GE_Player_Chaos_UltraSkill1_Damage",
                ctx.target_index,
                ctx.hit_time_us,
            )?;
        }
        ctx.schedule_native_child_packet(
            "GE_Player_Chaos_UltraSkill2_Damage",
            ctx.target_index,
            ctx.hit_time_us,
        )?;
    }

    if ctx.request.targets.len() > 1
        && (ability_id == "GA_Chaos071_Skill" || ability_id == "GA_Chaos071_UltraSkill")
    {
        for target_index in 0..ctx.request.targets.len() {
            if target_index == ctx.target_index {
                continue;
            }
            let all_packets: &[&str] = match ability_id {
                "GA_Chaos071_Skill" => &[
                    "GE_Player_Chaos_Skill1_Damage",
                    "GE_Player_Chaos_Skill2_Damage",
                ],
                "GA_Chaos071_UltraSkill" => &[
                    "GE_Player_Chaos_UltraSkill1_Damage",
                    "GE_Player_Chaos_UltraSkill1_Damage",
                    "GE_Player_Chaos_UltraSkill1_Damage",
                    "GE_Player_Chaos_UltraSkill1_Damage",
                    "GE_Player_Chaos_UltraSkill2_Damage",
                ],
                _ => &[],
            };
            for packet in all_packets {
                ctx.schedule_native_child_packet(packet, target_index, ctx.hit_time_us)?;
            }
        }
    }

    awakening_buff(ctx)
}

fn awakening_buff(ctx: &mut CastContext<'_>) -> Result<(), String> {
    // Source: DT_ChaosEffectFigure.json Chaos_Star3Duration = 20.0,
    // Chaos_Star3CritDamageUp = 0.30.
    if ctx.ability_id == "GA_Chaos071_UltraSkill" && ctx.config.awakening.has_effect(3) {
        ctx.refresh_buff(
            "chaos.a3_crit_damage",
            ntesim_core::buffs::dispatch::BuffRecipient::SelfActor,
            PARAMETERS.a3_duration_us,
            std::collections::BTreeMap::from([(
                "crit_damage_bonus".into(),
                PARAMETERS.a3_crit_damage,
            )]),
        )?;
    }

    Ok(())
}

impl crate::characters::OwnerState for Box<State> {
    fn cinematic_clock(&self) -> Option<&ntesim_core::kernel::timing::HitlagTracker> {
        Some(&self.clock.as_ref()?.tracker)
    }
    fn normal_stage(&self, _now: u64) -> Option<usize> {
        if self.entry_normal_ready {
            Some(0)
        } else {
            None
        }
    }
    fn exact_resource(&self) -> Option<(&'static str, &ntesim_core::kernel::state::ExactPool)> {
        self.crime.as_ref().map(|pool| ("chaos.crime", pool))
    }

    fn advance_skill_marker(
        &mut self,
        skill: crate::characters::redirect_swap::ContinuingSkill<'_>,
    ) {
        skill.advance_marker("GA_Chaos071_Skill", super::SKILL_COOLDOWN_US);
    }

    fn pause_owner_timers(
        &mut self,
        _from: u64,
        delta: u64,
        world: bool,
        _object: bool,
    ) -> Result<(), String> {
        if world && let Some(form) = &mut self.form {
            form.pause_world(delta)?;
        }
        Ok(())
    }

    fn pause_owner_action(
        &mut self,
        owner: usize,
        start: u64,
        duration: u64,
    ) -> Result<(), String> {
        use crate::simulation::timer_state::future;

        future(&mut self.burst_switch_until_us, start, duration)?;
        if let Some(clock) = &mut self.clock {
            clock.global_freeze(owner, start, duration)?;
        }
        Ok(())
    }
}
