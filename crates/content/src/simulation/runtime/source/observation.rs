use super::*;
use crate::dsl::evaluate::ExpressionContext;
use crate::simulation::availability::AbilityAvailability;
use crate::simulation::state::GameSimulatorState;

pub(super) struct Observation<'a> {
    pub read_target_hp: &'a std::cell::Cell<bool>,
    pub recheck_at_us: std::cell::Cell<u64>,
    pub state: &'a GameSimulatorState,
    pub request: &'a GameScenarioRequest,
    pub actors: &'a [crate::dsl::configuration::CompiledActor],
    pub options: &'a crate::dsl::options::CompiledOptions,
}

impl ExpressionContext for Observation<'_> {
    fn identifier(&self, name: &str) -> Result<Value, String> {
        Err(format!("Unknown variable '{name}'."))
    }

    fn field(&self, parts: &[String]) -> Result<Value, String> {
        match parts {
            [field] if field == "time" => seconds(self.state.mode_clock.relative_us()),
            [field] if field == "duration" => {
                if !self.options.duration_specified
                    && self.options.stop != crate::simulation::GameStopPolicy::Victory
                {
                    return Err(
                        "Field .duration is unavailable without a declared duration.".into(),
                    );
                }
                seconds(self.request.stop.script_duration_us(
                    self.request.relative_duration_us,
                    self.request.absolute_limit_us,
                ))
            }
            [name, field] => match (name.as_str(), field.as_str()) {
                ("actor", "energy") => self.energy(self.state.active_actor_index),
                ("target", "hp") => {
                    self.read_target_hp.set(true);
                    Ok(number(self.state.targets[0].hp_current))
                }
                ("team", field @ ("stamina" | "staminamax")) => {
                    let stamina = self.state.combat_stamina.as_ref().ok_or_else(|| {
                        format!("Missing combat stamina profile required by .team.{field}.")
                    })?;
                    let value = if field == "stamina" {
                        stamina.current
                    } else {
                        crate::simulation::ExactFraction::from_ratio(stamina.profile.capacity)?
                    };
                    ExactNumber::from_fraction(value).map(Value::Number)
                }
                ("target" | "actor" | "team", _) => {
                    Err(format!("Unsupported live field .{}.", parts.join(".")))
                }
                (_, field) => self.actor_field(self.actor_index(parts)?, field),
            },
            [_, group, field] => match (group.as_str(), field.as_str()) {
                (action @ ("skill" | "burst"), property @ ("ready" | "cd")) => {
                    self.ability_field(self.actor_index(parts)?, action, property)
                }
                ("support", "ready") => {
                    let index = self.actor_index(parts)?;
                    crate::simulation::support::availability(self.request, self.state, index)
                        .map(|status| self.readiness(status))
                }
                ("arc", "ready") => {
                    let index = self.actor_index(parts)?;
                    crate::simulation::availability::arc(self.request, self.state, index)
                        .map(|status| self.readiness(status))
                }
                (kind @ ("res" | "mods"), field) => self.owner_field(parts, kind, field),
                (state, "active") => self.owner_field(parts, "state", state),
                _ => Err(format!("Unsupported live field .{}.", parts.join("."))),
            },
            _ => Err(format!("Unsupported live field .{}.", parts.join("."))),
        }
    }
}

impl Observation<'_> {
    fn owner_field(&self, path: &[String], kind: &str, field: &str) -> Result<Value, String> {
        let index = self.actor_index(path)?;
        let actor = &self.state.actors[index];
        let now = self.state.current_time_us;
        let result = match kind {
            "res" if field == "cycle" => Ok(number(actor.cycle.current())),
            "res" => actor
                .character
                .live_resource(
                    field,
                    now,
                    self.state.mode_clock.relative_us(),
                    &self.request.actors[index],
                )
                .and_then(ExactNumber::from_rational)
                .map(Value::Number),
            "mods" => {
                self.state
                    .live_owner_modifier(index, field)
                    .and_then(|(remaining, recheck)| {
                        self.recheck(recheck);
                        seconds(remaining)
                    })
            }
            "state" => self
                .state
                .live_owner_state(index, field)
                .map(|(active, recheck)| {
                    self.recheck(recheck);
                    number(u64::from(active))
                }),
            _ => unreachable!("closed native query kind"),
        };
        result.map_err(|message| format!(".{}: {message}", path.join(".")))
    }

    fn actor_index(&self, path: &[String]) -> Result<usize, String> {
        let name = &path[0];
        self.actors
            .iter()
            .position(|actor| actor.name == *name)
            .ok_or_else(|| format!("Unknown actor '{name}' in live field .{}.", path.join(".")))
    }

    fn ability_field(&self, index: usize, action: &str, property: &str) -> Result<Value, String> {
        let availability = self.ability_availability(index, action)?;
        if property == "cd" {
            if availability.cooldown_us > 0 {
                self.recheck(availability.recheck_at_us);
            }
            seconds(availability.cooldown_us)
        } else {
            Ok(self.readiness(availability))
        }
    }

    fn readiness(&self, status: AbilityAvailability) -> Value {
        self.recheck(status.recheck_at_us);
        number(u64::from(status.ready))
    }

    fn recheck(&self, deadline: Option<u64>) {
        if let Some(at) = deadline
            && at > self.state.current_time_us
        {
            self.recheck_at_us.set(self.recheck_at_us.get().min(at));
        }
    }

    pub(super) fn ability_availability(
        &self,
        index: usize,
        action: &str,
    ) -> Result<AbilityAvailability, String> {
        let actor = &self.actors[index];
        let name = &actor.name;
        let descriptor = actor
            .projection
            .public_actions
            .get(action)
            .ok_or_else(|| format!("Unsupported {action} model for {name}."))?;
        let selected = crate::registry::source_ability(
            self.request,
            &self.request.actors[index],
            &self.state.actors[index],
            &descriptor.command,
            self.state.current_time_us,
        )?
        .ok_or_else(|| format!("Unsupported {action} ability for {name}."))?;
        Ok(crate::simulation::availability::ability(
            self.request,
            self.state,
            index,
            selected.ability_id,
            selected.damage_effect_id,
            selected.energy_cost,
        ))
    }

    fn actor_field(&self, index: usize, field: &str) -> Result<Value, String> {
        let actor = &self.state.actors[index];
        let value = match field {
            "hp" => actor.hp,
            "hpmax" => self.hp_max(index)?,
            "hpratio" => {
                return ExactNumber::from_unsigned(actor.hp)
                    .divide(&ExactNumber::from_unsigned(self.hp_max(index)?))
                    .map(Value::Number);
            }
            "energy" => return self.energy(index),
            "energymax" => actor.combat_energy_capacity(),
            "onfield" => u64::from(index == self.state.active_actor_index),
            "normal" => {
                let now = self.state.current_time_us;
                let clock = &self.state.mode_clock;
                let world_us = clock.relative_us();
                if let Some(owner) = actor.character.owner_state() {
                    self.recheck(
                        owner.normal_recheck(now, (!clock.is_paused()).then_some(world_us)),
                    );
                }
                actor.character.next_normal(now, world_us)?
            }
            _ => {
                let name = &self.actors[index].name;
                return Err(format!("Unsupported live field .{name}.{field}."));
            }
        };
        Ok(number(value))
    }

    fn energy(&self, index: usize) -> Result<Value, String> {
        let energy = self.state.actors[index].combat_energy(self.state.current_time_us)?;
        ExactNumber::from_fraction(energy).map(Value::Number)
    }

    fn hp_max(&self, index: usize) -> Result<u64, String> {
        let actor = &self.state.actors[index];
        crate::simulation::state::effective_hp_max(
            &self.state.buffs,
            actor.hp_max_base,
            &actor.hp_max_static_bonus,
            index,
            actor.hp_max,
        )
    }
}

fn number(value: u64) -> Value {
    Value::Number(ExactNumber::from_unsigned(value))
}

fn seconds(value: u64) -> Result<Value, String> {
    ExactNumber::from_fraction(crate::simulation::ExactFraction {
        numerator: u128::from(value),
        denominator: 1_000_000,
    })
    .map(Value::Number)
}
