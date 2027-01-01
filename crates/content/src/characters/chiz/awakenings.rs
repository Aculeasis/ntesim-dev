#[derive(Clone, Debug, Default)]
pub(crate) struct State {
    pub(crate) grain: Option<ntesim_core::kernel::state::ExactPool>,
    pub(crate) normal_stage: usize,
    pub(crate) normal_started_us: Option<u64>,
    pub(crate) grain_inputs: std::collections::BTreeSet<(usize, super::resource::GrantKey)>,
    pub(crate) hoarding_active: bool,
    pub(crate) clock: Option<Box<super::clock::Clock>>,
    pub(crate) finance: Option<Box<super::finance::State>>,
    pub(super) companions: super::grouped::Ledgers,
    pub(crate) pressed: Option<Box<super::pressed::State>>,
    pub(crate) riposte_ready: bool,
    pub(crate) barren: super::barren::State,
    pub(crate) out_of_combat: bool,
    pub(crate) battle_entries: std::collections::BTreeSet<usize>,
}

impl crate::characters::OwnerState for State {
    fn cinematic_clock(&self) -> Option<&ntesim_core::kernel::timing::HitlagTracker> {
        Some(&self.clock.as_ref()?.tracker)
    }
    fn resources(&self, out: &mut crate::characters::ResourceSummaries) {
        let Some(pressed) = &self.pressed else {
            out.clear();
            return;
        };
        crate::characters::state::write_resources(
            out,
            [("chiz.skill_stocks", pressed.stocks.clone())],
        );
    }
    fn fractional_resources(
        &self,
        _now_us: u64,
        out: &mut crate::characters::FractionalSummaries,
    ) -> Result<(), String> {
        super::resource::write_summary(self, out)
    }

    fn pause_owner_timers(
        &mut self,
        from: u64,
        delta: u64,
        world: bool,
        _object: bool,
    ) -> Result<(), String> {
        if world {
            crate::simulation::timer_state::future(&mut self.barren.tap_until, from, delta)?;
            if let Some(finance) = &mut self.finance {
                finance.pause_world(from, delta)?;
            }
            if let Some(pressed) = &mut self.pressed {
                pressed.pause_world(from, delta)?;
            }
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
