//! Nitsa's pending Skill sequence is separate from the stacks that survive departure.
use crate::runtime_api::{ActorHitContext, CallbackContext, CastContext};
use crate::simulation::{GameActorConfig, state::ActorRuntime};

pub(crate) mod allies;
mod effects;
pub(crate) mod kit;
pub(crate) mod reactions;
pub(crate) mod timing;

pub(crate) const ID: &str = "character:1078";
const SKILL: &str = "GA_Nitsa_Skill";
const INTO: &str = "GA_Nitsa_Super_Skill_Into";
const DREAD: &str = "GA_Nitsa_Super_Skill";
const BURST: &str = "GA_Nitsa_UltraSkill";
const CHECKMATE: &str = "GE_Player_Nitsa_SuperSkill_End_1_Damage";

#[derive(Clone, Debug, Default)]
pub(crate) struct State {
    pub(crate) normal_stage: usize,
    pub(crate) normal_started_us: Option<u64>,
    pub(crate) timing: timing::State,
    pub(crate) breakthrough: u8,
    pub(crate) skill_coordinate: usize,
    pub(crate) burst_coordinate: usize,
    pub(crate) reactions: reactions::State,
    pub(crate) thoughts: u8,
    pub(crate) dread_stage: u8,
    pub(crate) emotion: u8,
    pub(crate) reforged: Fragments,
    pub(crate) resolve: Fragments,
    pub(crate) burst_self: u8,
    pub(crate) burst_resolve: u8,
    checkmate: Option<(usize, u8)>,
    ultimate: Option<usize>,
    credited: std::collections::BTreeSet<String>,
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Fragments {
    count: u8,
    until_world_us: u64,
}

impl Fragments {
    pub(crate) fn at(self, world: u64) -> u8 {
        if world < self.until_world_us {
            self.count
        } else {
            0
        }
    }

    fn grant(&mut self, world: u64, amount: u8) -> u8 {
        let before = self.at(world);
        self.count = (before + amount).min(5);
        self.until_world_us = world.saturating_add(60_000_000);
        self.count - before
    }
}

fn initialize(config: &GameActorConfig, actor: &mut ActorRuntime) -> Result<(), String> {
    let tier = ntesim_data::skill_levels::breakthrough(
        ID,
        config.character_level,
        config.character_max_level,
    )?;
    let coordinate = |slot: usize, ability: &str| {
        crate::build::skill_levels::effective_skill_array_index(
            ntesim_data::skill_levels::frozen::tables(),
            ID,
            ability,
            config
                .talent_levels
                .map_or(config.purchased_skill_level, |levels| levels[slot]),
            tier,
            &config.awakening,
        )
    };
    let state = actor.character.nitsa_mut()?;
    state.breakthrough = tier as u8;
    state.skill_coordinate = coordinate(1, SKILL)? as usize;
    state.burst_coordinate = coordinate(2, BURST)? as usize;
    Ok(())
}

pub(crate) fn select_skill(state: &State) -> (&'static str, &'static str) {
    match state.dread_stage {
        1 => (DREAD, "GE_Player_Nitsa_Sup_Skill1_1_Damage"),
        2 => (DREAD, "GE_Player_Nitsa_Sup_Skill2_1_Damage"),
        3 => (DREAD, "GE_Player_Nitsa_Sup_Skill3_2_Damage"),
        _ if state.thoughts == 100 => (INTO, "GE_Player_Nitsa_Sup_Skill_2_Damage"),
        _ => (SKILL, "GE_Player_Nitsa_Skill1_1_Damage"),
    }
}

fn cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
    let state = ctx.actor.character.nitsa_mut()?;
    let world = ctx.world_time_us;
    if ctx.ability_id == BURST {
        state.burst_self = state.reforged.at(world);
        state.burst_resolve = state.resolve.at(world);
        state.ultimate = Some(ctx.command_index);
    }
    timing::cast(ctx)?;
    let state = ctx.actor.character.nitsa_mut()?;
    let mut buffs = effects::OwnerBuffs::new(ctx.buffs, ctx.actor_index, world);
    let awakening = &ctx.config.awakening;
    match ctx.ability_id {
        INTO => {
            state.thoughts = 0;
            state.dread_stage = 1;
            if state.breakthrough >= 4 {
                buffs.apply(effects::HYPEREMPATHY, 1)?;
            }
            if awakening.has_effect(6) {
                buffs.apply(effects::AWAKENING_SIX, 1)?;
            }
        }
        DREAD => {
            state.emotion = (state.emotion + 1).min(3);
            state.dread_stage = match state.dread_stage {
                1 => 2,
                2 => 3,
                _ => 0,
            };
        }
        "GA_Nitsa_Melee"
            if ctx
                .packet_metadata
                .is_some_and(|p| p.damage_effect_id == CHECKMATE) =>
        {
            state.checkmate = Some((ctx.command_index, state.emotion));
            for &effect in &effects::CHECKMATE[..usize::from(state.emotion)] {
                buffs.apply(effect, 1)?;
            }
        }
        BURST if awakening.has_resonance_6() => {
            buffs.apply(
                effects::ULTIMATE_CRIT,
                state.burst_self + state.burst_resolve,
            )?;
        }
        SKILL | "GA_Nitsa_QTE" if awakening.has_resonance_6() => {
            let gain = state.resolve.grant(world, 1);
            buffs.on_grant(ctx.config, gain)?;
        }
        _ => {}
    }
    Ok(())
}

fn on_hit(ctx: &mut ActorHitContext<'_>) -> Result<(), String> {
    timing::contact(ctx)?;
    if ctx.damage_effect_id == "GE_Player_Nitsa_UltraSkill_Damage1" {
        ctx.apply_control(crate::simulation::GameControlKind::Suppress, 3_000_000)?;
    }
    if ctx.applied_hp_loss == 0 || ctx.actor.hp == 0 {
        return Ok(());
    }
    // NitsaLogicObj binds these two maps by damage effect. Credit a contact
    // once, including when its first recipient was already defeated.
    let (gain, reduction_cs) = match ctx.damage_effect_id {
        "GE_Player_Nitsa_Melee1_1_Damage" => (1, 32),
        "GE_Player_Nitsa_Melee1_2_Damage" => (3, 89),
        "GE_Player_Nitsa_Melee2_1_Damage" => (2, 49),
        "GE_Player_Nitsa_Melee2_2_Damage" => (4, 115),
        "GE_Player_Nitsa_Melee3_1_Damage" => (1, 54),
        "GE_Player_Nitsa_Melee3_2_Damage" => (3, 73),
        "GE_Player_Nitsa_Melee3_3_Damage" => (4, 73),
        "GE_Player_Nitsa_Melee4_1_Damage" => (2, 117),
        "GE_Player_Nitsa_Melee4_2_Damage" => (2, 119),
        "GE_Player_Nitsa_Melee4_3_Damage" | "GE_Player_Nitsa_Melee4_4_Damage" => (1, 16),
        "GE_Player_Nitsa_Melee5_1_Damage" => (3, 118),
        "GE_Player_Nitsa_Melee5_2_Damage" => (7, 208),
        "GE_Player_Nitsa_PerfectEvadeAttack_Damage" => (8, 215),
        "GE_Player_Nitsa_AirAttack_Damage" => (2, 0),
        "GE_Player_Nitsa_Skill1_1_Damage" | "GE_Player_Nitsa_Skill1_2_Damage" => (7, 0),
        "GE_Player_Nitsa_Skill1_3_Damage" | "GE_Player_Nitsa_Skill1_4_Damage" => (8, 0),
        _ => return Ok(()),
    };
    let state = ctx.actor.character.nitsa_mut()?;
    if let Some(group) = ctx.packet_group_id
        && !state.credited.insert(group.into())
    {
        return Ok(());
    }
    state.thoughts = (state.thoughts + gain).min(100);
    if reduction_cs > 0
        && let Some(&due) = ctx.actor.ability_cooldowns.get(SKILL)
        && due > ctx.time_us
    {
        ctx.actor.ability_cooldowns.insert(
            SKILL.into(),
            due.saturating_sub(reduction_cs * 10_000).max(ctx.time_us),
        );
    }
    Ok(())
}

pub(crate) fn depart(ctx: &mut CallbackContext<'_>, owner: usize) -> Result<(), String> {
    ctx.state.actors[owner].character.nitsa_mut()?.dread_stage = 0;
    Ok(())
}

pub(crate) fn defeat(actor: &mut ActorRuntime) {
    if let Ok(state) = actor.character.nitsa_mut() {
        *state = State {
            breakthrough: state.breakthrough,
            skill_coordinate: state.skill_coordinate,
            burst_coordinate: state.burst_coordinate,
            ..Default::default()
        };
    }
}

fn battle_entry(ctx: &mut CallbackContext<'_>, owner: usize) -> Result<(), String> {
    let config = &ctx.request.actors[owner];
    let state = ctx.state.actors[owner].character.nitsa_mut()?;
    if config.awakening.has_effect(1) {
        state.thoughts = 100;
    }
    if config.awakening.has_resonance_3() {
        let world = ctx.state.mode_clock.relative_us();
        let gained = state.reforged.grant(world, 3) + state.resolve.grant(world, 3);
        effects::OwnerBuffs::new(&mut ctx.state.buffs, owner, world).on_grant(config, gained)?;
    }
    Ok(())
}

pub(crate) fn checkmate_debuff(ctx: &mut CallbackContext<'_>, owner: usize) -> Result<(), String> {
    let state = ctx.state.actors[owner].character.nitsa()?;
    let Some((_, stacks)) = state.checkmate else {
        return Ok(());
    };
    let world = ctx.state.mode_clock.relative_us();
    for (target, dummy) in ctx.state.targets.iter().enumerate() {
        if dummy.hp_current > 0 {
            for _ in 0..stacks {
                allies::reduce_resistance(&mut ctx.state.buffs, owner, target, world, false)?;
            }
        }
    }
    Ok(())
}

fn on_consumed(ctx: &mut CallbackContext<'_>, owner: usize, spent: u8) -> Result<(), String> {
    let config = &ctx.request.actors[owner];
    if spent > 0 && config.awakening.has_effect(5) {
        let world = ctx.state.mode_clock.relative_us();
        effects::OwnerBuffs::new(&mut ctx.state.buffs, owner, world)
            .apply(effects::DEFENSE, spent)?;
        let base = u128::from(config.static_stats.base_atk) * 3 * u128::from(spent);
        ctx.settle_healing(
            owner,
            owner,
            crate::simulation::ExactFraction::new(base, 1)?,
        )?;
    }
    Ok(())
}

pub(crate) fn finish(
    ctx: &mut CallbackContext<'_>,
    owner: usize,
    command: usize,
    checkmate: bool,
) -> Result<(), String> {
    let state = ctx.state.actors[owner].character.nitsa_mut()?;
    if checkmate {
        let Some((source, count)) = state.checkmate else {
            return Ok(());
        };
        if source != command {
            return Ok(());
        }
        state.checkmate = None;
        state.dread_stage = 0;
        let spent = count.min(state.emotion);
        state.emotion -= spent;
        let world = ctx.state.mode_clock.relative_us();
        let gain = state.resolve.grant(world, spent);
        effects::OwnerBuffs::new(&mut ctx.state.buffs, owner, world)
            .on_grant(&ctx.request.actors[owner], gain)?;
        on_consumed(ctx, owner, spent)?;
    } else if state.ultimate == Some(command) {
        state.ultimate = None;
        state.reforged = Fragments::default();
        state.resolve = Fragments::default();
        state.burst_self = 0;
        state.burst_resolve = 0;
    }
    Ok(())
}

pub(crate) fn grant_reforged(ctx: &mut CallbackContext<'_>, owner: usize) -> Result<(), String> {
    let world = ctx.state.mode_clock.relative_us();
    let gain = ctx.state.actors[owner]
        .character
        .nitsa_mut()?
        .reforged
        .grant(world, 1);
    effects::OwnerBuffs::new(&mut ctx.state.buffs, owner, world)
        .on_grant(&ctx.request.actors[owner], gain)
}

fn consume_background(ctx: &mut CallbackContext<'_>, owner: usize) -> Result<bool, String> {
    let state = ctx.state.actors[owner].character.nitsa_mut()?;
    if state.emotion == 0 || state.checkmate.is_some() {
        return Ok(false);
    }
    state.emotion -= 1;
    let world = ctx.state.mode_clock.relative_us();
    effects::OwnerBuffs::new(&mut ctx.state.buffs, owner, world).apply(effects::FRACTURED, 1)?;
    on_consumed(ctx, owner, 1)?;
    Ok(true)
}
