//! Finite replay montage state is independent of the real owner's current
//! action. Resource, form, buff and deployed-producer state stays on the owner.
use super::RuntimeState;
#[derive(Clone, Debug)]
pub(crate) enum ReplayClock {
    Akane(Option<super::akane::clock::Clock>),
    Elyms(Option<super::elyms::clock::Clock>),
    Exe(super::exe::FiniteAction),
    Mint(Option<Box<super::mint::clock::Clock>>),
    Nanally(super::nanally::clock::Clock),
    Nitsa(super::nitsa::timing::State),
    Iroi(Option<Box<super::iroi::clock::Clock>>),
    Daffodil(Option<Box<super::daffodil::clock::Clock>>),
    Edgar(Option<Box<super::edgar::clock::Clock>>),
    Blackbird(super::blackbird::clock::State),
    Haniel(Option<Box<super::haniel::clock::Clock>>),
    Fadia(Option<Box<super::fadia::clock::Clock>>),
    Zankou(Option<super::zankou::clock::Clock>),
    Hathor(Option<Box<super::hathor::clock::Clock>>),
    Baicang(Box<super::baicang::clock::State>),
    Chiz {
        clock: Option<Box<super::chiz::clock::Clock>>,
        pressed: Option<super::chiz::pressed::FiniteClock>,
    },
    Chaos(Option<super::chaos::clock::Clock>),
}
impl ReplayClock {
    pub(crate) fn take(state: &mut RuntimeState) -> Option<Self> {
        match state {
            RuntimeState::Akane(state) => Some(Self::Akane(state.clock.take())),
            RuntimeState::Elyms(state) => Some(Self::Elyms(state.clock.take())),
            RuntimeState::Exe(state) => Some(Self::Exe(state.take_finite())),
            RuntimeState::Mint(state) => Some(Self::Mint(std::mem::take(&mut state.clock))),
            RuntimeState::Nanally(state) => Some(Self::Nanally(std::mem::take(&mut state.clock))),
            RuntimeState::Nitsa(state) => Some(Self::Nitsa(std::mem::take(&mut state.timing))),
            RuntimeState::Iroi(state) => Some(Self::Iroi(std::mem::take(&mut state.clock))),
            RuntimeState::Daffodil(state) => Some(Self::Daffodil(std::mem::take(&mut state.clock))),
            RuntimeState::Edgar(state) => Some(Self::Edgar(std::mem::take(&mut state.clock))),
            RuntimeState::Blackbird(state) => {
                Some(Self::Blackbird(std::mem::take(&mut state.clock)))
            }
            RuntimeState::Haniel(state) => Some(Self::Haniel(std::mem::take(&mut state.clock))),
            RuntimeState::Fadia(state) => Some(Self::Fadia(std::mem::take(&mut state.clock))),
            RuntimeState::Zankou(state) => Some(Self::Zankou(std::mem::take(&mut state.clock))),
            RuntimeState::Hathor(state) => Some(Self::Hathor(std::mem::take(&mut state.clock))),
            RuntimeState::Baicang(state) => Some(Self::Baicang(std::mem::take(&mut state.clock))),
            RuntimeState::Chiz(state) => Some(Self::Chiz {
                clock: std::mem::take(&mut state.clock),
                pressed: state.pressed.as_mut().map(|pressed| pressed.take_finite()),
            }),
            RuntimeState::Chaos(state) => Some(Self::Chaos(std::mem::take(&mut state.clock))),
            _ => None,
        }
    }
    pub(crate) fn restore(self, state: &mut RuntimeState) {
        match (self, state) {
            (Self::Akane(clock), RuntimeState::Akane(state)) => state.clock = clock,
            (Self::Elyms(clock), RuntimeState::Elyms(state)) => state.clock = clock,
            (Self::Exe(action), RuntimeState::Exe(state)) => state.restore_finite(action),
            (Self::Mint(clock), RuntimeState::Mint(state)) => state.clock = clock,
            (Self::Nanally(clock), RuntimeState::Nanally(state)) => state.clock = clock,
            (Self::Nitsa(clock), RuntimeState::Nitsa(state)) => state.timing = clock,
            (Self::Iroi(clock), RuntimeState::Iroi(state)) => state.clock = clock,
            (Self::Daffodil(clock), RuntimeState::Daffodil(state)) => state.clock = clock,
            (Self::Edgar(clock), RuntimeState::Edgar(state)) => state.clock = clock,
            (Self::Blackbird(clock), RuntimeState::Blackbird(state)) => state.clock = clock,
            (Self::Haniel(clock), RuntimeState::Haniel(state)) => state.clock = clock,
            (Self::Fadia(clock), RuntimeState::Fadia(state)) => state.clock = clock,
            (Self::Zankou(clock), RuntimeState::Zankou(state)) => state.clock = clock,
            (Self::Hathor(clock), RuntimeState::Hathor(state)) => state.clock = clock,
            (Self::Baicang(clock), RuntimeState::Baicang(state)) => state.clock = clock,
            (Self::Chiz { clock, pressed }, RuntimeState::Chiz(state)) => {
                state.clock = clock;
                if let Some(pressed) = pressed {
                    state
                        .pressed
                        .as_mut()
                        .expect("persistent Chiz stock account")
                        .restore_finite(pressed);
                }
            }
            (Self::Chaos(clock), RuntimeState::Chaos(state)) => state.clock = clock,
            _ => unreachable!("replay clock owner changed character"),
        }
    }
    pub(crate) fn freeze(&mut self, owner: usize, start: u64, duration: u64) -> Result<(), String> {
        match self {
            Self::Akane(clock) => {
                if let Some(clock) = clock {
                    clock.global_freeze(owner, start, duration)?;
                }
            }
            Self::Elyms(clock) => {
                if let Some(clock) = clock {
                    clock.global_freeze(owner, start, duration)?;
                }
            }
            Self::Exe(action) => action.freeze(duration)?,
            Self::Mint(clock) => {
                if let Some(clock) = clock {
                    clock.global_freeze(owner, start, duration)?;
                }
            }
            Self::Nanally(clock) => clock.global_freeze(owner, start, duration)?,
            Self::Nitsa(clock) => clock.freeze(owner, start, duration)?,
            Self::Iroi(clock) => {
                if let Some(clock) = clock {
                    clock.global_freeze(owner, start, duration)?;
                }
            }
            Self::Daffodil(clock) => {
                if let Some(clock) = clock {
                    clock.global_freeze(owner, start, duration)?;
                }
            }
            Self::Edgar(clock) => {
                if let Some(clock) = clock {
                    clock.global_freeze(owner, start, duration)?;
                }
            }
            Self::Blackbird(clock) => clock.global_freeze(owner, start, duration)?,
            Self::Haniel(clock) => {
                if let Some(clock) = clock {
                    clock.global_freeze(owner, start, duration)?;
                }
            }
            Self::Fadia(clock) => {
                if let Some(clock) = clock {
                    clock.global_freeze(owner, start, duration)?;
                }
            }
            Self::Zankou(clock) => {
                if let Some(clock) = clock {
                    clock.global_freeze(owner, start, duration)?;
                }
            }
            Self::Hathor(clock) => {
                if let Some(clock) = clock {
                    clock.global_freeze(owner, start, duration)?;
                }
            }
            Self::Baicang(clock) => clock.global_freeze(owner, start, duration)?,
            Self::Chiz { clock, pressed } => {
                if let Some(clock) = clock {
                    clock.global_freeze(owner, start, duration)?;
                }
                if let Some(pressed) = pressed {
                    pressed.freeze(owner, start, duration)?;
                }
            }
            Self::Chaos(clock) => {
                if let Some(clock) = clock {
                    clock.global_freeze(owner, start, duration)?;
                }
            }
        }
        Ok(())
    }
}

use crate::simulation::state::GameSimulatorState;
/// Virtual actions retain ordinary source effects, while their finite montage
/// state and admission controls are independent of the real owner's action.
pub(crate) struct ReplayControl {
    clock: Option<ReplayClock>,
    locked_until_us: u64,
    switch_action_locked_until_us: u64,
    last_action_start_us: u64,
    cooldowns: ntesim_core::kernel::timing::ProjectedDeadlines<String>,
    chain: Option<(usize, Option<u64>)>,
    owner_switch_gate: Option<u64>,
}
impl ReplayControl {
    pub(crate) fn begin_cast(actor: &mut crate::simulation::state::ActorRuntime) -> Self {
        let saved = Self::suspend(actor);
        // These kits require an initialized clock before the first cast.
        // Later callbacks resume the clock saved for this recording.
        match &mut actor.character {
            RuntimeState::Akane(state) => state.clock = Some(Default::default()),
            RuntimeState::Elyms(state) => state.clock = Some(Default::default()),
            RuntimeState::Chaos(state) => state.clock = Some(Default::default()),
            RuntimeState::Chiz(state) => state.clock = Some(Box::default()),
            RuntimeState::Edgar(state) => state.clock = Some(Box::default()),
            RuntimeState::Fadia(state) => state.clock = Some(Box::default()),
            RuntimeState::Haniel(state) => state.clock = Some(Box::default()),
            RuntimeState::Hathor(state) => state.clock = Some(Box::default()),
            _ => {}
        }
        saved
    }
    fn suspend(actor: &mut crate::simulation::state::ActorRuntime) -> Self {
        Self {
            clock: ReplayClock::take(&mut actor.character),
            locked_until_us: actor.locked_until_us,
            switch_action_locked_until_us: actor.switch_action_locked_until_us,
            last_action_start_us: actor.last_action_start_us,
            cooldowns: actor.ability_cooldowns.clone(),
            chain: actor
                .character
                .normal_chain_fields()
                .map(|(stage, start)| (*stage, *start)),
            owner_switch_gate: match &actor.character {
                RuntimeState::Blackbird(s) => Some(s.qte_switch_until_us),
                RuntimeState::Chaos(s) => Some(s.burst_switch_until_us),
                _ => None,
            },
        }
    }
    fn restore(self, actor: &mut crate::simulation::state::ActorRuntime) -> Option<ReplayClock> {
        let replay = ReplayClock::take(&mut actor.character);
        if let Some(clock) = self.clock {
            clock.restore(&mut actor.character);
        }
        actor.locked_until_us = self.locked_until_us;
        actor.switch_action_locked_until_us = self.switch_action_locked_until_us;
        actor.last_action_start_us = self.last_action_start_us;
        actor.ability_cooldowns = self.cooldowns;
        match (&mut actor.character, self.owner_switch_gate) {
            (RuntimeState::Blackbird(s), Some(gate)) => s.qte_switch_until_us = gate,
            (RuntimeState::Chaos(s), Some(gate)) => s.burst_switch_until_us = gate,
            _ => {}
        }
        if let Some((stage, start)) = self.chain
            && let Some((target_stage, target_start)) = actor.character.normal_chain_fields()
        {
            *target_stage = stage;
            *target_start = start;
        }
        replay
    }
}

pub(crate) fn begin_callback(
    state: &mut GameSimulatorState,
    context: ntesim_core::kernel::timing::PauseOwner,
) -> ReplayControl {
    let saved = ReplayControl::suspend(&mut state.actors[context.owner]);
    if let Some(clock) = state.replay_clocks.remove(&context) {
        clock.restore(&mut state.actors[context.owner].character);
    }
    saved
}
pub(crate) fn finish_callback(
    state: &mut GameSimulatorState,
    queue: &crate::simulation::timer_queue::EventQueue,
    context: ntesim_core::kernel::timing::PauseOwner,
    control: ReplayControl,
) {
    if let Some(clock) = control.restore(&mut state.actors[context.owner])
        && queue.has_replay(context)
    {
        state.replay_clocks.insert(context, clock);
    }
}
