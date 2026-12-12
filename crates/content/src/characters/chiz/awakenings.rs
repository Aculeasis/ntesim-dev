use crate::runtime_api::DamageContext;
use crate::simulation::ExactFraction;

#[derive(Clone, Debug, Default)]
pub(crate) struct State {
    pub(crate) grain: Option<ntesim_core::kernel::state::ExactPool>,
    pub(crate) normal_stage: usize,
    pub(crate) normal_started_us: Option<u64>,
    pub(crate) grain_inputs: std::collections::BTreeSet<(usize, super::resource::GrantKey)>,
    pub(crate) hoarding_active: bool,
    pub(crate) clock: Option<Box<super::clock::Clock>>,
    pub(crate) finance: Option<Box<super::finance::State>>,
    pub(crate) pressed: Option<Box<super::pressed::State>>,
    pub(crate) riposte_ready: bool,
    pub(crate) barren: super::barren::State,
    pub(crate) out_of_combat: bool,
    pub(crate) battle_entries: std::collections::BTreeSet<usize>,
}

pub(crate) fn damage_bonus(
    ctx: &DamageContext<'_>,
    dmg_bonus: crate::runtime_api::HitModifiers,
) -> Result<crate::runtime_api::HitModifiers, String> {
    super::pressed::damage(ctx, dmg_bonus)
}
pub(crate) fn crit_bonus(ctx: &DamageContext<'_>) -> Result<ExactFraction, String> {
    if ctx.config.character_id != "character:1073" {
        return ExactFraction::new(0, 1);
    }
    ExactFraction::new(0, 1)
}

pub(crate) fn crit_rate_bonus(ctx: &DamageContext<'_>) -> Result<ExactFraction, String> {
    if ctx.config.character_id != "character:1073" {
        return ExactFraction::new(0, 1);
    }
    ExactFraction::new(0, 1)
}

pub(crate) fn defense_ignore(ctx: &DamageContext<'_>) -> Result<ExactFraction, String> {
    if ctx.config.character_id != "character:1073" {
        return ExactFraction::new(0, 1);
    }
    ExactFraction::new(0, 1)
}

impl crate::characters::OwnerState for State {
    fn resources(&self) -> crate::characters::ResourceSummaries {
        self.pressed
            .as_ref()
            .map_or_else(Default::default, |pressed| {
                std::collections::BTreeMap::from([(
                    "chiz.skill_stocks".into(),
                    pressed.stocks.clone(),
                )])
            })
    }
    fn fractional_resources(
        &self,
        _now_us: u64,
    ) -> Result<crate::characters::FractionalSummaries, String> {
        super::resource::summary(self)
    }

    fn pause_owner_timers(
        &mut self,
        from: u64,
        delta: u64,
        world: bool,
        _object: bool,
    ) -> Result<(), String> {
        if world && let Some(finance) = &mut self.finance {
            finance.pause_world(from, delta)?;
        }
        if world && let Some(pressed) = &mut self.pressed {
            pressed.pause_world(from, delta)?;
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
        if let Some(pressed) = &mut self.pressed {
            pressed.pause_action(owner, start, duration)?;
        }
        Ok(())
    }
}
