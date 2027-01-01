use crate::simulation::{ExactFraction, GameActorConfig, state::ActorRuntime};
use std::collections::BTreeMap;

pub(crate) mod combat;
pub(crate) mod events;
pub(crate) mod kit;
pub(crate) mod passives;
pub(crate) mod timing;

pub(crate) const ID: &str = "character:1074";
pub(crate) const MELEE: &str = "GA_Exe_Melee";
pub(crate) const SKILL: &str = "GA_Exe_Skill";
pub(crate) const BURST: &str = "GA_Exe_UltraSkill";
pub(crate) const SUPPORT_ABILITY: &str = "GA_Exe_QTE";
pub(crate) const NORMAL: &str = "GE_Player_Exe_Melee1_Damage";
pub(crate) const REDIRECT: &str = "GE_Player_Exe_Skill_Damage";
pub(crate) const REDIRECT_END: &str = "GE_Player_Exe_Skill1_Damage";
pub(crate) const ULTIMATE: &str = "GE_Player_Exe_UltraSkill1_Damage";
pub(crate) const ULTIMATE_END: &str = "GE_Player_Exe_UltraSkill2_Damage";
pub(crate) const QTE: &str = "GE_Player_Exe_QTE1_Damage";
pub(crate) const BRANCH: &str = "GE_Player_Exe_Branch_Damage";
pub(crate) const PLUNGE: &str = "GE_Player_Exe_AirAttack_Damage";
pub(crate) const RIPOSTE: &str = "GE_Player_Exe_PerfectEvadeAttack_Damage";
pub(crate) const ECHO: &str = "GE_Player_Exe_CloneAtk_Damage";
pub(crate) const SHOCKWAVE: &str = "GE_Player_Exe_CloneBoom_Damage";
pub(crate) const REDIRECT_CD: u64 = 15_000_000;
pub(crate) const CINEMATIC_RELEASE: u64 = 5_000_707;
pub(crate) const EXECUTE: &str = "ntesim.exe.execute";
pub(crate) const SUPPORT: crate::runtime_api::SinglePacketSupport =
    crate::runtime_api::SinglePacketSupport::new(
        SUPPORT_ABILITY,
        QTE,
        999_844,
        1_400_061,
        1_189_169,
        0,
    );

const RATING_TIERS: [u64; 6] = [0, 100, 300, 500, 3000, 5000];
const FRAME_MULTIPLIERS_TENTHS: [u64; 6] = [10, 12, 15, 18, 20, 30];
const RATING_DECAY: [u64; 6] = [5, 10, 30, 100, 300, 200];
const ATK_PERCENT: [u64; 6] = [10, 12, 15, 20, 30, 50];
const FRAME_CAP_CENTI: u64 = 10_000;
const FRAME_COST_CENTI: u64 = 1_000;

// A character and their equipped Arc can each create a first summon.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum SummonInstance {
    Character(u64),
    OfficerWhisker(u64),
}

#[derive(Clone, Debug, Default)]
pub(crate) struct State {
    pub(crate) normal_stage: usize,
    pub(crate) normal_started_us: Option<u64>,
    riposte_until_world_us: u64,
    breakthrough: u32,
    action: Option<timing::Window>,
    armor_pressure: Option<ExactFraction>,
    spawned_this_action: u8,
    echo_generation: u64,
    live_echoes: std::collections::BTreeSet<u64>,
    frames_milli: u64,
    rating_micro: u64,
    rating_updated_world_us: u64,
    last_incoming_world_us: Option<u64>,
    shader_until_us: u64,
    finish_target: Option<(usize, usize)>,
    summon_stacks: BTreeMap<(usize, SummonInstance), u8>,
    total_stacks: u8,
    resource_groups: std::collections::BTreeSet<String>,
}

/// Only the montage and its per-cast limits belong to a replay. Deployed
/// Echoes, Frames, Shader Compile and rating stay with the living owner.
#[derive(Clone, Debug)]
pub(crate) struct FiniteAction {
    action: Option<timing::Window>,
    armor_pressure: Option<ExactFraction>,
    spawned_this_action: u8,
    riposte_until_world_us: u64,
}

impl FiniteAction {
    pub(crate) fn freeze(&mut self, duration: u64) -> Result<(), String> {
        if let Some(action) = &mut self.action {
            crate::simulation::timer_state::anchor(&mut action.start, duration)?;
        }
        Ok(())
    }
}

impl State {
    pub(crate) fn take_finite(&mut self) -> FiniteAction {
        FiniteAction {
            action: self.action.take(),
            armor_pressure: self.armor_pressure.take(),
            spawned_this_action: std::mem::take(&mut self.spawned_this_action),
            riposte_until_world_us: std::mem::take(&mut self.riposte_until_world_us),
        }
    }

    pub(crate) fn restore_finite(&mut self, finite: FiniteAction) {
        self.action = finite.action;
        self.armor_pressure = finite.armor_pressure;
        self.spawned_this_action = finite.spawned_this_action;
        self.riposte_until_world_us = finite.riposte_until_world_us;
    }

    pub(crate) fn frames(&self) -> Result<ExactFraction, String> {
        ExactFraction::new(self.frames_milli.into(), 1000)
    }

    pub(crate) fn echo_count(&self) -> usize {
        self.live_echoes.len()
    }

    fn rating_at(&self, world: u64, config: &GameActorConfig) -> u64 {
        if config.awakening.has_resonance_3() {
            return self.rating_micro;
        }
        let mut rating = self.rating_micro;
        let mut elapsed = world.saturating_sub(self.rating_updated_world_us);
        for tier in (0..5).rev() {
            let threshold = RATING_TIERS[tier] * 1_000_000;
            if rating < threshold {
                continue;
            }
            let rate = RATING_DECAY[tier];
            let until_lower = (rating - threshold).div_ceil(rate);
            let used = elapsed.min(until_lower);
            rating = rating.saturating_sub(used * rate);
            elapsed -= used;
        }
        rating
    }

    pub(crate) fn observe_rating(
        &self,
        ctx: &mut crate::runtime_api::inspection::EffectInspection<'_>,
    ) -> Result<(), String> {
        use ntesim_core::{
            buffs::dispatch::BuffRecipient::SelfActor, kernel::timing::ClockDomain::World,
        };
        if !ctx.config.awakening.has_effect(2) {
            return Ok(());
        }
        let world = ctx.state.mode_clock.relative_us();
        let tier = self.tier(world, ctx.config);
        let permanent = if ctx.config.awakening.has_resonance_3() {
            tier
        } else {
            0
        };
        let mut rating = self.rating_at(world, ctx.config);
        let mut time = ctx.state.current_time_us;
        let mut add = |percent: u64, deadline| {
            ctx.add(
                "exe.a2_rating",
                SelfActor,
                &[("atk_percent", ExactFraction::new(percent.into(), 100)?)],
                deadline,
            )
        };
        add(ATK_PERCENT[permanent], None)?;
        // A tier still applies at its exact threshold. Only the next microsecond
        // drops its contribution when decay lands exactly on the lower bound.
        for i in (permanent + 1..=tier).rev() {
            let threshold = RATING_TIERS[i] * 1_000_000;
            let rate = RATING_DECAY[i];
            let duration = (rating - threshold).div_ceil(rate);
            rating -= duration * rate;
            time = time.checked_add(duration).ok_or("rating decay overflow")?;
            let end = time
                .checked_add(u64::from(rating == threshold))
                .ok_or("rating deadline overflow")?;
            add(ATK_PERCENT[i] - ATK_PERCENT[i - 1], Some((World, end)))?;
        }
        Ok(())
    }

    pub(crate) fn rating(
        &self,
        world: u64,
        config: &GameActorConfig,
    ) -> Result<ExactFraction, String> {
        ExactFraction::new(self.rating_at(world, config).into(), 1_000_000)
    }

    fn tier(&self, world: u64, config: &GameActorConfig) -> usize {
        RATING_TIERS
            .partition_point(|threshold| threshold * 1_000_000 <= self.rating_at(world, config))
            .saturating_sub(1)
    }

    pub(crate) fn update_rating(&mut self, world: u64, config: &GameActorConfig, points: u64) {
        let factor = if config.awakening.has_resonance_6() {
            1_500_000
        } else {
            1_000_000
        };
        let cap = RATING_TIERS[if config.awakening.has_resonance_6() {
            5
        } else {
            4
        }];
        self.rating_micro = (self.rating_at(world, config) + points * factor).min(cap * 1_000_000);
        self.rating_updated_world_us = world;
    }

    pub(crate) fn lower_rating_after_incoming_hit(&mut self, world: u64, config: &GameActorConfig) {
        if config.awakening.has_resonance_3()
            || self
                .last_incoming_world_us
                .is_some_and(|last| world.saturating_sub(last) < 1_000_000)
        {
            return;
        }
        self.rating_micro = self.rating_at(world, config).saturating_sub(50_000_000);
        self.rating_updated_world_us = world;
        self.last_incoming_world_us = Some(world);
    }

    fn gain_frames(&mut self, world: u64, config: &GameActorConfig, raw_centi: u64) -> u64 {
        let old = self.frames_milli;
        self.frames_milli = (old + raw_centi * FRAME_MULTIPLIERS_TENTHS[self.tier(world, config)])
            .min(FRAME_CAP_CENTI * 10);
        self.frames_milli - old
    }

    fn spend_echo(&mut self, world: u64, config: &GameActorConfig) -> bool {
        if self.frames_milli < FRAME_COST_CENTI * 10 {
            return false;
        }
        self.frames_milli -= FRAME_COST_CENTI * 10;
        if config.awakening.has_effect(6) {
            self.update_rating(world, config, 100);
        }
        true
    }

    pub(crate) fn shader_remaining(&self, world: u64) -> u64 {
        self.shader_until_us.saturating_sub(world)
    }

    pub(super) fn shader_active(&self, world: u64) -> bool {
        self.shader_remaining(world) > 0
    }
}

pub(crate) fn is_echo(effect: &str) -> bool {
    matches!(effect, ECHO | SHOCKWAVE)
}

pub(crate) fn primary_packet(ability: &str) -> Option<&'static str> {
    Some(match ability {
        MELEE => NORMAL,
        SKILL => REDIRECT,
        BURST => ULTIMATE,
        SUPPORT_ABILITY => QTE,
        _ => return None,
    })
}

pub(crate) fn atk_percent(
    actor: &ActorRuntime,
    config: &GameActorConfig,
    world: u64,
) -> Result<ExactFraction, String> {
    let percent = if config.awakening.has_effect(2) {
        ATK_PERCENT[actor.character.exe()?.tier(world, config)]
    } else {
        0
    };
    ExactFraction::new(percent.into(), 100)
}

impl crate::characters::OwnerState for Box<State> {
    fn reset_chain_effects(&mut self) {
        self.riposte_until_world_us = 0;
    }

    fn pause_owner_action(
        &mut self,
        _owner: usize,
        _start: u64,
        duration: u64,
    ) -> Result<(), String> {
        if let Some(action) = &mut self.action {
            crate::simulation::timer_state::anchor(&mut action.start, duration)?;
        }
        Ok(())
    }
}
