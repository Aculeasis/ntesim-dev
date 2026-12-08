use crate::simulation::GameScenarioRequest;
use std::collections::BTreeMap;

pub(crate) trait HypothesisRef {
    fn resolve_hypothesis(&self) -> Result<(&str, &str), String>;
}

impl HypothesisRef for crate::HypothesisId {
    fn resolve_hypothesis(&self) -> Result<(&str, &str), String> {
        Ok((self.as_str(), self.description()))
    }
}

impl HypothesisRef for &crate::HypothesisId {
    fn resolve_hypothesis(&self) -> Result<(&str, &str), String> {
        Ok((self.as_str(), self.description()))
    }
}

impl HypothesisRef for str {
    fn resolve_hypothesis(&self) -> Result<(&str, &str), String> {
        let desc = ntesim_contracts::get_hypothesis_description(self)
            .ok_or_else(|| format!("unknown hypothesis id: {self}"))?;
        Ok((self, desc))
    }
}

impl HypothesisRef for &str {
    fn resolve_hypothesis(&self) -> Result<(&str, &str), String> {
        (*self).resolve_hypothesis()
    }
}

impl HypothesisRef for String {
    fn resolve_hypothesis(&self) -> Result<(&str, &str), String> {
        self.as_str().resolve_hypothesis()
    }
}

impl HypothesisRef for &String {
    fn resolve_hypothesis(&self) -> Result<(&str, &str), String> {
        self.as_str().resolve_hypothesis()
    }
}

pub(crate) fn validate_hypothesis(
    request: &GameScenarioRequest,
    id: &str,
    description: &str,
) -> Result<(), String> {
    if request
        .model_assumptions
        .get(id)
        .is_some_and(|value| value != description)
    {
        return Err(format!("conflicting reached model hypothesis {id}"));
    }
    Ok(())
}

pub(crate) fn record_hypothesis(
    request: &GameScenarioRequest,
    execution_assumptions: &mut BTreeMap<String, String>,
    id: impl AsRef<str>,
    description: impl AsRef<str>,
) -> Result<(), String> {
    let id = id.as_ref();
    let description = description.as_ref();
    validate_hypothesis(request, id, description)?;
    if let Some(existing) = execution_assumptions.get(id) {
        if existing != description {
            return Err(format!("conflicting reached model hypothesis {id}"));
        }
        return Ok(());
    }
    execution_assumptions.insert(id.into(), description.into());
    Ok(())
}

pub(crate) fn record_hypothesis_id(
    request: &GameScenarioRequest,
    execution_assumptions: &mut BTreeMap<String, String>,
    id: impl HypothesisRef,
) -> Result<(), String> {
    let (id_str, desc) = id.resolve_hypothesis()?;
    record_hypothesis(request, execution_assumptions, id_str, desc)
}
