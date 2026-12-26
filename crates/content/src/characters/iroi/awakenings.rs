use crate::runtime_api::DamageContext;
use crate::simulation::ExactFraction;

#[derive(Clone, Debug, Default)]
pub(crate) struct State {
    pub(crate) clock: Option<Box<super::clock::Clock>>,
    pub(crate) native_dream: Option<Box<super::clock::burst::Dream>>,
    pub(crate) a2_cooldown_until_us: u64,
    pub(crate) a2_rng: Option<ntesim_core::kernel::rng::Rng>,
    pub(crate) normal_stage: usize,
    pub(crate) normal_started_us: Option<u64>,
    pub(crate) riposte_ready: bool,
    pub(crate) moon: ExactFraction,
    pub(crate) moon_overflow: ExactFraction,
    pub(crate) dream_active: bool,
    pub(crate) dream_is_ivory: bool,
    pub(crate) dream_generation: u64,
    pub(crate) dream_release_us: u64,
    pub(crate) dream_end_us: u64,
    pub(crate) revive_used_in_dream: bool,
    pub(crate) revived_ally: Option<usize>,
    pub(crate) off_field_since_world_us: Option<u64>,
    pub(crate) regressed_allies: std::collections::BTreeMap<usize, super::regression::Lamb>,
    pub(crate) lamb_generation: u64,
    pub(crate) moon_packets: std::collections::BTreeSet<String>,
    pub(crate) lamb_cooldowns: std::collections::BTreeMap<(usize, u8), u64>,
    pub(crate) bud_copy_ids: std::collections::VecDeque<u64>,
}

/// The team-wide R6 Crit DMG buff includes Iroi. The default packet bonus avoids double counting.
pub(crate) fn initialize_team_effect(
    config: &crate::simulation::GameActorConfig,
    actor_index: usize,
    buffs: &mut ntesim_core::buffs::dispatch::BuffManager,
) -> Result<(), String> {
    if config.character_id != "character:1075" {
        return Ok(());
    }
    let grant = |buffs: &mut ntesim_core::buffs::dispatch::BuffManager,
                 id: &str,
                 recipient: ntesim_core::buffs::dispatch::BuffRecipient,
                 modifier: (&str, crate::formula::Ratio)|
     -> Result<(), String> {
        buffs
            .apply_buff(
                ntesim_core::buffs::dispatch::BuffDefinition {
                    stacking_scope: ntesim_core::buffs::dispatch::BuffStackingScope::PerSource,
                    semantic_tags: Default::default(),
                    source_lifetime: ntesim_core::buffs::dispatch::BuffSourceLifetime::WhileAlive,
                    id: id.into(),
                    source: config.character_id.clone(),
                    recipient,
                    duration_us: None,
                    refresh_policy: ntesim_core::buffs::dispatch::RefreshPolicy::Disallow,
                    max_stacks: 1,
                    decay_policy: ntesim_core::buffs::dispatch::DecayPolicy::AllAtOnce,
                    stat_modifiers: std::collections::BTreeMap::from([(
                        modifier.0.into(),
                        modifier.1,
                    )]),
                },
                actor_index,
                0,
            )
            .map_err(|error| format!("Iroi team effect initialization failed: {error:?}"))
    };
    if config.awakening.has_resonance_6() {
        grant(
            buffs,
            "Buff_Oneiroi075_Level6_extra",
            ntesim_core::buffs::dispatch::BuffRecipient::TeamAll,
            (
                "crit_damage_bonus",
                crate::formula::Ratio {
                    numerator: 1,
                    denominator: 4,
                },
            ),
        )?;
    }
    if config.awakening.has_resonance_3() {
        grant(
            buffs,
            "Buff_Oneiroi075_Level2_Def",
            ntesim_core::buffs::dispatch::BuffRecipient::TeamAll,
            (
                "def_percent",
                crate::formula::Ratio {
                    numerator: 3,
                    denominator: 10,
                },
            ),
        )?;
    }
    if config.awakening.has_effect(3) {
        grant(
            buffs,
            "Buff_Oneiroi075_Level3",
            ntesim_core::buffs::dispatch::BuffRecipient::SpecificActor(actor_index),
            (
                "healing_bonus",
                crate::formula::Ratio {
                    numerator: 9,
                    denominator: 25,
                },
            ),
        )?;
    }
    Ok(())
}

pub(crate) fn is_lamb_ai_skill(effect: &str) -> bool {
    matches!(
        effect,
        "GE_Player_Oneiroi_GunAI_Skill1_Damage"
            | "GE_Player_Oneiroi_GunAI_Skill2_Damage"
            | "GE_Player_Oneiroi_SyringeAI_Skill1_Damage"
            | "GE_Player_Oneiroi_SyringeAI_Skill2_Damage"
            | "GE_Player_Oneiroi_TrumpetAI_Skill1_Damage"
            | "GE_Player_Oneiroi_TrumpetAI_Skill2_Damage"
    )
}

pub(crate) fn general_modifiers(
    config: &crate::simulation::GameActorConfig,
    actor: &crate::simulation::state::ActorRuntime,
    mut value: crate::runtime_api::HitModifiers,
) -> Result<crate::runtime_api::HitModifiers, String> {
    if config.awakening.has_resonance_6()
        && let Ok(state) = actor.character.iroi()
    {
        let count = state.regressed_allies.len().min(3) as u128;
        if count > 0 {
            let r6_bonus = ExactFraction::new(count * 15, 100)?;
            value = value.add_damage(r6_bonus)?;
        }
    }
    Ok(value)
}

/// A4 (`Trait: Retaliatory`) increases the ATK ratio of the six Regression lamb AI
/// Skill1/Skill2 packets by +30% of their base coefficient (`Calc_*AISheep_Skill*_AtkPerUP`).
pub(crate) fn damage_bonus(
    ctx: &DamageContext<'_>,
    mut dmg_bonus: crate::runtime_api::HitModifiers,
) -> Result<crate::runtime_api::HitModifiers, String> {
    if ctx.config.character_id == "character:1075" {
        if ctx.config.awakening.has_effect(4) && is_lamb_ai_skill(ctx.damage_effect_id) {
            dmg_bonus = dmg_bonus.modify_ratio(ExactFraction::new(3, 10)?)?;
        }
        dmg_bonus = general_modifiers(ctx.config, ctx.actor, dmg_bonus)?;
    }
    Ok(dmg_bonus)
}

pub(crate) fn crit_rate_bonus(
    ctx: &crate::runtime_api::CriticalContext<'_>,
) -> Result<ExactFraction, String> {
    if ctx.config.character_id == "character:1075"
        && ctx.config.awakening.has_resonance_6()
        && let Ok(state) = ctx.actor.character.iroi()
    {
        let count = state.regressed_allies.len().min(3) as u128;
        if count > 0 {
            return ExactFraction::new(count * 5, 100);
        }
    }
    ExactFraction::new(0, 1)
}

impl State {
    pub(super) fn preparing_dream(&self) -> bool {
        self.native_dream
            .as_ref()
            .is_some_and(|dream| dream.pending)
    }
}

impl crate::characters::OwnerState for State {
    fn cinematic_clock(&self) -> Option<&ntesim_core::kernel::timing::HitlagTracker> {
        Some(&self.clock.as_ref()?.lag)
    }
    fn reset_chain_effects(&mut self) {
        self.riposte_ready = false;
    }
    fn normal_stage(&self, now: u64) -> Option<usize> {
        if self.clock.is_some() {
            Some(crate::characters::normal::at_boundary(
                self.normal_stage,
                self.normal_started_us,
                now,
            ))
        } else {
            None
        }
    }
    fn deployment(&self, now: u64) -> Option<(&'static str, u64)> {
        (self.dream_active && self.dream_release_us <= now).then_some(("dream", self.dream_end_us))
    }
    fn expire_bud_copy(&mut self, id: u64) {
        self.bud_copy_ids.retain(|bud| *bud != id);
    }

    fn pause_owner_timers(
        &mut self,
        from: u64,
        delta: u64,
        world: bool,
        object: bool,
    ) -> Result<(), String> {
        use crate::simulation::timer_state::{anchor, future};

        if world {
            future(&mut self.a2_cooldown_until_us, from, delta)?;
            for deadline in self.lamb_cooldowns.values_mut() {
                future(deadline, from, delta)?;
            }
        }
        if object {
            future(&mut self.dream_end_us, from, delta)?;
        }
        if object && self.dream_active && !self.preparing_dream() {
            anchor(&mut self.dream_release_us, delta)?;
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

    fn before_action_pause(&mut self, start: u64, duration: u64) -> Result<(), String> {
        // After release the object clock has already shifted the anchor.
        // A long cinematic can move that anchor past the start of this step.
        if self.preparing_dream() {
            crate::simulation::timer_state::shift_runtime_deadline(
                &mut self.dream_release_us,
                start,
                duration,
            )?;
        }
        Ok(())
    }
}
