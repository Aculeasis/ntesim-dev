//! Presentation-only observations of bonuses computed outside managed modifiers.
use crate::simulation::{
    ExactFraction, GameActorConfig, GameEffectObservation, GameScenarioRequest, GameTargetReason,
    state::{ActorRuntime, GameSimulatorState},
};
use ntesim_core::buffs::dispatch::{ActiveBuffInstance, BuffDuration, BuffRecipient};
use ntesim_core::kernel::timing::ClockDomain;
use std::sync::Arc;

pub(crate) fn buff_deadline(buff: &ActiveBuffInstance) -> Option<(ClockDomain, u64)> {
    match buff.duration {
        BuffDuration::Permanent => None,
        BuffDuration::Timed { expires_at_us, .. } => Some((ClockDomain::World, expires_at_us)),
    }
}

pub(crate) struct EffectInspection<'a> {
    pub(crate) state: &'a GameSimulatorState,
    pub(crate) config: &'a GameActorConfig,
    pub(crate) actor: &'a ActorRuntime,
    pub(crate) slot: usize,
    effects: &'a mut Vec<Arc<GameEffectObservation>>,
    cursor: usize,
    changed: bool,
}

impl<'a> EffectInspection<'a> {
    pub(crate) fn update(
        state: &'a GameSimulatorState,
        request: &'a GameScenarioRequest,
        slot: usize,
        weapon_element_bonus: Option<ExactFraction>,
        effects: &'a mut Vec<Arc<GameEffectObservation>>,
    ) -> Result<bool, String> {
        let mut ctx = Self {
            state,
            config: &request.actors[slot],
            actor: &state.actors[slot],
            slot,
            effects,
            cursor: 0,
            changed: false,
        };
        crate::characters::inspection::observe(&mut ctx)?;
        crate::gear::source_stats::observe_effects(&mut ctx, weapon_element_bonus)?;
        Ok(ctx.finish())
    }

    fn finish(mut self) -> bool {
        self.changed |= self.cursor != self.effects.len();
        self.effects.truncate(self.cursor);
        self.changed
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

    /// Either status sustains the same bonus. Use the longer window and count it once.
    pub(crate) fn reaction_window(
        &self,
        index: usize,
        tags: [(&str, GameTargetReason); 2],
    ) -> Option<(GameTargetReason, Option<(ClockDomain, u64)>)> {
        self.state
            .buffs
            .target_instances(index)
            .filter_map(|status| {
                let (_, reason) = tags
                    .iter()
                    .find(|(tag, _)| status.semantic_tags.contains(*tag))?;
                Some((*reason, buff_deadline(status)))
            })
            .max_by_key(|(_, end)| end.map_or(u64::MAX, |(_, time)| time))
    }

    pub(crate) fn recipient_context(&self) -> super::RecipientContext<'_> {
        super::RecipientContext {
            source_index: self.slot,
            source_config: self.config,
            source_actor: self.actor,
            team_actors: &self.state.actors,
            time_us: self.state.current_time_us,
            target_count: self.state.living_target_count(),
            packet: None,
        }
    }

    pub(crate) fn team_modifiers(&self) -> Result<super::HitModifiers, String> {
        let mut value = super::HitModifiers::new(ExactFraction::new(0, 1)?)?;
        crate::characters::team::modifiers(&self.recipient_context(), &mut value)?;
        Ok(value)
    }

    pub(crate) fn add(
        &mut self,
        id: &str,
        recipient: BuffRecipient,
        modifiers: &[(&str, ExactFraction)],
        deadline: Option<(ClockDomain, u64)>,
    ) -> Result<(), String> {
        let deadline = deadline
            .map(|(basis, until)| self.clock_deadline(basis, until))
            .transpose()?;
        self.record(id, recipient, modifiers, deadline, None, None)
    }

    /// Convert a runtime timer stored in absolute time to its playback clock.
    pub(crate) fn clock_deadline(
        &self,
        basis: ClockDomain,
        until: u64,
    ) -> Result<(ClockDomain, u64), String> {
        let elapsed = self
            .state
            .mode_clock
            .elapsed_us(basis)
            .ok_or("missing effect observation clock")?;
        let remaining = until.saturating_sub(self.state.current_time_us);
        Ok((
            basis,
            elapsed
                .checked_add(remaining)
                .ok_or("effect observation deadline overflow")?,
        ))
    }

    /// A personal bonus for an eligible hit, never a modifier on the recipient's stats.
    pub(crate) fn against(
        &mut self,
        id: &str,
        target_index: usize,
        reason: crate::simulation::GameTargetReason,
        modifier: (&str, ExactFraction),
        deadline: Option<(ClockDomain, u64)>,
        instance: Option<u64>,
    ) -> Result<(), String> {
        self.record(
            id,
            BuffRecipient::SelfActor,
            &[modifier],
            deadline,
            instance,
            Some(crate::simulation::GameEffectCondition::Against {
                target_index,
                reason,
            }),
        )
    }

    fn record(
        &mut self,
        id: &str,
        recipient: BuffRecipient,
        modifiers: &[(&str, ExactFraction)],
        deadline: Option<(ClockDomain, u64)>,
        buff_instance_id: Option<u64>,
        condition: Option<crate::simulation::GameEffectCondition>,
    ) -> Result<(), String> {
        let deadline_only =
            modifiers.is_empty() && buff_instance_id.is_some() && deadline.is_some();
        if !deadline_only && modifiers.iter().all(|(_, value)| value.is_zero()) {
            return Ok(());
        }
        let (clock_basis, expires_at_us) = match deadline {
            Some((basis, until)) => {
                let elapsed = self
                    .state
                    .mode_clock
                    .elapsed_us(basis)
                    .ok_or("missing effect observation clock")?;
                if until <= elapsed {
                    return Ok(());
                }
                (basis, Some(until))
            }
            None => (ClockDomain::World, None),
        };
        let index = self.cursor;
        self.cursor += 1;
        if self.effects.get(index).is_some_and(|previous| {
            previous.id == id
                && previous.recipient == recipient
                && previous.clock_basis == clock_basis
                && previous.expires_at_us == expires_at_us
                && previous.buff_instance_id == buff_instance_id
                && previous.condition == condition
                && modifiers
                    .iter()
                    .filter(|(_, value)| !value.is_zero())
                    .all(|(key, value)| previous.modifiers.get(*key) == Some(value))
                && previous.modifiers.keys().all(|key| {
                    modifiers
                        .iter()
                        .any(|(name, value)| *name == key && !value.is_zero())
                })
        }) {
            return Ok(());
        }
        // Emitted frames share immutable rows until their full context changes.
        // Serde keeps the same object-valued wire representation.
        let next = Arc::new(GameEffectObservation {
            id: id.into(),
            recipient,
            modifiers: modifiers
                .iter()
                .filter(|(_, value)| !value.is_zero())
                .map(|(key, value)| ((*key).to_owned(), *value))
                .collect(),
            clock_basis,
            expires_at_us,
            buff_instance_id,
            condition,
        });
        if let Some(previous) = self.effects.get_mut(index) {
            *previous = next;
        } else {
            self.effects.reserve_exact(1);
            self.effects.push(next);
        }
        self.changed = true;
        Ok(())
    }

    pub(crate) fn shorten_status(
        &mut self,
        buff: &ActiveBuffInstance,
        deadline: (ClockDomain, u64),
    ) -> Result<(), String> {
        self.record(
            &buff.id,
            buff.recipient.clone(),
            &[],
            Some(deadline),
            Some(buff.instance_id),
            None,
        )
    }

    pub(crate) fn supplement(
        &mut self,
        buff: &ActiveBuffInstance,
        modifiers: &[(&str, ExactFraction)],
        condition: Option<crate::simulation::GameEffectCondition>,
    ) -> Result<(), String> {
        self.record(
            &buff.id,
            buff.recipient.clone(),
            modifiers,
            None,
            Some(buff.instance_id),
            condition,
        )
    }
}

#[test]
fn cached_effect_observations_reuse_rows_and_track_full_context_and_removal() {
    use crate::simulation::GameEffectCondition;
    let request = crate::simulation::tests::research_request();
    let state = GameSimulatorState::new(&request);
    let observe = |effects: &mut Vec<Arc<GameEffectObservation>>,
                   recipient,
                   modifiers: &[(&str, ExactFraction)],
                   deadline,
                   instance,
                   condition| {
        let mut ctx = EffectInspection {
            state: &state,
            config: &request.actors[0],
            actor: &state.actors[0],
            slot: 0,
            effects,
            cursor: 0,
            changed: false,
        };
        ctx.record(
            "effect", recipient, modifiers, deadline, instance, condition,
        )
        .unwrap();
        ctx.finish()
    };
    let one = ExactFraction::new(1, 1).unwrap();
    let two = ExactFraction::new(2, 1).unwrap();
    let zero = ExactFraction::default();
    let mut effects = Vec::new();
    for (recipient, modifiers, deadline, instance, condition) in [
        (
            BuffRecipient::SelfActor,
            vec![("atk_percent", one), ("damage_bonus", two)],
            None,
            None,
            None,
        ),
        (
            BuffRecipient::TeamAll,
            vec![("atk_percent", one), ("damage_bonus", two)],
            None,
            None,
            None,
        ),
        (
            BuffRecipient::TeamAll,
            vec![("damage_bonus", two)],
            None,
            None,
            None,
        ),
        (
            BuffRecipient::TeamAll,
            vec![("damage_bonus", one)],
            Some((ClockDomain::World, 100)),
            None,
            None,
        ),
        (
            BuffRecipient::TeamAll,
            vec![("damage_bonus", one)],
            Some((ClockDomain::ObjectLifetime, 200)),
            Some(7),
            None,
        ),
        (
            BuffRecipient::TeamAll,
            vec![("damage_bonus", one)],
            Some((ClockDomain::ObjectLifetime, 200)),
            Some(7),
            Some(GameEffectCondition::WarrantOwner),
        ),
    ] {
        assert!(observe(
            &mut effects,
            recipient.clone(),
            &modifiers,
            deadline,
            instance,
            condition,
        ));
        let expected = effects.clone();
        let id = effects[0].id.as_ptr();
        assert!(!observe(
            &mut effects,
            recipient,
            &modifiers,
            deadline,
            instance,
            condition,
        ));
        assert_eq!(effects, expected);
        assert_eq!(effects[0].id.as_ptr(), id);
    }
    assert!(observe(
        &mut effects,
        BuffRecipient::SelfActor,
        &[("damage_bonus", zero)],
        None,
        None,
        None,
    ));
    assert!(effects.is_empty());
    assert!(!observe(
        &mut effects,
        BuffRecipient::SelfActor,
        &[("damage_bonus", one)],
        Some((ClockDomain::World, state.current_time_us)),
        None,
        None,
    ));
    assert!(effects.is_empty());
}
