use crate::runtime_api::CastContext;

#[derive(Clone, Debug, Default)]
pub(crate) struct State {
    pub(crate) riposte_ready: bool,
    pub(crate) marks: std::collections::BTreeMap<usize, super::effects::Mark>,
    pub(crate) transfers: std::collections::BTreeMap<String, super::effects::Transfer>,
    pub(crate) mark_generation: u64,
    pub(crate) membership: Option<Box<super::stats::Membership>>,
    pub(crate) out_of_combat: bool,
    pub(crate) clock: Option<Box<super::clock::Clock>>,
    pub(crate) normal_stage: usize,
    pub(crate) normal_started_us: Option<u64>,
    pub(crate) lilith_until_us: Option<u64>,
    pub(crate) lilith_stage: usize,
    pub(crate) high_q: bool,
}

pub(crate) fn validate_admission(
    config: &crate::simulation::GameActorConfig,
    actor: &crate::simulation::state::ActorRuntime,
    ability_id: &str,
    packet_effect: &str,
    time_us: u64,
) -> Result<(), String> {
    if config.character_id != "character:1039" {
        return Ok(());
    }
    let state = match &actor.character {
        crate::characters::RuntimeState::Fadia(state) => state,
        _ => return Err("Fadia runtime extension unavailable".into()),
    };
    if state.out_of_combat {
        return Err("Fadia action requires being in combat".into());
    }
    super::clock::validate_live(state, ability_id, packet_effect, time_us)
}

pub(crate) fn on_cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
    super::clock::cast(ctx)
}

impl crate::characters::OwnerState for State {
    fn normal_stage(&self, now: u64) -> Option<usize> {
        if self.lilith_until_us.is_some_and(|end| now < end) {
            Some(self.lilith_stage)
        } else {
            None
        }
    }

    fn pause_owner_timers(
        &mut self,
        from: u64,
        delta: u64,
        world: bool,
        _object: bool,
    ) -> Result<(), String> {
        use crate::simulation::timer_state::future;

        if world && let Some(deadline) = &mut self.lilith_until_us {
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
