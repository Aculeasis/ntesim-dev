use std::collections::BTreeMap;

/// Exact set of assumption keys consulted while building a cached metadata or
/// coefficient entry, allowing cache lookups to check only relevant keys.
#[derive(Clone, Default)]
pub(crate) struct AssumptionDeps {
    reads: Vec<(&'static str, Option<String>)>,
}

impl AssumptionDeps {
    pub(crate) fn matches(&self, assumptions: &BTreeMap<String, String>) -> bool {
        self.reads
            .iter()
            .all(|(key, expected)| assumptions.get(*key) == expected.as_ref())
    }
}

pub(crate) struct TrackedAssumptions<'a> {
    map: &'a BTreeMap<String, String>,
    reads: Vec<(&'static str, Option<String>)>,
}

impl<'a> TrackedAssumptions<'a> {
    pub(crate) fn new(map: &'a BTreeMap<String, String>) -> Self {
        Self {
            map,
            reads: Vec::new(),
        }
    }

    pub(crate) fn map(&self) -> &'a BTreeMap<String, String> {
        self.map
    }

    pub(crate) fn get(&mut self, key: &'static str) -> Option<&'a String> {
        let value = self.map.get(key);
        if !self.reads.iter().any(|(existing, _)| *existing == key) {
            self.reads.push((key, value.cloned()));
        }
        value
    }

    pub(crate) fn record_deps(&mut self, deps: &AssumptionDeps) {
        for (key, value) in &deps.reads {
            if !self.reads.iter().any(|(existing, _)| existing == key) {
                self.reads.push((*key, value.clone()));
            }
        }
    }

    pub(crate) fn into_deps(self) -> AssumptionDeps {
        AssumptionDeps { reads: self.reads }
    }
}
