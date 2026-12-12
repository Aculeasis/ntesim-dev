use crate::runtime_api::DamageContext;
use crate::simulation::ExactFraction;

pub(crate) fn max_hp_bonus(awakening: &ntesim_data::AwakeningSelection) -> crate::formula::Ratio {
    if awakening.has_effect(5) {
        crate::formula::Ratio {
            numerator: 1,
            denominator: 5,
        }
    } else {
        crate::formula::Ratio::zero()
    }
}

pub(crate) fn static_hp(
    awakening: &ntesim_data::AwakeningSelection,
) -> Option<crate::build::CharacterStaticHp> {
    let bonus = max_hp_bonus(awakening);
    (bonus.numerator != 0).then_some(crate::build::CharacterStaticHp {
        bonus,
        native_source: "1021AwakenEffect.json Effect5 / DT_EdgarEffectFigure Buff_Edgar_Star5_HPMaxUP",
        studio_source: "typed Rust Edgar owned_max_hp_bonus; Global Effect5 / Buff_Edgar_Star5_HPMaxUP",
        missing_base_hp: "Edgar A5 build requires base-HP provenance",
        settlement: "native build base HP, HP percent and flat contributions plus Edgar A5 in one additive percent settlement, rounded once to nearest integer, ties upward",
    })
}

pub(crate) fn validate_max_hp(
    base_hp: Option<u64>,
    hp_percent: crate::formula::Ratio,
    hp_flat: crate::formula::Ratio,
    static_hp: u64,
    initial_hp_max: u64,
    actor: &crate::simulation::state::ActorRuntime,
    awakening: &ntesim_data::AwakeningSelection,
) -> Result<(), String> {
    if max_hp_bonus(awakening).numerator == 0 {
        return Ok(());
    }
    let base_hp = base_hp.ok_or("Edgar A5 Burst requires base-HP provenance")?;
    ExactFraction::from_ratio(hp_percent)?
        .sub(ExactFraction::from_ratio(max_hp_bonus(awakening))?)
        .map_err(
            |_| "Edgar A5 MaxHP provenance mismatch: HP percent pool omits the A5 contribution",
        )?;
    let expected = crate::build::project_max_hp(base_hp, hp_percent, hp_flat)?;
    let expected_runtime = actor
        .hp_max_base
        .mul(ExactFraction::new(1, 1)?.add(actor.hp_max_static_bonus)?)?
        .round_u64()?
        .max(1);
    if static_hp != expected || initial_hp_max != expected || actor.hp_max != expected_runtime {
        return Err(format!(
            "Edgar A5 MaxHP provenance mismatch: expected {expected} (runtime {expected_runtime}), static HP {static_hp}, initial MaxHP {initial_hp_max}, runtime MaxHP {}",
            actor.hp_max
        ));
    }
    Ok(())
}

pub(crate) fn validate_burst_admission(
    config: &crate::simulation::GameActorConfig,
    actor: &crate::simulation::state::ActorRuntime,
    ability_id: &str,
) -> Result<(), String> {
    if ability_id == "GA_Edgar_UltraSkill" && config.awakening.has_effect(5) {
        validate_max_hp(
            config.static_stats.base_hp,
            config.static_stats.hp_percent,
            config.static_stats.hp_flat,
            config.static_stats.hp,
            config.initial_hp_max,
            actor,
            &config.awakening,
        )?;
    }
    Ok(())
}

pub(crate) const KEYS_CAPACITY: u32 = 3;

pub(crate) fn initial_keys(initial: Option<crate::formula::Ratio>) -> Result<u32, String> {
    let value = initial
        .map(ExactFraction::from_ratio)
        .transpose()?
        .unwrap_or_default();
    if value.denominator != 1 || value.numerator > u128::from(KEYS_CAPACITY) {
        return Err("Edgar Keys must be integral in 0..3.".into());
    }
    u32::try_from(value.numerator).map_err(|_| "Edgar initial Keys overflow".into())
}

#[derive(Clone, Debug, Default)]
pub(crate) struct State {
    pub(crate) clock: Option<Box<super::clock::Clock>>,
    pub(crate) riposte_ready: bool,
    pub(crate) dodge_immune_until_us: u64,
    pub(crate) out_of_combat: bool,
    pub(crate) key_ready_us: u64,
    pub(crate) field: Option<super::effects::Field>,
    pub(crate) pending_charge: Option<ntesim_core::kernel::state::ExactPool>,
    pub(crate) charge_guards_world_us: std::collections::BTreeMap<usize, u64>,
    pub(crate) normal_stage: usize,
    pub(crate) normal_started_us: Option<u64>,
    pub(crate) keys_of_truth: u32,
    pub(crate) finnegan_wake_until_us: u64,
    pub(crate) healing_generation: u64,
}

pub(crate) fn damage_bonus(
    ctx: &DamageContext<'_>,
    mut dmg_bonus: crate::runtime_api::HitModifiers,
) -> Result<crate::runtime_api::HitModifiers, String> {
    let actor_config = ctx.config;

    if actor_config.character_id != "character:1021" {
        return Ok(dmg_bonus);
    }

    // per 1021AwakenEffect.json / DT_EdgarEffectFigure.json Buff_Edgar_Star4_SkillDamUP = 0.50
    if actor_config.awakening.has_effect(4)
        && (ctx.ability_id == "GA_Edgar_Skill" || ctx.ability_id == "GE_Player_Edgar_Skill_Damage")
    {
        dmg_bonus = dmg_bonus.add_damage(ExactFraction::new(1, 2)?)?;
    }

    Ok(dmg_bonus)
}

impl crate::characters::OwnerState for State {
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
    fn resources(&self) -> crate::characters::ResourceSummaries {
        std::collections::BTreeMap::from([(
            "edgar.keys_of_truth".into(),
            ntesim_core::kernel::state::Pool::new(self.keys_of_truth.into(), 3)
                .expect("Edgar keys capped at three"),
        )])
    }
    fn fractional_resources(
        &self,
        _now_us: u64,
    ) -> Result<crate::characters::FractionalSummaries, String> {
        let mut summaries = std::collections::BTreeMap::new();
        if let Some(pool) = &self.pending_charge {
            summaries.insert("edgar.pending_charge".into(), pool.summary()?.into());
        }
        Ok(summaries)
    }
    fn deployment(&self, _now: u64) -> Option<(&'static str, u64)> {
        self.field.as_ref().map(|field| ("field", field.until))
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
            future(&mut self.key_ready_us, from, delta)?;
            future(&mut self.dodge_immune_until_us, from, delta)?;
        }
        if object {
            future(&mut self.finnegan_wake_until_us, from, delta)?;
        }
        if object && let Some(field) = &mut self.field {
            future(&mut field.until, from, delta)?;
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
