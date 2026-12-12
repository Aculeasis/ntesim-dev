use crate::simulation::{GameActorConfig, GearProcConfig};
use serde_json::{Value, json};

pub(super) fn declared_four(build: &Value, has_proc: bool) -> Result<bool, String> {
    let count = build["set_count"]
        .as_u64()
        .ok_or("declared set count missing")?;
    if count < 4 && has_proc {
        return Err("four-piece proc requires declared set count 4".into());
    }
    Ok(count >= 4)
}

pub(super) fn threshold_four(build: &Value) -> Option<bool> {
    build["unresolved_set_buffs"]
        .as_array()
        .map(|effects| effects.iter().any(|effect| effect["threshold"] == 4))
}

pub(super) fn install(actor: &mut GameActorConfig, position: Option<usize>, proc: GearProcConfig) {
    if let Some(index) = position {
        actor.gear_procs[index] = proc;
    } else {
        actor.gear_procs.push(proc);
    }
}

pub(super) struct FourPiece {
    pub id: &'static str,
    pub label: &'static str,
    pub matches: fn(&GearProcConfig) -> bool,
}

impl FourPiece {
    fn positions(&self, actor: &GameActorConfig) -> Vec<usize> {
        actor
            .gear_procs
            .iter()
            .enumerate()
            .filter_map(|(index, proc)| (self.matches)(proc).then_some(index))
            .collect()
    }

    /// These projections diagnose a duplicate before reading the set count.
    pub fn project_declared(
        &self,
        actor: &mut GameActorConfig,
        build: &Value,
        compile: impl FnOnce() -> Result<(GearProcConfig, Value), String>,
    ) -> Result<Option<Value>, String> {
        let positions = self.positions(actor);
        if actor.set_id.as_deref() != Some(self.id) {
            if !positions.is_empty() {
                return Err(format!(
                    "{} proc disagrees with equipped native set",
                    self.label
                ));
            }
            return Ok(None);
        }
        if positions.len() > 1 {
            return Err(format!("duplicate {} proc in native build", self.label));
        }
        if !declared_four(build, !positions.is_empty())? {
            return Ok(None);
        }
        if build["set_id"] != self.id
            || !threshold_four(build)
                .ok_or_else(|| format!("{} equipped effects missing", self.label))?
        {
            return Err(format!(
                "{} four-piece effect is not active in the native build",
                self.label
            ));
        }
        let (proc, native) = compile()?;
        let position = positions.first().copied();
        let replaced = position
            .map(|i| serde_json::to_value(&actor.gear_procs[i]))
            .transpose()
            .map_err(|error| error.to_string())?;
        let report = json!({"slot":actor.slot,"set_id":self.id,"replaced_proc":replaced,"compiled_proc":proc,
            "native_parameter_report":native,"activation":"Declared set count 4"});
        install(actor, position, proc);
        Ok(Some(report))
    }

    /// Here duplicate procs and missing effects fail the same evidence check after count.
    pub fn project_verified(
        &self,
        actor: &mut GameActorConfig,
        build: &Value,
        compile: impl FnOnce() -> Result<(GearProcConfig, Value), String>,
    ) -> Result<Option<Value>, String> {
        let positions = self.positions(actor);
        if actor.set_id.as_deref() != Some(self.id) {
            return if positions.is_empty() {
                Ok(None)
            } else {
                Err(format!("{} proc conflicts with equipped set", self.label))
            };
        }
        if !declared_four(build, !positions.is_empty())? {
            return Ok(None);
        }
        if positions.len() > 1 || build["set_id"] != self.id || threshold_four(build) != Some(true)
        {
            return Err(format!(
                "{} requires one verified equipped four-piece effect",
                self.label
            ));
        }
        let (proc, native) = compile()?;
        let position = positions.first().copied();
        let replaced = position.map(|i| &actor.gear_procs[i]);
        let report = json!({"slot":actor.slot,"set_id":self.id,"replaced_proc":replaced,"compiled_proc":proc,
            "native_parameter_report":native});
        install(actor, position, proc);
        Ok(Some(report))
    }
}
