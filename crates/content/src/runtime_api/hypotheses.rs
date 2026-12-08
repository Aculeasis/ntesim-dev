use crate::simulation::GameScenarioRequest;
use std::collections::BTreeMap;

use crate::HypothesisId;

pub(crate) trait HypothesisRef {
    fn resolve_hypothesis(&self) -> Result<HypothesisId, String>;
}

impl HypothesisRef for HypothesisId {
    fn resolve_hypothesis(&self) -> Result<HypothesisId, String> {
        Ok(*self)
    }
}

impl<T: HypothesisRef + ?Sized> HypothesisRef for &T {
    fn resolve_hypothesis(&self) -> Result<HypothesisId, String> {
        (**self).resolve_hypothesis()
    }
}

impl HypothesisRef for str {
    fn resolve_hypothesis(&self) -> Result<HypothesisId, String> {
        HypothesisId::parse(self).ok_or_else(|| format!("unknown hypothesis id: {self}"))
    }
}

impl HypothesisRef for String {
    fn resolve_hypothesis(&self) -> Result<HypothesisId, String> {
        self.as_str().resolve_hypothesis()
    }
}

pub(crate) trait HypothesisRecorder {
    fn record_known(
        &mut self,
        request: &GameScenarioRequest,
        id: HypothesisId,
    ) -> Result<(), String>;
}

impl HypothesisRecorder for BTreeMap<String, String> {
    fn record_known(
        &mut self,
        request: &GameScenarioRequest,
        id: HypothesisId,
    ) -> Result<(), String> {
        record_hypothesis(request, self, id.as_str(), id.description())
    }
}

#[derive(Clone, Copy, Debug)]
enum HitAssumption<'a> {
    Known(HypothesisId),
    Packet(&'a str, &'a str),
}

impl<'a> HitAssumption<'a> {
    fn pair(self) -> (&'a str, &'a str) {
        match self {
            Self::Known(id) => (id.as_str(), id.description()),
            Self::Packet(id, description) => (id, description),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub(crate) struct HitAssumptions<'a>(Vec<HitAssumption<'a>>);

impl<'a> HitAssumptions<'a> {
    pub(crate) fn insert_known(&mut self, id: HypothesisId) -> Result<(), String> {
        for entry in &self.0 {
            match *entry {
                HitAssumption::Known(previous) if previous == id => return Ok(()),
                HitAssumption::Packet(key, desc) if key == id.as_str() => {
                    return if desc == id.description() {
                        Ok(())
                    } else {
                        Err(format!("conflicting reached model hypothesis {key}"))
                    };
                }
                _ => {}
            }
        }
        self.0.push(HitAssumption::Known(id));
        Ok(())
    }

    pub(crate) fn set_packet(&mut self, id: &'a str, description: &'a str) {
        let packet = HitAssumption::Packet(id, description);
        if let Some(entry) = self.0.iter_mut().find(|entry| entry.pair().0 == id) {
            *entry = packet;
        } else {
            self.0.push(packet);
        }
    }

    pub(crate) fn pairs(&self) -> impl Iterator<Item = (&'a str, &'a str)> + '_ {
        self.0.iter().map(|entry| entry.pair())
    }

    pub(crate) fn ordered_pairs(&mut self) -> impl Iterator<Item = (&'a str, &'a str)> + '_ {
        self.0.sort_unstable_by_key(|entry| entry.pair().0);
        self.pairs()
    }
}

impl HypothesisRecorder for HitAssumptions<'_> {
    fn record_known(
        &mut self,
        request: &GameScenarioRequest,
        id: HypothesisId,
    ) -> Result<(), String> {
        validate_hypothesis(request, id.as_str(), id.description())?;
        self.insert_known(id)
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
    execution_assumptions.record_known(request, id.resolve_hypothesis()?)
}
