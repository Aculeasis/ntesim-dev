use crate::runtime_api::DamageContext;
use crate::runtime_api::{HitModifiers, RecipientContext};
use crate::simulation::ExactFraction;
use crate::simulation::timer_queue::CastId;

const ETD4_ATK: ExactFraction = ExactFraction {
    numerator: 1,
    denominator: 5,
};
const A2_ATK_PER_WORD: ExactFraction = ExactFraction {
    numerator: 3,
    denominator: 50,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WordType {
    Silence,
    Objurgate,
    Bless,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct StoredWord {
    pub(crate) word_type: WordType,
    pub(crate) target_index: usize,
    pub(crate) born_us: u64,
    pub(crate) expiry_us: u64,
    pub(crate) generation: u64,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct State {
    pub(crate) domain_start_us: u64,
    pub(crate) domain_until_us: u64,
    pub(crate) normal_stage: usize,
    pub(crate) normal_started_us: Option<u64>,
    pub(crate) domain_generation: u64,

    // Phase 2 additions
    pub(crate) normal_word_counter: u32,
    pub(crate) word_generation_counter: u64,
    pub(crate) stored_words: Vec<StoredWord>,
    pub(crate) a1_silence_stacks: u32,
    pub(crate) a1_objurgate_credits: u32,
    pub(crate) a2_stack_expiries: Vec<u64>,
    pub(crate) fatal_hit_armed: bool,
    pub(crate) heavy_dodge_until_us: u64,
    pub(crate) cancel_window: Option<super::cancel::Window>,
    pub(crate) clock: Box<super::clock::State>,
    pub(crate) skia_assist_until_us: u64,
    pub(crate) entry_jump_pending: bool,
    pub(crate) fatal_hit_debt_total: u64,
    pub(crate) derived_skill_stage: u32,
    pub(crate) derived_skill_stage_expires_at_us: u64,
    pub(crate) riposte_ready: bool,
    pub(crate) skill_stacks_by_command: std::collections::BTreeMap<usize, u32>,
    pub(crate) connected_commands: std::collections::BTreeSet<CastId>,
}

pub(crate) fn source_atk_percent(
    config: &crate::simulation::GameActorConfig,
    actor: &crate::simulation::state::ActorRuntime,
    now: u64,
) -> Result<ExactFraction, String> {
    let crate::characters::RuntimeState::Baicang(state) = &actor.character else {
        return ExactFraction::new(0, 1);
    };
    let base = if super::etd::has_passive(config) {
        ETD4_ATK
    } else {
        ExactFraction::new(0, 1)?
    };
    let stacks = if config.awakening.has_effect(2) {
        state
            .a2_stack_expiries
            .iter()
            .filter(|&&expiry| expiry > now)
            .count() as u128
    } else {
        0
    };
    base.add(A2_ATK_PER_WORD.mul(ExactFraction::new(stacks, 1)?)?)
}

fn apply_word_skill_bonus(
    ctx: &DamageContext<'_>,
    state: &State,
    is_skill: bool,
    mut dmg_bonus: HitModifiers,
) -> Result<HitModifiers, String> {
    if is_skill && ctx.config.awakening.has_effect(1) {
        let stacks = u128::from(
            *state
                .skill_stacks_by_command
                .get(&ctx.command_index)
                .unwrap_or(&0),
        );
        let bonus = ExactFraction::new(stacks * 3, 10)?;
        dmg_bonus = dmg_bonus.add_damage(bonus)?;
    }

    Ok(dmg_bonus)
}

pub(crate) fn damage_bonus(
    ctx: &DamageContext<'_>,
    dmg_bonus: HitModifiers,
) -> Result<HitModifiers, String> {
    let actor_config = ctx.config;

    if actor_config.character_id != "character:1023" {
        return Ok(dmg_bonus);
    }

    let is_skill = ctx
        .action_metadata
        .categories
        .contains(&crate::simulation::metadata::ActionCategory::Skill);

    if let crate::characters::RuntimeState::Baicang(state) = &ctx.actor.character {
        let bonus =
            dmg_bonus.add_atk_percent(source_atk_percent(actor_config, ctx.actor, ctx.time_us)?)?;
        apply_word_skill_bonus(ctx, state, is_skill, bonus)
    } else {
        Ok(dmg_bonus)
    }
}

/// Individual node Effect6: per 1023AwakenEffect.json / DT_CangEffectFigure.json Buff_Cang023_Level6_CritAdd = 0.30.
pub(crate) fn crit_rate_bonus(
    ctx: &crate::runtime_api::CriticalContext<'_>,
) -> Result<ExactFraction, String> {
    if ctx.config.character_id != "character:1023" {
        return ExactFraction::new(0, 1);
    }

    let has_domain = matches!(
        &ctx.actor.character,
        crate::characters::RuntimeState::Baicang(state) if state.domain_start_us <= ctx.time_us && state.domain_until_us > ctx.time_us
    );

    if ctx.config.awakening.has_effect(6) && has_domain {
        ExactFraction::new(3, 10)
    } else {
        ExactFraction::new(0, 1)
    }
}

pub(crate) fn recipient_modifiers(
    ctx: &RecipientContext<'_>,
    value: &mut HitModifiers,
) -> Result<(), String> {
    let active = matches!(
        &ctx.source_actor.character,
        crate::characters::RuntimeState::Baicang(state)
            if ctx.source_actor.hp > 0 && state.domain_start_us <= ctx.time_us && state.domain_until_us > ctx.time_us
    );
    // Milestone resonance_6 (Buff_Cang023_Level6_Extra_TeamAtkUP = 0.20):
    // activates at 6 total selected awakenings (distinct from individual node Effect6).
    if ctx.source_config.awakening.has_resonance_6() && active {
        value.atk_percent = value.atk_percent.add(ExactFraction::new(1, 5)?)?;
    }
    Ok(())
}

pub(crate) fn observe_effects(
    ctx: &mut crate::runtime_api::inspection::EffectInspection<'_>,
) -> Result<(), String> {
    use ntesim_core::{buffs::dispatch::BuffRecipient, kernel::timing::ClockDomain};
    let crate::characters::RuntimeState::Baicang(state) = &ctx.actor.character else {
        return Ok(());
    };
    let now = ctx.state.current_time_us;
    let passive = if super::etd::has_passive(ctx.config) {
        ETD4_ATK
    } else {
        ExactFraction::new(0, 1)?
    };
    ctx.add(
        "baicang.etd4",
        BuffRecipient::SelfActor,
        &[("atk_percent", passive)],
        None,
    )?;
    if ctx.config.awakening.has_effect(2) {
        for &until in &state.a2_stack_expiries {
            ctx.add(
                "baicang.a2_word",
                BuffRecipient::SelfActor,
                &[("atk_percent", A2_ATK_PER_WORD)],
                Some((ClockDomain::World, until)),
            )?;
        }
    }
    ctx.add(
        "baicang.a6_domain",
        BuffRecipient::SelfActor,
        &[("crit_rate_bonus", crit_rate_bonus(&ctx.critical())?)],
        Some((ClockDomain::ObjectLifetime, state.domain_until_us)),
    )?;
    if state.domain_start_us <= now {
        let team = ctx.team_modifiers()?;
        ctx.add(
            "baicang.r6_domain",
            BuffRecipient::TeamAll,
            &[("atk_percent", team.atk_percent)],
            Some((ClockDomain::ObjectLifetime, state.domain_until_us)),
        )?;
    }
    Ok(())
}

impl crate::characters::OwnerState for State {
    fn cinematic_clock(&self) -> Option<&ntesim_core::kernel::timing::HitlagTracker> {
        Some(&self.clock.tracker)
    }
    fn reset_chain_effects(&mut self) {
        self.riposte_ready = false;
        self.heavy_dodge_until_us = 0;
    }
    fn normal_stage(&self, now: u64) -> Option<usize> {
        Some(super::skill::next_normal_stage(self, now))
    }
    fn normal_recheck(&self, now: u64, _: Option<u64>) -> Option<u64> {
        let (open, close, _) = super::clock::branch_continuation(self)?;
        [open, close].into_iter().find(|&time| time > now)
    }
    fn deployment(&self, now: u64) -> Option<(&'static str, u64)> {
        (self.domain_start_us <= now).then_some(("domain", self.domain_until_us))
    }

    fn pause_owner_timers(
        &mut self,
        from: u64,
        delta: u64,
        world: bool,
        object: bool,
    ) -> Result<(), String> {
        use crate::simulation::timer_state::{anchor, future};

        if object && self.domain_until_us > from {
            anchor(&mut self.domain_start_us, delta)?;
        }
        if world {
            for word in &mut self.stored_words {
                future(&mut word.expiry_us, from, delta)?;
            }
            for deadline in &mut self.a2_stack_expiries {
                future(deadline, from, delta)?;
            }
        }
        if object {
            future(&mut self.domain_until_us, from, delta)?;
        }
        if world {
            future(&mut self.heavy_dodge_until_us, from, delta)?;
        }
        if world {
            future(&mut self.skia_assist_until_us, from, delta)?;
        }
        if world {
            future(&mut self.derived_skill_stage_expires_at_us, from, delta)?;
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
