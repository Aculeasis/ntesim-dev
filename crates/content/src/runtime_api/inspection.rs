//! Presentation-only observations of bonuses computed outside managed modifiers.
use crate::simulation::{
    ExactFraction, GameActorConfig, GameEffectObservation, GameScenarioRequest,
    state::{ActorRuntime, GameSimulatorState},
};
use ntesim_core::buffs::dispatch::{ActiveBuffInstance, BuffRecipient};
use ntesim_core::kernel::timing::ClockDomain;

pub(crate) struct EffectInspection<'a> {
    pub(crate) state: &'a GameSimulatorState,
    pub(crate) config: &'a GameActorConfig,
    pub(crate) actor: &'a ActorRuntime,
    pub(crate) slot: usize,
    pub(crate) effects: Vec<GameEffectObservation>,
}

impl<'a> EffectInspection<'a> {
    pub(crate) fn collect(
        state: &'a GameSimulatorState,
        request: &'a GameScenarioRequest,
        slot: usize,
    ) -> Result<Vec<GameEffectObservation>, String> {
        let mut ctx = Self {
            state,
            config: &request.actors[slot],
            actor: &state.actors[slot],
            slot,
            effects: Vec::new(),
        };
        crate::characters::inspection::observe(&mut ctx)?;
        crate::gear::source_stats::observe_effects(&mut ctx)?;
        Ok(ctx.effects)
    }

    pub(crate) fn critical(&self) -> super::CriticalContext<'_> {
        super::CriticalContext {
            config: self.config,
            actor: self.actor,
            time_us: self.state.current_time_us,
            target_count: self.state.living_target_count(),
            packet: None,
        }
    }

    pub(crate) fn team_modifiers(&self) -> Result<super::HitModifiers, String> {
        let mut value = super::HitModifiers::new(ExactFraction::new(0, 1)?)?;
        crate::characters::team::modifiers(
            &super::RecipientContext {
                source_index: self.slot,
                source_config: self.config,
                source_actor: self.actor,
                team_actors: &self.state.actors,
                time_us: self.state.current_time_us,
                target_count: self.state.living_target_count(),
                packet: None,
            },
            &mut value,
        )?;
        Ok(value)
    }

    pub(crate) fn add(
        &mut self,
        id: &str,
        recipient: BuffRecipient,
        modifiers: &[(&str, ExactFraction)],
        deadline: Option<(ClockDomain, u64)>,
    ) -> Result<(), String> {
        let now = self.state.current_time_us;
        if deadline.is_some_and(|(_, until)| until <= now) {
            return Ok(());
        }
        let modifiers = modifiers
            .iter()
            .filter(|(_, value)| !value.is_zero())
            .map(|(key, value)| ((*key).to_owned(), *value))
            .collect::<std::collections::BTreeMap<_, _>>();
        if modifiers.is_empty() {
            return Ok(());
        }
        let (clock_basis, expires_at_us) = match deadline {
            Some((basis, until)) => {
                let elapsed = self
                    .state
                    .mode_clock
                    .elapsed_us(basis)
                    .ok_or("missing effect observation clock")?;
                (
                    basis,
                    Some(
                        elapsed
                            .checked_add(until - now)
                            .ok_or("effect observation deadline overflow")?,
                    ),
                )
            }
            None => (ClockDomain::World, None),
        };
        self.effects.push(GameEffectObservation {
            id: id.into(),
            recipient,
            modifiers,
            clock_basis,
            expires_at_us,
            buff_instance_id: None,
            condition: None,
        });
        Ok(())
    }

    pub(crate) fn supplement(
        &mut self,
        buff: &ActiveBuffInstance,
        modifiers: &[(&str, ExactFraction)],
        condition: Option<crate::simulation::GameEffectCondition>,
    ) -> Result<(), String> {
        let before = self.effects.len();
        self.add(&buff.id, buff.recipient.clone(), modifiers, None)?;
        if let Some(effect) = self.effects.get_mut(before) {
            effect.buff_instance_id = Some(buff.instance_id);
            effect.condition = condition;
        }
        Ok(())
    }
}
